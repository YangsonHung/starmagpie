mod accounts;
mod auth;
mod browser;
mod detail;
mod format;
#[cfg(target_os = "macos")]
mod macos;
mod settings;

#[cfg(test)]
mod tests;

use crate::github::{self, GitHub, User};
use crate::library::{Filter, Repository};
use crate::preferences::{Accent, Global, Library};
use crate::store::{self, Store};
use browser::Avatars;
use chrono::{DateTime, Utc};
use cpui::Window;
use cpui::{App, Color, FileDialogOutcome, Theme, ToastPosition, Ui, t};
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
    Restored(Vec<User>),
    Connected(User),
    Synced(u64, Vec<Repository>),
    Unstarred(u64, i64),
    SignedOut(u64, bool),
}

#[derive(Clone, Copy, PartialEq)]
enum AccountAction {
    Add,
    Login(u64),
    Update(u64),
    SignOut(u64),
    Remove(u64),
}

enum SyncRetry {
    FailedAt(DateTime<Utc>),
    LimitedUntil(DateTime<Utc>),
    NeedsToken,
}

pub struct StarMagpie {
    // This connection never changes. It owns offline data and application preferences.
    store: Store,
    account_store: Option<Store>,
    accounts: Vec<User>,
    signed_in: Vec<u64>,
    account_action: Option<AccountAction>,
    global: Global,
    prefs: Library,
    settings_page: settings::Page,
    update_check: Option<Job<semver::Version>>,
    update_status: Option<settings::Update>,
    file_dialog: Option<(Window, Option<u64>)>,
    last_sync: Option<DateTime<Utc>>,
    syncing: bool,
    sync_retries: HashMap<u64, SyncRetry>,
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
    detail: Option<Detail>,
    unstar_candidate: Option<(i64, String)>,
    avatars: Avatars,
    system_language: String,
    #[cfg(target_os = "macos")]
    settings_menu: Option<macos::SettingsMenu>,
}

#[cfg(test)]
fn theme(dark: bool) -> Theme {
    styled_theme(dark, Global::default())
}

