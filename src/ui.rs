mod auth;
mod browser;
mod detail;
mod format;
#[cfg(target_os = "macos")]
mod macos;
mod settings;

#[cfg(test)]
mod tests;

use crate::github::{self, GitHub, RestoredSession};
use crate::library::{Filter, Repository};
use crate::store::{self, Store};
use browser::Avatars;
use cpui::{App, Appearance, Color, FileDialogOutcome, Theme, ToastPosition, Ui, t};
use detail::Detail;
use std::collections::{BTreeSet, HashMap};
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// The receiving screen owns the result. Closing it drops the receiver so a
/// late README or avatar response cannot update another selection.
struct Job<T>(Receiver<Result<T, github::Error>>);

impl<T: Send + 'static> Job<T> {
    fn start(
        ui: &Ui<'_>,
        work: impl FnOnce() -> Result<T, github::Error> + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let wake = ui.waker();
        std::thread::spawn(move || {
            if tx.send(work()).is_ok() {
                wake.wake();
            }
        });
        Self(rx)
    }

    fn poll(&self) -> Option<Result<T, github::Error>> {
        match self.0.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(github::Error::Interrupted)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Session {
    Starting,
    Login,
    Local,
    Online,
}

// Only one account or library mutation runs at a time. README and avatars are independent.
enum Completion {
    Restored(RestoredSession),
    Connected,
    Synced(Vec<Repository>),
    Unstarred(i64, String),
    SignedOut,
}

pub struct StarMagpie {
    store: Store,
    api: GitHub,
    session: Session,
    pending: Option<Job<Completion>>,
    token_input: String,
    auth_error: Option<github::Error>,
    repos: Vec<Repository>,
    rows: Vec<usize>,
    filter: Filter,
    counts: HashMap<String, usize>,
    languages: Vec<String>,
    cards: bool,
    sidebar_width: f32,
    sidebar_visible: bool,
    detail: Option<Detail>,
    unstar_candidate: Option<(i64, String)>,
    avatars: Avatars,
    system_language: String,
    language: &'static str,
    pub appearance: Appearance,
    #[cfg(target_os = "macos")]
    settings_menu: Option<macos::SettingsMenu>,
}

pub fn theme(dark: bool) -> Theme {
    let base = if dark { Theme::dark() } else { Theme::light() };
    let mut theme = base
        .with_accent(Color::hex(if dark { 0x0a78f5 } else { 0x0769dc }))
        .with_font_size(13)
        .with_radius(7);
    theme.accent_foreground = Color::hex(0xffffff);
    theme.control_height_sm = 24.;
    theme.control_height = 30.;
    theme.row_height = 30.;
    if dark {
        theme.background = Color::hex(0x23282c);
        theme.surface = Color::hex(0x1f1f20);
        theme.muted = Color::hex(0x2d3134);
        theme.secondary = Color::hex(0x34383b);
        theme.border = Color::hex(0x393c3f);
        theme.muted_foreground = Color::hex(0xb0b2b5);
    } else {
        theme.background = Color::hex(0xf6f7f9);
        theme.surface = Color::hex(0xffffff);
        theme.muted = Color::hex(0xebedf0);
        theme.border = Color::hex(0xdedfe2);
    }
    theme
}

fn report(ui: &mut Ui<'_>, error: store::Error) {
    let key = match error {
        store::Error::Storage => "error-storage",
        store::Error::Read => "error-read",
        store::Error::Invalid => "error-invalid",
        store::Error::Empty => "error-empty",
        store::Error::Version => "error-version",
        store::Error::Write => "error-write",
    };
    ui.toast(t!(key)).key("status").danger();
}

impl StarMagpie {
    pub fn new(store: Store, api: GitHub) -> Result<Self, store::Error> {
        let system_language = cpui::i18n::language().unwrap_or_else(|| "en-US".into());
        let language = match store.setting("language")?.as_deref() {
            Some("en-US") => "en-US",
            Some("zh-CN") => "zh-CN",
            _ => "",
        };
        if !language.is_empty() {
            cpui::i18n::set_language(language);
        }
        let appearance = match store.setting("appearance")?.as_deref() {
            Some("light") => Appearance::Light,
            Some("dark") => Appearance::Dark,
            _ => Appearance::System,
        };
        let mut app = Self {
            store,
            api,
            session: Session::Starting,
            pending: None,
            token_input: String::new(),
            auth_error: None,
            repos: vec![],
            rows: vec![],
            filter: Filter::default(),
            counts: HashMap::new(),
            languages: vec![],
            cards: false,
            sidebar_width: 240.,
            sidebar_visible: true,
            detail: None,
            unstar_candidate: None,
            avatars: Avatars::default(),
            system_language,
            language,
            appearance,
            #[cfg(target_os = "macos")]
            settings_menu: None,
        };
        app.reload()?;
        Ok(app)
    }

    fn reload(&mut self) -> Result<(), store::Error> {
        self.repos = self.store.load()?;
        let mut languages = BTreeSet::new();
        for repo in &self.repos {
            if let Some(language) = repo.language.as_ref().filter(|s| !s.is_empty()) {
                languages.insert(language.clone());
            }
        }
        if self
            .filter
            .language
            .as_ref()
            .is_some_and(|l| !languages.contains(l))
        {
            self.filter.language = None;
        }
        self.languages = languages.into_iter().collect();
        self.refresh();
        Ok(())
    }

    fn refresh(&mut self) {
        self.counts.clear();
        for repo in &self.repos {
            *self.counts.entry(repo.category().to_owned()).or_default() += 1;
        }
        self.rows = self.filter.results(&self.repos);
    }

    fn files(&mut self, ui: &mut Ui<'_>) {
        for key in ["import", "export"] {
            match ui.file_dialog_outcome(key) {
                Some(FileDialogOutcome::Chosen([path])) if key == "import" => {
                    let imported = self
                        .store
                        .import(path)
                        .and_then(|n| self.reload().map(|_| n));
                    match imported {
                        Ok(count) => {
                            ui.toast(t!("imported", count = count))
                                .key("status")
                                .success();
                        }
                        Err(error) => report(ui, error),
                    }
                }
                Some(FileDialogOutcome::Chosen([path])) => match self.store.export(path) {
                    Ok(()) => {
                        ui.toast(t!("exported")).key("status").success();
                    }
                    Err(error) => report(ui, error),
                },
                Some(FileDialogOutcome::Unavailable) => {
                    ui.toast(t!("error-dialog")).key("status").danger();
                }
                _ => {}
            }
        }
    }

    fn sync(&mut self, ui: &Ui<'_>) {
        let api = self.api.clone();
        self.pending = Some(Job::start(ui, move || api.stars().map(Completion::Synced)));
    }

    fn finish(&mut self, ui: &mut Ui<'_>, event: Completion) -> Result<(), store::Error> {
        match event {
            Completion::Restored(RestoredSession::SignedOut) => self.session = Session::Login,
            Completion::Restored(RestoredSession::Existing) => self.session = Session::Online,
            Completion::Restored(RestoredSession::FromSwift) => {
                self.session = Session::Online;
                // A full sync prunes absent IDs. Don't discard offline imports on launch.
                if self.repos.is_empty() {
                    self.sync(ui);
                }
            }
            Completion::Connected => {
                if self.session == Session::Online {
                    ui.close_dialog("token");
                    ui.toast(t!("token-updated")).key("status").success();
                }
                self.session = Session::Online;
                self.auth_error = None;
                self.token_input.clear();
                self.sync(ui);
            }
            Completion::Synced(remote) => {
                self.store.sync(remote)?;
                self.reload()?;
                ui.toast(t!("synced", count = self.repos.len()))
                    .key("status")
                    .success();
            }
            Completion::Unstarred(id, name) => {
                self.store.remove(id)?;
                self.reload()?;
                ui.toast(t!("unstarred", repo = &name))
                    .key("status")
                    .success();
            }
            Completion::SignedOut => {
                ui.close_toast("status");
                self.session = Session::Login;
                self.detail = None;
                self.unstar_candidate = None;
                self.filter = Filter::default();
                self.avatars = Avatars::default();
                self.cards = false;
                self.auth_error = None;
                self.store.clear_repositories()?;
                self.reload()?;
            }
        }
        Ok(())
    }

    fn poll(&mut self, ui: &mut Ui<'_>) {
        let Some(result) = self.pending.as_ref().and_then(Job::poll) else {
            return;
        };
        self.pending = None;
        match result {
            Ok(event) => {
                if let Err(error) = self.finish(ui, event) {
                    report(ui, error);
                }
            }
            Err(error) if self.session == Session::Starting || self.session == Session::Login => {
                self.session = Session::Login;
                self.auth_error = Some(error);
            }
            Err(error) if ui.is_dialog_open("token") => self.auth_error = Some(error),
            Err(error) => {
                ui.toast(format::message(&error)).key("status").danger();
            }
        }
    }

    fn confirm_unstar(&mut self, ui: &mut Ui<'_>) {
        let Some((id, name)) = &self.unstar_candidate else {
            return;
        };
        let confirmed = ui
            .alert_dialog("unstar", t!("unstar-title"))
            .description(t!("unstar-message", repo = name))
            .cancel(t!("cancel"))
            .confirm(t!("confirm-unstar"))
            .danger()
            .confirmed();
        if confirmed {
            let (id, name) = (*id, name.clone());
            let api = self.api.clone();
            self.pending = Some(Job::start(ui, move || {
                api.unstar(&name)?;
                Ok(Completion::Unstarred(id, name))
            }));
            self.detail = None;
        }
        if !ui.is_dialog_open("unstar") {
            self.unstar_candidate = None;
        }
    }
}

impl App for StarMagpie {
    fn update(&mut self, app: &mut cpui::AppControl<'_>) {
        if !app.windows().contains(&cpui::Window::MAIN) {
            app.quit();
            return;
        }
        #[cfg(target_os = "macos")]
        {
            if self.settings_menu.is_none() {
                self.settings_menu = macos::SettingsMenu::install(app.waker());
            }
            if self
                .settings_menu
                .as_ref()
                .is_some_and(|menu| menu.take_request())
            {
                app.open_window(settings::window(), settings::options());
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.window() == settings::window() {
            self.settings(ui);
            return;
        }
        if ui.shortcut_pressed(cpui::Shortcut::command(',')) {
            ui.open_window(settings::window(), settings::options());
        }
        ui.set_toast_position(if self.detail.is_some() {
            ToastPosition::TopCenter
        } else {
            ToastPosition::BottomCenter
        });
        self.poll(ui);
        match self.session {
            Session::Starting => {
                if self.pending.is_none() {
                    let try_swift = match self.store.begin_swift_sign_in() {
                        Ok(first_start) => first_start,
                        Err(error) => {
                            report(ui, error);
                            false
                        }
                    };
                    let api = self.api.clone();
                    self.pending = Some(Job::start(ui, move || {
                        api.restore_session(try_swift).map(Completion::Restored)
                    }));
                }
                ui.column().fill().center().gap(12).children(|ui| {
                    ui.spinner();
                    ui.text(t!("starting"));
                });
            }
            Session::Login => self.login(ui),
            Session::Local | Session::Online => {
                self.files(ui);
                self.avatars.poll();
                ui.column()
                    .fill()
                    .disabled(self.detail.is_some())
                    .children(|ui| self.browser(ui));
                self.update_token(ui);
                self.sign_out_dialog(ui);
                self.details(ui);
                self.confirm_unstar(ui);
            }
        }
    }
}
