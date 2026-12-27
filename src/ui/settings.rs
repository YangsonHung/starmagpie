use super::{AccountAction, Avatars, Job, Session, StarMagpie, format, report, styled_theme};
use crate::github;
use crate::preferences::{Accent, Global, Library, Size, SyncMode};
use crate::readme;
use cpui::{Appearance, Color, IconName as Icon, Key, Options, Shortcut, Ui, Window, t};

pub(super) fn window() -> Window {
    Window::named("settings")
}

pub(super) fn options() -> Options {
    Options::new(t!("settings").to_string())
        .size(740, 514)
        .min_size(690, 440)
        .integrated_title_bar(true)
        .centered()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Page {
    General,
    Appearance,
    Browser,
    Reading,
    Network,
    Data,
    Accounts,
    About,
}

const PAGES: [(Page, &str, Icon); 8] = [
    (Page::General, "general", Icon::Settings),
    (Page::Appearance, "appearance-group", Icon::Palette),
    (Page::Browser, "browsing", Icon::Monitor),
    (Page::Reading, "reading", Icon::FileText),
    (Page::Network, "network", Icon::Refresh),
    (Page::Data, "manage-data", Icon::Database),
    (Page::Accounts, "accounts", Icon::Users),
    (Page::About, "about", Icon::Info),
];

pub(super) enum Update {
    Available(semver::Version),
    Current,
    Missing,
    Failed(github::Error),
}

fn group(ui: &mut Ui<'_>, title: &str, scope: &str, body: impl FnOnce(&mut Ui<'_>)) {
    ui.column().w_fill().gap(8).children(|ui| {
        ui.row().w_fill().children(|ui| {
            ui.text(t!(title)).font_semibold();
            ui.spacer();
            if !scope.is_empty() {
                ui.text(scope).muted().text_sm().truncate();
            }
        });
        ui.column()
            .w_fill()
            .bg_surface()
            .bordered()
            .rounded(11)
            .px(14)
            .children(body);
    });
}

fn row(ui: &mut Ui<'_>, label: impl std::fmt::Display, body: impl FnOnce(&mut Ui<'_>)) {
    ui.row().w_fill().gap(8).py(10).children(|ui| {
        ui.text(label).w_fill().truncate();
        body(ui);
    });
}

fn select<T: PartialEq + Clone>(ui: &mut Ui<'_>, key: &str, value: &mut T, items: &[(T, &str)]) {
    let options: Vec<_> = items
        .iter()
        .map(|(item, label)| (item.clone(), t!(*label).to_string()))
        .collect();
    row(ui, t!(key), |ui| {
        ui.select(value, &options).w(190).aria_label(t!(key));
    });
}

fn toggle(ui: &mut Ui<'_>, key: &str, value: &mut bool) {
    row(ui, t!(key), |ui| {
        ui.switch(value, "").aria_label(t!(key));
    });
}

const SIZES: [(Size, &str); 3] = [
    (Size::Small, "small"),
    (Size::Standard, "standard"),
    (Size::Large, "large"),
];

impl StarMagpie {
    pub(super) fn settings(&mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let sidebar = if theme.is_dark() {
            Color::hex(0x1c2024)
        } else {
            Color::hex(0xedeef1)
        };
        let mut title = "";
        ui.set_title(t!("settings"));
        ui.row().fill().children(|ui| {
            ui.column().w(184).h_fill().bg(sidebar).children(|ui| {
                ui.row().w_fill().h(50).drag_window().children(|_| {});
                ui.scroll().fill().px(9).gap(3).children(|ui| {
                    let previous = self.settings_page;
                    for (page, label, icon) in PAGES {
                        if matches!(page, Page::Browser | Page::Accounts) {
                            ui.column().h(9).children(|_| {});
                        }
                        let mut style = theme;
                        style.radius_sm = 8.;
                        if self.settings_page == page {
                            style.muted = theme.accent;
                            style.foreground = theme.accent_foreground;
                            style.muted_foreground = theme.accent_foreground;
                        }
                        ui.with_theme(style, |ui| {
                            ui.sidebar_item(&mut self.settings_page, page, t!(label))
                                .icon(icon)
                                .disabled(self.account_action.is_some() && self.pending.is_some());
                        });
                    }
                    if previous != self.settings_page
                        && self.pending.is_none()
                        && self.account_action.take().is_some()
                    {
                        self.token_input.clear();
                        self.auth_error = None;
                    }
                });
            });
            ui.column().w(1).h_fill().bg(theme.border).children(|_| {});
            ui.column().fill().children(|ui| {
                for (page, label, _) in PAGES {
                    if self.settings_page == page {
                        title = label;
                    }
                }
                ui.row().w_fill().h(50).px(24).drag_window().children(|ui| {
                    ui.heading(t!(title)).text_size(15).font_semibold();
                });
                ui.separator();
                ui.key((self.settings_page, self.api.account_id), |ui| {
                    ui.scroll()
                        .fill()
                        .p(22)
                        .gap(20)
                        .children(|ui| self.settings_content(ui));
                });
            });
        });
        if ui.key_pressed(Key::Escape) || ui.shortcut_pressed(Shortcut::command('w')) {
            ui.close_window();
        }
    }

