use super::*;
use cpui::{Context, Key, Offscreen};
use rusqlite::Connection;

fn click(ctx: &mut Context, target: &mut Offscreen, app: &mut StarMagpie, point: (f32, f32)) {
    ctx.input.pointer = Some(point);
    ctx.input.pressed = true;
    ctx.input.down = true;
    ctx.frame(target, app);
    ctx.input.down = false;
    ctx.input.released = true;
    ctx.frame(target, app);
    ctx.frame(target, app);
}

#[test]
fn offline_library_opens_details_and_persists_view_time() {
    crate::translations().install();
    let mut store = Store::init(Connection::open_in_memory().unwrap()).unwrap();
    store
        .import(std::path::Path::new("tests/archive-v1.json"))
        .unwrap();
    let api = GitHub::mock(|_| panic!("offline request"));
    let mut app = StarMagpie::new(store, api).unwrap();
    let mut ctx = Context::new(theme(false));
    let mut target = Offscreen::new(1080., 680., 1.).unwrap();
    ctx.set_window_focused(true);

    app.session = Session::Login;
    ctx.frame(&mut target, &mut app);
    app.session = Session::Local;
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    // Click the first table row at the minimum window size.
    let first = app.repos[app.rows[0]].clone();
    click(&mut ctx, &mut target, &mut app, (380., 150.));
    assert!(app.detail.is_some());
    let saved = app.store.load().unwrap();
    let row = saved.iter().find(|repo| repo.id == first.id).unwrap();
    assert!(row.last_viewed_at.is_some());
    assert_ne!(row.last_viewed_at, first.last_viewed_at);
    ctx.input.push_key(Key::Escape);
    ctx.frame(&mut target, &mut app);
    assert!(app.detail.is_none());

    // CPUI validates icon-only controls while building the visible cards.
    app.cards = true;
    ctx.set_theme(theme(true));
    ctx.frame(&mut target, &mut app);
    ctx.frame(&mut target, &mut app);
    assert!(app.pending.is_none());
    assert_eq!(app.repos.len(), 2);
}

#[test]
fn swift_login_validates_once_and_does_not_return_after_sign_out() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    crate::translations().install();
    for offline_library in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.sqlite3");
        let open = || Store::init(Connection::open(&path).unwrap()).unwrap();
        let mut store = open();
        if offline_library {
            store
                .import(std::path::Path::new("tests/archive-v1.json"))
                .unwrap();
        }
        let reads = Arc::new(AtomicUsize::new(0));
        let syncs = Arc::new(AtomicUsize::new(0));
        let swift_reads = reads.clone();
        let stars_requests = syncs.clone();
        let api = GitHub::mock_with_swift(
            move || {
                swift_reads.fetch_add(1, Ordering::Relaxed);
                Ok(Some("from-swift".into()))
            },
            move |request| {
                assert!(request.headers()["authorization"] == "Bearer from-swift");
                let body = match request.url().path() {
                    "/user" => r#"{"id":1,"login":"octocat"}"#,
                    "/user/starred" => {
                        stars_requests.fetch_add(1, Ordering::Relaxed);
                        "[]"
                    }
                    _ => panic!("unexpected request"),
                };
                Ok(http::Response::new(body).into())
            },
        );

        let launch = |store| {
            let mut app = StarMagpie::new(store, api.clone()).unwrap();
            let mut ctx = Context::new(theme(false));
            let mut target = Offscreen::new(1080., 680., 1.).unwrap();
            let (tx, rx) = mpsc::channel();
            ctx.set_waker(cpui::Waker::new(move || {
                let _ = tx.send(());
            }));
            ctx.frame(&mut target, &mut app);
            while app.pending.is_some() {
                rx.recv_timeout(Duration::from_secs(5)).unwrap();
                ctx.frame(&mut target, &mut app);
            }
            app
        };
        let first = launch(store);
        assert_eq!(first.session, Session::Online);
        assert!(api.has_token().unwrap());
        assert_eq!(first.repos.len(), if offline_library { 2 } else { 0 });
        drop(first);

        let second = launch(open());
        assert_eq!(second.session, Session::Online);
        assert_eq!(syncs.load(Ordering::Relaxed), usize::from(!offline_library));
        second.api.sign_out().unwrap();
        second.store.clear_repositories().unwrap();
        drop(second);

        let after_sign_out = launch(open());
        assert_eq!(after_sign_out.session, Session::Login);
        assert_eq!(reads.load(Ordering::Relaxed), 1);
        assert!(!api.has_token().unwrap());
    }
}

