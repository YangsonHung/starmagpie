use super::browser::{Action, Avatars, chip};
use super::{Job, Session, StarMagpie, format, report};
use crate::github::{self, GitHub};
use crate::library::{CATEGORIES, Repository, UNCATEGORIZED};
use crate::readme::{Preview, Style};
use crate::store;
use cpui::{IconName as Icon, Key, Place, Ui, t};

pub(super) struct Detail {
    id: i64,
    full_name: String,
    expanded: bool,
    unsaved: bool,
    readme: Readme,
}

enum Readme {
    Offline,
    Waiting,
    Loading(Job<Option<String>>),
    Empty,
    Failed(github::Error),
    Loaded {
        html: String,
        preview: Option<Preview>,
    },
    RenderFailed,
}

impl Readme {
    fn load(ui: &Ui<'_>, api: Option<&GitHub>, name: &str) -> Self {
        let Some(api) = api else { return Self::Offline };
        let api = api.clone();
        let name = name.to_owned();
        Self::Loading(Job::start(ui, move || api.readme(&name)))
    }

    fn show(
        &mut self,
        ui: &mut Ui<'_>,
        api: Option<&GitHub>,
        name: &str,
        visible: bool,
        style: Style,
    ) {
        if let Self::Loading(job) = self
            && let Some(result) = job.poll()
        {
            *self = match result {
                Ok(Some(html)) => Self::Loaded {
                    html,
                    preview: None,
                },
                Ok(None) => Self::Empty,
                Err(error) => Self::Failed(error),
            };
        }
        ui.column().fill().p(20).gap(8).children(|ui| {
            ui.text(t!("readme")).font_semibold();
            let (_, area) = ui
                .column()
                .fill()
                .bordered()
                .rounded(8)
                .center()
                .p(14)
                .gap(10)
                .children_with_response(|ui| match self {
                    Self::Offline => {
                        ui.text(t!("readme-offline")).muted();
                    }
                    Self::Waiting => {
                        if ui.button(t!("load-readme")).clicked() {
                            *self = Self::load(ui, api, name);
                        }
                    }
                    Self::Loading(_) => {
                        ui.spinner();
                        ui.text(t!("readme-loading")).muted();
                    }
                    Self::Empty => {
                        ui.icon(Icon::FileText).size(36);
                        ui.heading(t!("readme-empty"));
                        ui.text(t!("readme-hint")).muted();
                    }
                    Self::Failed(_) | Self::RenderFailed => {
                        ui.heading(t!("readme-failed"));
                        if let Self::Failed(error) = self {
                            ui.text(format::message(error))
                                .w_fill()
                                .text_align(cpui::Align::Center)
                                .muted();
                        } else {
                            ui.text(t!("error-webview")).muted();
                        }
                        if ui.button(t!("retry")).icon(Icon::Refresh).clicked() {
                            *self = Self::load(ui, api, name);
                        }
                    }
                    Self::Loaded { .. } => {}
                });

            if let Self::Loaded { html, preview } = self {
                // CPUI supplies the previous layout's logical coordinates. Wait
                // for a real viewport instead of covering the window at (0, 0).
                let rect = area.rect().inset(2., 2.);
                if rect.w <= 0. || rect.h <= 0. {
                    ui.request_repaint();
                    return;
                }
                let result = match preview {
                    Some(view) => view.update(rect, name, html, visible, style),
                    None if visible => {
                        Preview::new(ui, rect, name, html, style).map(|view| *preview = Some(view))
                    }
                    None => Ok(()),
                };
                if result.is_err() {
                    *self = Self::RenderFailed;
                    ui.request_repaint();
                }
            }
        });
    }
}

impl StarMagpie {
    pub(super) fn unsaved(&self) -> bool {
        self.detail.as_ref().is_some_and(|detail| detail.unsaved)
    }

    pub(super) fn update_detail_preferences(&mut self, prefs: &crate::preferences::Library) {
        if let Some(detail) = &mut self.detail {
            if self.prefs.expand_notes != prefs.expand_notes {
                detail.expanded = prefs.expand_notes;
            }
            if self.prefs.load_readme
                && !prefs.load_readme
                && matches!(detail.readme, Readme::Loading(_))
            {
                detail.readme = Readme::Waiting;
            }
        }
    }