    fn settings_content(&mut self, ui: &mut Ui<'_>) {
        let mut global = self.global;
        let mut prefs = self.prefs;
        let original = self.prefs;
        let scope = self.active_name();
        let all = t!("global").to_string();
        let has_library = matches!(self.session, Session::Local | Session::Online);
        match self.settings_page {
            Page::General => group(ui, "application", &all, |ui| {
                select(
                    ui,
                    "language",
                    &mut global.language,
                    &[("", "system"), ("en-US", "english"), ("zh-CN", "chinese")],
                );
                ui.separator();
                select(
                    ui,
                    "launch-library",
                    &mut global.start_local,
                    &[(false, "last-library"), (true, "local-library")],
                );
            }),
            Page::Appearance => {
                group(ui, "theme", &all, |ui| {
                    select(
                        ui,
                        "appearance",
                        &mut global.appearance,
                        &[
                            (Appearance::System, "system"),
                            (Appearance::Light, "light"),
                            (Appearance::Dark, "dark"),
                        ],
                    );
                    ui.separator();
                    select(
                        ui,
                        "accent",
                        &mut global.accent,
                        &[
                            (Accent::Blue, "blue"),
                            (Accent::Purple, "purple"),
                            (Accent::Green, "green"),
                            (Accent::Orange, "orange"),
                        ],
                    );
                });
                group(ui, "interface", &all, |ui| {
                    select(ui, "font-size", &mut global.size, &SIZES);
                    ui.separator();
                    select(
                        ui,
                        "density",
                        &mut global.compact,
                        &[(false, "standard"), (true, "compact")],
                    );
                });
            }
            Page::Browser | Page::Reading if !has_library => {
                ui.text(t!("select-library")).muted();
                if ui.button(t!("accounts")).clicked() {
                    self.settings_page = Page::Accounts;
                }
            }
            Page::Browser => group(ui, "card-fields", &scope, |ui| {
                toggle(ui, "avatar", &mut prefs.avatar);
                ui.separator();
                toggle(ui, "description", &mut prefs.description);
                ui.separator();
                toggle(ui, "topics-category", &mut prefs.topics);
                ui.separator();
                toggle(ui, "star-count", &mut prefs.stars);
                ui.separator();
                toggle(ui, "updated-date", &mut prefs.updated);
            }),
            Page::Reading => {
                if self.session == Session::Online {
                    group(ui, "readme", &scope, |ui| {
                        select(
                            ui,
                            "readme-mode",
                            &mut prefs.load_readme,
                            &[(true, "load-auto"), (false, "load-manual")],
                        );
                        ui.separator();
                        select(ui, "body-size", &mut prefs.reading_size, &SIZES);
                        ui.separator();
                        toggle(ui, "remote-images", &mut prefs.remote_images);
                    });
                }
                group(ui, "notes", &scope, |ui| {
                    toggle(ui, "expand-default", &mut prefs.expand_notes)
                });
            }
            Page::Network => {
                if self.session == Session::Online {
                    group(ui, "star-sync", &t!("current-account").to_string(), |ui| {
                        row(ui, &scope, |ui| {
                            if ui
                                .button(t!("sync-now"))
                                .primary()
                                .loading(self.syncing)
                                .disabled(
                                    self.busy() || self.unsaved() || self.account_action.is_some(),
                                )
                                .clicked()
                            {
                                self.sync(ui);
                            }
                        });
                        ui.separator();
                        select(
                            ui,
                            "auto-sync",
                            &mut prefs.sync,
                            &[
                                (SyncMode::Off, "off"),
                                (SyncMode::Startup, "on-startup"),
                                (SyncMode::Minutes(15), "every-15"),
                                (SyncMode::Minutes(30), "every-30"),
                                (SyncMode::Minutes(60), "hourly"),
                                (SyncMode::Minutes(120), "every-two-hours"),
                                (SyncMode::Minutes(1440), "daily"),
                            ],
                        );
                        ui.separator();
                        row(ui, t!("last-sync"), |ui| {
                            let last = self
                                .last_sync
                                .map(|time| format::date(time, true))
                                .unwrap_or_else(|| t!("never").to_string());
                            ui.text(last).muted();
                        });
                    });
                } else {
                    ui.text(t!("sync-offline")).muted();
                }
                group(ui, "network-options", &all, |ui| {
                    select(
                        ui,
                        "proxy",
                        &mut global.direct,
                        &[(false, "system"), (true, "direct")],
                    );
                });
            }
            Page::Data => {
                if has_library {
                    group(ui, "repository-data", &scope, |ui| {
                        row(ui, t!("archive"), |ui| {
                            let busy = self.busy()
                                || self.detail.is_some()
                                || self.account_action.is_some();
                            if ui.button(t!("import")).disabled(busy).clicked() {
                                self.choose_archive(ui, true);
                            }
                            if ui
                                .button(t!("export"))
                                .disabled(busy || self.repos.is_empty())
                                .clicked()
                            {
                                self.choose_archive(ui, false);
                            }
                        });
                        if self.session == Session::Online {
                            ui.separator();
                            row(ui, t!("avatars"), |ui| {
                                if ui.button(t!("reload")).clicked() {
                                    self.avatars = Avatars::default();
                                    ui.waker().wake();
                                }
                            });
                        }
                    });
                }
                group(ui, "defaults", "", |ui| {
                    if has_library {
                        row(ui, t!("library-defaults"), |ui| {
                            if ui.button(t!("reset")).clicked() {
                                prefs = Library::default();
                            }
                        });
                        ui.separator();
                    }
                    row(ui, t!("app-defaults"), |ui| {
                        if ui.button(t!("reset")).clicked() {
                            global = Global::default();
                        }
                    });
                });
            }
            Page::Accounts => self.account_settings(ui),
            Page::About => self.about(ui),
        }
        if global != self.global {
            self.save_global(ui, global);
        }
        if prefs != original {
            if let Err(error) = self.active_store().write_json("library", &prefs) {
                report(ui, error);
                return;
            }
            self.update_detail_preferences(&prefs);
            self.prefs = prefs;
            self.filter.sort = prefs.sort;
            self.filter.ascending = prefs.ascending;
            self.refresh();
            ui.waker().wake();
        }
    }