#[test]
fn sidebar_toggle_stays_beside_window_controls() {
    crate::translations().install();
    let store = Store::init(Connection::open_in_memory().unwrap()).unwrap();
    let mut app = StarMagpie::new(store, GitHub::mock(|_| panic!("offline request"))).unwrap();
    app.session = Session::Local;
    let mut ctx = Context::new(theme(true));
    ctx.set_window_focused(true);
    let mut target = Offscreen::new(1080., 680., 1.).unwrap();
    for (insets, x) in [
        (cpui::TitleBarInsets::new(77., 0., 32.), 99.),
        (cpui::TitleBarInsets::default(), 22.),
    ] {
        ctx.set_title_bar_insets(insets);
        for width in [220., 280.] {
            app.sidebar_width = width;
            ctx.frame(&mut target, &mut app);
            for expanded in [false, true] {
                click(&mut ctx, &mut target, &mut app, (x, 20.));
                assert_eq!(app.sidebar_visible, expanded);
                assert_eq!(app.sidebar_width, width);
            }
        }
    }
}

#[test]
fn settings_open_from_every_session_and_save_both_preferences() {
    crate::translations().install();
    let store = Store::init(Connection::open_in_memory().unwrap()).unwrap();
    let mut app = StarMagpie::new(store, GitHub::mock(|_| panic!("offline request"))).unwrap();
    let mut ctx = Context::new(theme(false));
    ctx.set_window_focused(true);
    let mut main = Offscreen::new(1080., 680., 1.).unwrap();
    for session in [Session::Login, Session::Local, Session::Online] {
        app.session = session;
        ctx.frame(&mut main, &mut app);
        ctx.input.push_shortcut(cpui::Shortcut::command(','));
        let output = ctx.frame(&mut main, &mut app);
        assert_eq!(output.open_windows.len(), 1);
        assert_eq!(output.open_windows[0].0, settings::window());
    }
    let (w, h) = settings::options().size;
    let mut preferences = Offscreen::new(w, h, 1.).unwrap();
    let mut ctx = Context::new(theme(false));
    ctx.set_window_focused(true);
    ctx.set_windows(
        settings::window(),
        &[cpui::Window::MAIN, settings::window()],
    );
    ctx.frame(&mut preferences, &mut app);
    // The last option must fit both below the language field and above appearance.
    for (field, option) in [(78., 176.), (126., 86.)] {
        click(&mut ctx, &mut preferences, &mut app, (240., field));
        click(&mut ctx, &mut preferences, &mut app, (240., option));
    }
    assert_eq!(ctx.appearance(), Appearance::Dark);
    assert_eq!(
        app.store.setting("language").unwrap().as_deref(),
        Some("zh-CN")
    );
    assert_eq!(
        app.store.setting("appearance").unwrap().as_deref(),
        Some("dark")
    );
    ctx.input.push_key(Key::Escape);
    assert!(ctx.frame(&mut preferences, &mut app).close_window);
}

#[test]
fn sidebar_slides_from_its_current_position_and_respects_reduced_motion() {
    use std::time::{Duration, Instant};

    crate::translations().install();
    let store = Store::init(Connection::open_in_memory().unwrap()).unwrap();
    let mut app = StarMagpie::new(store, GitHub::mock(|_| panic!("offline request"))).unwrap();
    app.session = Session::Local;
    let mut ctx = Context::new(theme(true));
    let mut target = Offscreen::new(1080., 680., 1.).unwrap();
    let start = Instant::now();
    // Sample the blank strip below the search field. Its left edge follows
    // the split independently of the sidebar labels and their locale.
    let mut edge = |ctx: &mut Context, time: u64, open: bool| {
        app.sidebar_visible = open;
        ctx.input.time = Some(start + Duration::from_millis(time));
        ctx.frame(&mut target, &mut app);
        let row = &target.snapshot().pixels[75 * 1080..76 * 1080];
        row.iter().position(|pixel| *pixel == row[500]).unwrap()
    };

    let expanded = edge(&mut ctx, 0, true);
    edge(&mut ctx, 16, false);
    let halfway = edge(&mut ctx, 64, false);
    assert!(halfway > 0 && halfway < expanded);
    let reversed = edge(&mut ctx, 80, true);
    assert!(reversed > halfway && reversed < expanded);
    edge(&mut ctx, 140, true);
    assert_eq!(edge(&mut ctx, 200, true), expanded);
    for time in [250, 300, 350, 400] {
        edge(&mut ctx, time, false);
    }
    assert_eq!(edge(&mut ctx, 450, false), 0);
    let mut reduced = theme(true);
    reduced.motion = 0.;
    ctx.set_theme(reduced);
    assert_eq!(edge(&mut ctx, 466, true), expanded);
}