fn styled_theme(dark: bool, prefs: Global) -> Theme {
    let base = if dark { Theme::dark() } else { Theme::light() };
    let mut theme = base
        .with_accent(Color::hex(match (prefs.accent, dark) {
            (Accent::Blue, true) => 0x0a78f5,
            (Accent::Blue, false) => 0x0769dc,
            (Accent::Green, _) => 0x147955,
            (Accent::Purple, _) => 0x7650c9,
            (Accent::Orange, _) => 0xb35417,
        }))
        .with_font_size(13)
        .with_radius(7);
    theme.accent_foreground = Color::hex(0xffffff);
    theme.control_height_sm = 24.;
    theme.control_height = 30.;
    theme.row_height = if prefs.compact { 26. } else { 30. };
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
        let global = store.global()?;
        if !global.language.is_empty() {
            cpui::i18n::set_language(global.language);
        }
        let accounts = store.read_json("accounts")?;
        Ok(Self {
            store,
            account_store: None,
            accounts,
            signed_in: Vec::new(),
            account_action: None,
            global,
            prefs: Library::default(),
            settings_page: settings::Page::General,
            update_check: None,
            update_status: None,
            file_dialog: None,
            last_sync: None,
            syncing: false,
            sync_retries: HashMap::new(),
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
            detail: None,
            unstar_candidate: None,
            avatars: Avatars::default(),
            system_language,
            #[cfg(target_os = "macos")]
            settings_menu: None,
        })
    }

    pub fn window_options(&self, options: cpui::Options) -> cpui::Options {
        options
            .themes(
                styled_theme(false, self.global),
                styled_theme(true, self.global),
            )
            .appearance(self.global.appearance)
            .text_scale(self.global.text_scale())
    }

    fn active_store(&self) -> &Store {
        self.account_store.as_ref().unwrap_or(&self.store)
    }

    fn busy(&self) -> bool {
        self.pending.is_some() || self.file_dialog.is_some() || self.unstar_candidate.is_some()
    }

    fn restore_filter(&mut self) {
        self.filter = Filter {
            sort: self.prefs.sort,
            ascending: self.prefs.ascending,
            ..Filter::default()
        };
    }

    fn reload(&mut self) -> Result<(), store::Error> {
        self.repos = self.active_store().load()?;
        self.reindex();
        Ok(())
    }

    fn reindex(&mut self) {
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
    }

    fn refresh(&mut self) {
        self.counts.clear();
        for repo in &self.repos {
            *self.counts.entry(repo.category().to_owned()).or_default() += 1;
        }
        self.rows = self.filter.results(&self.repos);
    }

    fn files(&mut self, ui: &mut Ui<'_>) {
        let Some((window, owner)) = self.file_dialog else {
            return;
        };
        if ui.window() != window {
            return;
        }
        for key in ["import", "export"] {
            let Some(result) = ui.file_dialog_outcome(key) else {
                continue;
            };
            self.file_dialog = None;
            if self.api.account_id != owner {
                return;
            }
            match result {
                FileDialogOutcome::Chosen([path]) if key == "import" => {
                    let db = self.account_store.as_mut().unwrap_or(&mut self.store);
                    match db.import(path).and_then(|n| self.reload().map(|_| n)) {
                        Ok(count) => {
                            ui.toast(t!("imported", count = count))
                                .key("status")
                                .success();
                        }
                        Err(error) => report(ui, error),
                    }
                }
                FileDialogOutcome::Chosen([path]) => match self.active_store().export(path) {
                    Ok(()) => {
                        ui.toast(t!("exported")).key("status").success();
                    }
                    Err(error) => report(ui, error),
                },
                FileDialogOutcome::Unavailable => {
                    ui.toast(t!("error-dialog")).key("status").danger();
                }
                _ => {}
            }
            ui.waker().wake();
        }
    }

    fn sync(&mut self, ui: &Ui<'_>) {
        let Some(id) = self.api.account_id else {
            return;
        };
        if self.busy() || self.unsaved() || self.account_action.is_some() {
            return;
        }
        let api = self.api.clone();
        self.syncing = true;
        self.pending = Some(Job::start(ui, move || {
            api.stars().map(|repos| Completion::Synced(id, repos))
        }));
    }

    fn schedule_sync(&mut self, ui: &mut Ui<'_>) {
        let Some(id) = self.api.account_id else {
            return;
        };
        let now = Utc::now();
        let retry = self.sync_retries.get(&id);
        let last = match retry {
            Some(SyncRetry::NeedsToken) => return,
            Some(SyncRetry::FailedAt(time)) => Some(*time),
            _ => self.last_sync,
        };
        let Some(mut wait) = self.prefs.sync.delay(last, now) else {
            return;
        };
        if let Some(SyncRetry::LimitedUntil(reset)) = retry {
            wait = wait.max((*reset - now).to_std().unwrap_or_default());
        }
        if wait.is_zero() {
            self.sync(ui);
        } else {
            ui.request_repaint_after(wait);
        }
    }

    fn finish(&mut self, ui: &mut Ui<'_>, event: Completion) -> Result<(), store::Error> {
        match event {
            Completion::Restored(users) => self.restore(ui, users)?,
            Completion::Connected(user) => self.connected(ui, user)?,
            Completion::Synced(id, remote) if Some(id) == self.api.account_id => {
                let db = self.account_store.as_mut().ok_or(store::Error::Storage)?;
                self.last_sync = Some(db.sync(remote)?);
                self.sync_retries.remove(&id);
                self.reload()?;
                ui.toast(t!("synced", count = self.repos.len()))
                    .key("status")
                    .success();
            }
            Completion::Unstarred(owner, id) if Some(owner) == self.api.account_id => {
                self.active_store().remove(id)?;
                self.reload()?;
                ui.toast(t!("unstarred")).key("status").success();
            }
            Completion::SignedOut(id, remove) => self.disconnected(id, remove)?,
            Completion::Synced(..) | Completion::Unstarred(..) => {}
        }
        Ok(())
    }

    fn poll(&mut self, ui: &mut Ui<'_>) {
        // Don't replace the editor with a freshly fetched record while its save needs retry.
        if self.syncing && self.unsaved() {
            return;
        }
        let Some(result) = self.pending.as_ref().and_then(Job::poll) else {
            return;
        };
        self.pending = None;
        let syncing = std::mem::take(&mut self.syncing);
        if syncing && let Some(id) = self.api.account_id {
            // Ordinary failures use the current interval, even if the user later changes it.
            // A successful database commit clears this entry.
            let now = Utc::now();
            let retry = match &result {
                Err(github::Error::RateLimit(Some(reset))) if *reset > now => {
                    SyncRetry::LimitedUntil(*reset)
                }
                Err(github::Error::InvalidToken | github::Error::MissingToken) => {
                    SyncRetry::NeedsToken
                }
                _ => SyncRetry::FailedAt(now),
            };
            self.sync_retries.insert(id, retry);
        }
        match result {
            Ok(event) => {
                if let Err(error) = self.finish(ui, event) {
                    if self.session == Session::Starting {
                        self.session = Session::Login
                    }
                    report(ui, error);
                }
            }
            Err(error) if self.session == Session::Starting => {
                self.session = Session::Login;
                if self.global.start_local {
                    self.switch_to(ui, None);
                    ui.toast(format::message(&error)).danger();
                } else {
                    self.auth_error = Some(error);
                }
            }
            Err(error) if self.account_action.is_some() || self.session == Session::Login => {
                self.auth_error = Some(error);
            }
            Err(error) => {
                ui.toast(format::message(&error)).key("status").danger();
            }
        }
        ui.waker().wake();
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
        if confirmed && let Some(owner) = self.api.account_id {
            let (id, name) = (*id, name.clone());
            let api = self.api.clone();
            self.pending = Some(Job::start(ui, move || {
                api.unstar(&name)?;
                Ok(Completion::Unstarred(owner, id))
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
        if !app.windows().contains(&settings::window()) {
            if self.account_action.take().is_some() {
                self.token_input.clear();
                self.auth_error = None;
            }
            if self
                .file_dialog
                .is_some_and(|(owner, _)| owner == settings::window())
            {
                self.file_dialog = None;
            }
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
                app.open_window(settings::window(), self.window_options(settings::options()));
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.poll(ui);
        self.files(ui);
        if ui.window() == settings::window() {
            self.settings(ui);
            return;
        }
        if ui.shortcut_pressed(cpui::Shortcut::command(',')) {
            ui.open_window(settings::window(), self.window_options(settings::options()));
        }
        ui.set_toast_position(if self.detail.is_some() {
            ToastPosition::TopCenter
        } else {
            ToastPosition::BottomCenter
        });
        self.schedule_sync(ui);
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
                let previous = self.prefs;
                self.avatars.poll();
                let owner = self.api.account_id;
                ui.key(owner, |ui| {
                    ui.column()
                        .fill()
                        .disabled(self.detail.is_some() || self.file_dialog.is_some())
                        .children(|ui| self.browser(ui));
                });
                if self.api.account_id != owner {
                    return;
                }
                self.prefs.sort = self.filter.sort;
                self.prefs.ascending = self.filter.ascending;
                if previous != self.prefs
                    && let Err(error) = self.active_store().write_json("library", &self.prefs)
                {
                    self.prefs = previous;
                    self.filter.sort = previous.sort;
                    self.filter.ascending = previous.ascending;
                    self.refresh();
                    report(ui, error);
                }
                ui.key(("details", owner), |ui| self.details(ui));
                self.confirm_unstar(ui);
            }
        }
    }
}