    fn save_global(&mut self, ui: &mut Ui<'_>, global: Global) {
        let mut api = self.api.clone();
        if global.direct != self.global.direct
            && let Err(error) = api.set_direct(global.direct)
        {
            ui.toast(format::message(&error)).danger();
            return;
        }
        if let Err(error) = self.store.save_global(&global) {
            report(ui, error);
            return;
        }
        self.api = api;
        if self.global.language != global.language {
            let language = if global.language.is_empty() {
                &self.system_language
            } else {
                global.language
            };
            ui.set_language(language);
            #[cfg(target_os = "macos")]
            if let Some(menu) = &self.settings_menu {
                menu.localize();
            }
        }
        self.global = global;
        ui.set_themes(styled_theme(false, global), styled_theme(true, global));
        ui.set_appearance(global.appearance);
        ui.set_text_scale(global.text_scale());
        ui.waker().wake();
    }

    fn account_settings(&mut self, ui: &mut Ui<'_>) {
        if let Some(action) = self.account_action {
            self.account_form(ui, action);
            return;
        }
        let disabled = !self.can_change_account();
        let mut action = None;
        let mut switch = None;
        group(ui, "switch-account", "", |ui| {
            for user in &self.accounts {
                row(ui, format!("@{}", user.login), |ui| {
                    if self.api.account_id == Some(user.id) {
                        ui.text(t!("current-account")).muted();
                        return;
                    }
                    if self.signed_in.contains(&user.id) {
                        if ui.button(t!("switch")).disabled(disabled).clicked() {
                            switch = Some(Some(user.id));
                        }
                        if ui.button(t!("sign-out")).disabled(disabled).clicked() {
                            action = Some(AccountAction::SignOut(user.id));
                        }
                    } else if ui.button(t!("sign-in")).disabled(disabled).clicked() {
                        action = Some(AccountAction::Login(user.id));
                    }
                    if ui.button(t!("remove")).disabled(disabled).clicked() {
                        action = Some(AccountAction::Remove(user.id));
                    }
                });
                ui.separator();
            }
            row(ui, t!("local-library"), |ui| {
                if self.session == Session::Local {
                    ui.text(t!("in-use")).muted();
                } else if ui.button(t!("switch")).disabled(disabled).clicked() {
                    switch = Some(None);
                }
            });
            ui.separator();
            row(ui, "GitHub", |ui| {
                if ui
                    .button(t!("add-account"))
                    .primary()
                    .disabled(disabled)
                    .clicked()
                {
                    action = Some(AccountAction::Add);
                }
            });
        });
        if let Some(id) = self.api.account_id {
            group(ui, "manage-accounts", &self.active_name(), |ui| {
                ui.flow().w_fill().py(12).gap(8).children(|ui| {
                    if ui.button(t!("update-token")).disabled(disabled).clicked() {
                        action = Some(AccountAction::Update(id));
                    }
                    if ui.button(t!("sign-out")).disabled(disabled).clicked() {
                        action = Some(AccountAction::SignOut(id));
                    }
                    if ui
                        .button(t!("remove-account"))
                        .danger()
                        .disabled(disabled)
                        .clicked()
                    {
                        action = Some(AccountAction::Remove(id));
                    }
                });
            });
        }
        if let Some(id) = switch {
            self.switch_to(ui, id);
        }
        if let Some(action) = action {
            self.begin_account_action(action);
            ui.request_repaint();
        }
    }

