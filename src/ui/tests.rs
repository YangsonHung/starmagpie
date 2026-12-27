use super::*;
use cpui::{Appearance, Context, Key, Offscreen};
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
    app.reload().unwrap();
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
    app.prefs.cards = true;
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
        if offline_library {
            // Discover a migrated login while the last selected library is offline.
            store.write_json("last_library", &None::<u64>).unwrap();
            let offline = launch(open());
            assert_eq!(offline.session, Session::Local);
            assert_eq!(syncs.load(Ordering::Relaxed), 0);
            store.write_json("last_library", &Some(1_u64)).unwrap();
        }
        let first = launch(store);
        assert_eq!(first.session, Session::Online);
        assert_eq!(api.restore_session(false).unwrap().len(), 1);
        assert!(first.repos.is_empty());
        assert_eq!(
            first.store.load().unwrap().len(),
            if offline_library { 2 } else { 0 }
        );
        drop(first);

        let mut second = launch(open());
        assert_eq!(second.session, Session::Online);
        assert_eq!(syncs.load(Ordering::Relaxed), 1);
        second.api.sign_out(1).unwrap();
        second.disconnected(1, false).unwrap();
        drop(second);

        let after_sign_out = launch(open());
        assert_eq!(after_sign_out.session, Session::Login);
        assert_eq!(reads.load(Ordering::Relaxed), 1);
        assert!(api.restore_session(false).unwrap().is_empty());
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
            app.prefs.sidebar_width = width;
            ctx.frame(&mut target, &mut app);
            for expanded in [false, true] {
                click(&mut ctx, &mut target, &mut app, (x, 20.));
                assert_eq!(app.prefs.sidebar_visible, expanded);
                assert_eq!(app.prefs.sidebar_width, width);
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
    // Both pages put their first picker at the same height.
    for y in [65., 98.] {
        click(&mut ctx, &mut preferences, &mut app, (60., y));
        click(&mut ctx, &mut preferences, &mut app, (600., 122.));
        click(&mut ctx, &mut preferences, &mut app, (600., 220.));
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
    app.session = Session::Local;
    // Toggle card avatars in Browsing, then reset just this library in Library Data.
    click(&mut ctx, &mut preferences, &mut app, (60., 143.));
    click(&mut ctx, &mut preferences, &mut app, (680., 119.));
    assert!(!app.store.preferences().unwrap().avatar);
    click(&mut ctx, &mut preferences, &mut app, (60., 242.));
    click(&mut ctx, &mut preferences, &mut app, (661., 224.));
    assert!(app.store.preferences().unwrap().avatar);
    assert_eq!(app.store.global().unwrap().appearance, Appearance::Dark);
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
        app.prefs.sidebar_visible = open;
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

#[test]
fn account_libraries_and_sync_stay_bound_to_their_owner() {
    use crate::preferences::SyncMode;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.sqlite3");
    let mut store = Store::init(Connection::open(&path).unwrap()).unwrap();
    store
        .import(std::path::Path::new("tests/archive-v1.json"))
        .unwrap();
    let original = store.load().unwrap();
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    let api = GitHub::mock(move |request| {
        let body = match (
            request.url().path(),
            request.headers()["authorization"].to_str().unwrap(),
        ) {
            ("/user", "Bearer alpha") => r#"{"id":11,"login":"one"}"#,
            ("/user", "Bearer beta") => r#"{"id":22,"login":"two"}"#,
            ("/user/starred", "Bearer alpha" | "Bearer beta") => {
                counter.fetch_add(1, Ordering::Relaxed);
                "[]"
            }
            _ => panic!("unexpected request"),
        };
        Ok(http::Response::new(body).into())
    });
    crate::translations().install();
    let mut app = StarMagpie::new(store, api.clone()).unwrap();
    let mut ctx = Context::new(theme(false));
    let mut target = Offscreen::new(1080., 680., 1.).unwrap();
    let (tx, rx) = mpsc::channel();
    ctx.set_waker(cpui::Waker::new(move || {
        let _ = tx.send(());
    }));
    let mut run = |app: &mut StarMagpie, event: Completion| {
        let (tx, events) = mpsc::channel();
        tx.send(Ok(event)).unwrap();
        app.pending = Some(Job(events));
        while app.pending.is_some() {
            ctx.frame(&mut target, app);
            if app.pending.is_some() {
                rx.recv_timeout(Duration::from_secs(4)).unwrap();
            }
        }
    };
    for (token, note) in [("alpha", "private A"), ("beta", "private B")] {
        let user = api.connect(token, None).unwrap();
        run(&mut app, Completion::Connected(user));
        assert!(app.repos.is_empty());
        let mut repo = original[0].clone();
        repo.notes = note.to_owned();
        app.active_store().save(&repo).unwrap();
        app.reload().unwrap();
    }
    assert_eq!(requests.load(Ordering::Relaxed), 2);
    assert_eq!(app.store.load().unwrap(), original);
    // A late response from A must never clear B.
    run(&mut app, Completion::Synced(11, vec![]));
    assert_eq!(app.repos[0].notes, "private B");
    api.sign_out(22).unwrap();
    run(&mut app, Completion::SignedOut(22, false));
    assert_eq!(app.session, Session::Login);
    assert_eq!(app.active_store().load().unwrap(), original);
    assert!(app.repos.is_empty());
    assert_eq!(api.restore_session(false).unwrap()[0].id, 11);
    let user = api.connect("beta", Some(22)).unwrap();
    run(&mut app, Completion::Connected(user.clone()));
    assert_eq!(app.repos[0].notes, "private B");
    run(&mut app, Completion::Connected(user));
    assert_eq!(requests.load(Ordering::Relaxed), 2);
    let export = dir.path().join("export.json");
    app.active_store().export(&export).unwrap();
    let archive = std::fs::read_to_string(export).unwrap();
    assert!(archive.contains("private B") && !archive.contains("private A"));

    let mut prefs = app.prefs;
    prefs.sync = SyncMode::Minutes(60);
    prefs.sidebar_visible = false;
    app.active_store().write_json("library", &prefs).unwrap();
    app.active_store()
        .write_json("last_sync", &(Utc::now() - chrono::Duration::hours(3)))
        .unwrap();
    app.filter.query = "temporary".into();
    run(
        &mut app,
        Completion::Connected(api.connect("alpha", Some(11)).unwrap()),
    );
    assert_eq!(app.repos[0].notes, "private A");
    assert!(app.filter.query.is_empty());
    assert_eq!(requests.load(Ordering::Relaxed), 2);
    run(
        &mut app,
        Completion::Connected(api.connect("beta", Some(22)).unwrap()),
    );
    assert!(!app.prefs.sidebar_visible);
    assert!(app.repos.is_empty());
    assert_eq!(requests.load(Ordering::Relaxed), 3);
    api.sign_out(22).unwrap();
    run(&mut app, Completion::SignedOut(22, true));
    assert!(!dir.path().join("accounts/22.sqlite3").exists());
    assert_eq!(
        app.store.read_json::<Option<u64>>("last_library").unwrap(),
        None
    );
    assert_eq!(
        app.store.open_account(11, false).unwrap().load().unwrap()[0].notes,
        "private A"
    );
    assert_eq!(app.store.load().unwrap(), original);
}