    pub(super) fn open_detail(&mut self, ui: &mut Ui<'_>, index: usize) {
        ui.close_toast("status");
        let repo = &mut self.repos[index];
        repo.last_viewed_at = Some(store::now());
        let result = self
            .account_store
            .as_ref()
            .unwrap_or(&self.store)
            .save(repo);
        let api = (self.session == Session::Online).then_some(&self.api);
        self.detail = Some(Detail {
            id: repo.id,
            full_name: repo.full_name.clone(),
            expanded: self.prefs.expand_notes,
            unsaved: result.is_err(),
            readme: if api.is_some() && !self.prefs.load_readme {
                Readme::Waiting
            } else {
                Readme::load(ui, api, &repo.full_name)
            },
        });
        if let Err(error) = result {
            report(ui, error);
        }
        ui.clear_focus();
        ui.request_repaint();
    }

    pub(super) fn details(&mut self, ui: &mut Ui<'_>) {
        let Some(detail) = &mut self.detail else {
            return;
        };
        let Some(index) = self.repos.iter().position(|repo| repo.id == detail.id) else {
            self.detail = None;
            return;
        };
        let repo = &mut self.repos[index];
        let api = (self.session == Session::Online).then_some(&self.api);
        if detail.full_name != repo.full_name {
            detail.full_name.clone_from(&repo.full_name);
            detail.readme = if api.is_some() && !self.prefs.load_readme {
                Readme::Waiting
            } else {
                Readme::load(ui, api, &repo.full_name)
            };
        }
        if matches!(detail.readme, Readme::Waiting) && self.prefs.load_readme {
            detail.readme = Readme::load(ui, api, &repo.full_name);
        }
        let style = Style {
            dark: ui.theme().is_dark(),
            size: self.prefs.reading_size,
            remote_images: self.prefs.remote_images,
        };

        let (width, height) = ui.window_size();
        let theme = ui.theme();
        let mut close = false;
        let mut action = None;
        let mut changed = false;
        let confirming = self.unstar_candidate.is_some();
        let (_, scrim) = ui
            .overlay(Place::Fill)
            .bg(theme.scrim)
            .center()
            .children_with_response(|ui| {
                ui.column()
                    .size((width - 64.).min(1120.), (height - 64.).min(760.))
                    .bg_surface()
                    .rounded(16)
                    .border(1, theme.border)
                    .shadow(38, 12, theme.shadow)
                    .overflow_hidden()
                    .children_with_response(|ui| {
                        let busy = self.pending.is_some()
                            || self.account_action.is_some()
                            || self.file_dialog.is_some()
                            || api.is_none()
                            || detail.unsaved;
                        (action, close) = header(ui, repo, &mut self.avatars, api, busy);
                        ui.separator();
                        ui.row().fill().items_start().children(|ui| {
                            ui.scroll()
                                .w(320)
                                .h_fill()
                                .p(18)
                                .gap(18)
                                .bg(theme.background)
                                .children(|ui| {
                                    ui.text(format::description(repo))
                                        .w_fill()
                                        .muted()
                                        .selectable();
                                    if !repo.topics.is_empty() {
                                        ui.flow().w_fill().gap(6).children(|ui| {
                                            for topic in repo.topics.iter().take(8) {
                                                chip(ui, topic, 280.);
                                            }
                                        });
                                    }
                                    statistics(ui, repo);
                                    metadata(ui, repo);
                                    let switching = self.account_action.is_some()
                                        || (self.pending.is_some() && !self.syncing);
                                    ui.column().w_fill().gap(18).disabled(switching).children(
                                        |ui| {
                                            changed = editor(ui, repo, &mut detail.expanded);
                                        },
                                    );
                                    if detail.unsaved {
                                        ui.text(t!("error-storage")).text_color(theme.danger);
                                        changed |= ui.button(t!("retry")).clicked();
                                    }
                                });
                            ui.column().w(1).h_fill().bg(theme.border).children(|_| {});
                            let visible = !confirming && !matches!(action, Some(Action::Unstar));
                            detail.readme.show(ui, api, &repo.full_name, visible, style);
                        });
                    });
            });

        close |= !confirming && (scrim.clicked() || ui.key_pressed(Key::Escape));
        if changed || (close && detail.unsaved) {
            match self
                .account_store
                .as_ref()
                .unwrap_or(&self.store)
                .save(repo)
            {
                Ok(()) => detail.unsaved = false,
                Err(error) => {
                    detail.unsaved = true;
                    report(ui, error);
                }
            }
        }
        if close && !detail.unsaved {
            self.detail = None;
            self.refresh();
            ui.clear_focus();
            ui.request_repaint();
        } else if let Some(action) = action {
            self.action(ui, index, action);
        }
    }
}