    fn about(&mut self, ui: &mut Ui<'_>) {
        if let Some(result) = self.update_check.as_ref().and_then(Job::poll) {
            self.update_check = None;
            self.update_status = Some(match result {
                Ok(version)
                    if version > semver::Version::parse(env!("CARGO_PKG_VERSION")).unwrap() =>
                {
                    Update::Available(version)
                }
                Ok(_) => Update::Current,
                Err(github::Error::Http(404)) => Update::Missing,
                Err(error) => Update::Failed(error),
            });
        }
        group(ui, "about", "StarMagpie", |ui| {
            row(
                ui,
                format!("StarMagpie {}", env!("CARGO_PKG_VERSION")),
                |ui| {
                    if ui
                        .button(t!("check-updates"))
                        .disabled(self.update_check.is_some())
                        .loading(self.update_check.is_some())
                        .clicked()
                    {
                        let api = self.api.clone();
                        self.update_check = Some(Job::start(ui, move || api.latest_version()));
                        self.update_status = None;
                    }
                },
            );
            if let Some(status) = &self.update_status {
                ui.separator();
                let danger = ui.theme().danger;
                ui.column().w_fill().py(10).children(|ui| match status {
                    Update::Available(version) => row(
                        ui,
                        t!("new-release", version = version.to_string().as_str()),
                        |ui| {
                            link(
                                ui,
                                "download",
                                "https://github.com/YangsonHung/starmagpie/releases/latest",
                            )
                        },
                    ),
                    Update::Current => {
                        ui.text(t!("up-to-date")).muted();
                    }
                    Update::Missing => {
                        ui.text(t!("no-release")).muted();
                    }
                    Update::Failed(error) => {
                        ui.text(format::message(error)).w_fill().text_color(danger);
                    }
                });
            }
            ui.separator();
            row(ui, t!("license"), |ui| {
                link(
                    ui,
                    "gpl",
                    "https://github.com/YangsonHung/starmagpie/blob/main/LICENSE",
                )
            });
            ui.separator();
            row(ui, t!("feedback"), |ui| {
                link(
                    ui,
                    "issues",
                    "https://github.com/YangsonHung/starmagpie/issues",
                )
            });
        });
    }
}

fn link(ui: &mut Ui<'_>, key: &str, url: &str) {
    if ui.button(t!(key)).link().icon(Icon::ExternalLink).clicked() && !readme::open_link(url) {
        ui.toast(t!("error-link")).danger();
    }
}