fn header(
    ui: &mut Ui<'_>,
    repo: &Repository,
    avatars: &mut Avatars,
    api: Option<&GitHub>,
    busy: bool,
) -> (Option<Action>, bool) {
    let mut action = None;
    let mut close = false;
    ui.row().w_fill().px(18).py(12).gap(12).children(|ui| {
        avatars.show(ui, api, repo, 36);
        ui.column().w_fill().gap(2).children(|ui| {
            ui.text(&repo.full_name)
                .text_size(17)
                .font_bold()
                .w_fill()
                .truncate()
                .selectable();
            ui.text(t!("readme")).muted().text_sm();
        });
        if ui
            .button(t!("open-github"))
            .icon(Icon::ExternalLink)
            .small()
            .clicked()
        {
            action = Some(Action::Open);
        }
        if ui.button(t!("copy")).icon(Icon::Copy).small().clicked() {
            action = Some(Action::Copy);
        }
        if ui
            .button(t!("unstar"))
            .icon(Icon::Star)
            .small()
            .disabled(busy)
            .clicked()
        {
            action = Some(Action::Unstar);
        }
        close = ui
            .button(t!("close"))
            .icon(Icon::Close)
            .ghost()
            .small()
            .icon_only()
            .tooltip(t!("close"))
            .clicked();
    });
    (action, close)
}

fn statistics(ui: &mut Ui<'_>, repo: &Repository) {
    ui.grid_cols(2).w_fill().gap(8).children(|ui| {
        for (label, value, icon) in [
            ("stars", format::count(repo.stars), Icon::Star),
            ("forks", format::count(repo.forks), Icon::GitBranch),
            ("lang", format::language(repo), Icon::Braces),
        ] {
            ui.row()
                .w_fill()
                .h(58)
                .px(10)
                .gap(8)
                .rounded(8)
                .bg_muted()
                .children(|ui| {
                    ui.icon(icon);
                    ui.column().w_fill().gap(2).children(|ui| {
                        ui.text(value)
                            .w_fill()
                            .truncate()
                            .tabular_nums(true)
                            .font_semibold();
                        ui.text(t!(label)).text_sm().muted();
                    });
                });
        }
    });
}

fn metadata(ui: &mut Ui<'_>, repo: &Repository) {
    ui.column().w_fill().gap(8).children(|ui| {
        ui.text(t!("details")).font_semibold();
        let mut field = |key: &str, value: String| {
            ui.row().w_fill().gap(12).children(|ui| {
                ui.text(t!(key)).muted().w(66);
                ui.text(value).w_fill().selectable();
            });
        };
        field("owner", repo.owner_login.clone());
        field("created", format::date(repo.created_at, false));
        field(
            "pushed",
            format::date(repo.pushed_at.unwrap_or(repo.updated_at), true),
        );
        if let Some(starred) = repo.starred_at {
            field("starred", format::date(starred, true));
        }
    });
}

fn editor(ui: &mut Ui<'_>, repo: &mut Repository, expanded: &mut bool) -> bool {
    let mut changed = false;
    ui.column().w_fill().gap(8).children(|ui| {
        ui.text(t!("manual-category")).font_semibold();
        let mut categories = vec![(None, t!("auto").to_string())];
        for &(id, _) in CATEGORIES {
            categories.push((Some(id.to_owned()), format::category_name(id)));
        }
        categories.push((
            Some(UNCATEGORIZED.into()),
            t!("force-uncategorized").to_string(),
        ));
        changed = ui
            .select(&mut repo.manual_category_id, &categories)
            .small()
            .w_fill()
            .changed();
    });
    ui.column().w_fill().gap(8).children(|ui| {
        ui.row().w_fill().children(|ui| {
            ui.text(t!("notes")).font_semibold();
            ui.spacer();
            let (key, icon) = if *expanded {
                ("collapse", Icon::ChevronUp)
            } else {
                ("expand", Icon::ChevronDown)
            };
            if ui.button(t!(key)).link().icon(icon).small().clicked() {
                *expanded = !*expanded;
            }
        });
        let height = 66. + 82. * ui.animate("expand-notes", if *expanded { 1. } else { 0. });
        ui.key(repo.id, |ui| {
            changed |= ui
                .textarea(&mut repo.notes)
                .w_fill()
                .h(height)
                .placeholder(t!("notes-placeholder"))
                .aria_label(t!("notes"))
                .changed();
        });
    });
    changed
}
