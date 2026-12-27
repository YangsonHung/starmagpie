use super::{Job, Session, StarMagpie, format};
use crate::github::GitHub;
use crate::library::{CATEGORIES, Filter, Repository, Sort, UNCATEGORIZED};
use crate::preferences::{Global, Library};
use crate::readme;
use cpui::{
    Bitmap, Color, CursorIcon, FileDialog, Font, IconName as Icon, Motion, TableColumn, Ui, t,
};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Avatars {
    images: HashMap<String, Option<Bitmap>>,
    loading: Vec<(String, Job<Option<Bitmap>>)>,
}

impl Avatars {
    pub(super) fn poll(&mut self) {
        self.loading.retain(|(url, job)| {
            if let Some(result) = job.poll() {
                self.images.insert(url.clone(), result.ok().flatten());
                return false;
            }
            true
        });
    }

    // Only visible cards request images. A failed request keeps the package icon.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui<'_>,
        api: Option<&GitHub>,
        repo: &Repository,
        size: i32,
    ) {
        let url = &repo.owner_avatar_url;
        if let Some(api) = api
            && self.loading.len() < 4
            && !self.images.contains_key(url)
            && !self.loading.iter().any(|(key, _)| key == url)
        {
            let api = api.clone();
            let address = url.clone();
            let job = Job::start(ui, move || Ok(api.avatar(&address)));
            self.loading.push((url.clone(), job));
        }
        ui.column()
            .size(size, size)
            .rounded(8)
            .overflow_hidden()
            .bg_muted()
            .center()
            .children(|ui| {
                if let Some(Some(image)) = self.images.get(url) {
                    ui.image(image).size(size, size).alt(&repo.owner_login);
                } else {
                    let muted = ui.theme().muted_foreground;
                    ui.icon(Icon::Package).size(17).text_color(muted);
                }
            });
    }
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Details,
    Copy,
    Open,
    Unstar,
}

const TITLE_HEIGHT: f32 = 40.;
const TOGGLE_SIZE: f32 = 28.;
const SPLITTER_WIDTH: f32 = 5.;

fn toggle_left(ui: &Ui<'_>) -> f32 {
    // Leave 16 points from the last native control to the visible 16-point icon.
    #[cfg(target_os = "macos")]
    if let Some(end) = super::macos::align_window_buttons(ui, TITLE_HEIGHT) {
        return if end > 0. {
            end + 16. - (TOGGLE_SIZE - 16.) / 2.
        } else {
            8.
        };
    }
    ui.title_bar_insets().left + 8.
}

impl StarMagpie {
    pub(super) fn browser(&mut self, ui: &mut Ui<'_>) {
        let theme = ui.theme();
        let sidebar_color = if theme.is_dark() {
            Color::hex(0x1c2024)
        } else {
            Color::hex(0xedeef1)
        };
        let left = toggle_left(ui);
        let target = if self.prefs.sidebar_visible { 1. } else { 0. };
        let motion = Motion::new(0.2).cubic_bezier(0.25, 0.1, 0.25, 1.);
        let progress = ui.animate_with("sidebar", target, motion);
        let full = self.prefs.sidebar_width + SPLITTER_WIDTH;
        let visible = (full * progress).round();
        let controls_end = left + TOGGLE_SIZE;
        let mut button = theme;
        button.foreground = theme.muted_foreground;
        button.control_height = TOGGLE_SIZE;
        button.font_size = 16.;
        let toggle = ui
            .row()
            .w_fill()
            .h(TITLE_HEIGHT)
            .drag_window()
            .children(|ui| {
                ui.column()
                    .absolute()
                    .left(visible - full)
                    .inset_y(0)
                    .w(self.prefs.sidebar_width)
                    .bg(sidebar_color)
                    .children(|_| {});
                // Keep the divider clear of the stationary button as it slides past.
                ui.column()
                    .absolute()
                    .left(visible - (SPLITTER_WIDTH + 1.) / 2.)
                    .inset_y(0)
                    .w(1)
                    .bg(theme.border)
                    .opacity(((visible - controls_end) / 16.).clamp(0., 1.))
                    .children(|_| {});
                let clicked = ui
                    .row()
                    .h_fill()
                    .w(visible.max(controls_end))
                    .pl(left)
                    .children(|ui| {
                        ui.with_theme(button, |ui| {
                            icon_button(ui, "sidebar", Icon::Sidebar, false)
                        })
                    });
                self.toolbar(ui);
                clicked
            });

        // Slide the split as a unit. Its left pane keeps the user's width,
        // and the library keeps its widget IDs and scroll position throughout.
        let hidden = full - visible;
        let mut width = self.prefs.sidebar_width;
        ui.column().fill().ml(-hidden).children(|ui| {
            ui.resizable(&mut width)
                .min(220)
                .max(280)
                .min_rest(720)
                .first(|ui| {
                    if visible > 0. {
                        self.sidebar(ui, sidebar_color);
                    }
                })
                .second(|ui| self.library(ui, visible));
        });
        if progress == 1. && self.prefs.sidebar_width != width {
            self.prefs.sidebar_width = width;
            ui.request_repaint();
        }
        if toggle {
            self.prefs.sidebar_visible = !self.prefs.sidebar_visible;
            #[cfg(target_os = "macos")]
            if objc2_app_kit::NSWorkspace::sharedWorkspace()
                .accessibilityDisplayShouldReduceMotion()
            {
                ui.animate_with(
                    "sidebar",
                    if self.prefs.sidebar_visible { 1. } else { 0. },
                    Motion::new(0.),
                );
            }
            ui.request_repaint();
        }
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>, background: Color) {
        let previous = self.filter.category;
        ui.scroll()
            .fill()
            .px(9)
            .pb(12)
            .gap(2)
            .bg(background)
            .children(|ui| {
                self.category(ui, None, Icon::Inbox);
                ui.sidebar_label(t!("categories"));
                for &(id, _) in CATEGORIES {
                    let icon = match id {
                        "web" => Icon::Globe,
                        "mobile" => Icon::Smartphone,
                        "desktop" => Icon::Monitor,
                        "database" => Icon::Database,
                        "ai" => Icon::Cpu,
                        "devtools" => Icon::Wrench,
                        "security" => Icon::Shield,
                        "game" => Icon::PlaySquare,
                        "design" => Icon::Palette,
                        "productivity" => Icon::Zap,
                        "education" => Icon::FileText,
                        "social" => Icon::Users,
                        "analytics" => Icon::Diagram,
                        _ => Icon::Folder,
                    };
                    self.category(ui, Some(id), icon);
                }
                ui.column().h(8).children(|_| {});
                self.category(ui, Some(UNCATEGORIZED), Icon::Folder);
            });
        if previous != self.filter.category {
            self.rows = self.filter.results(&self.repos);
        }
    }

    fn category(&mut self, ui: &mut Ui<'_>, id: Option<&'static str>, icon: Icon) {
        let (label, count) = match id {
            Some(key) => (
                format::category_name(key),
                self.counts.get(key).copied().unwrap_or(0),
            ),
            None => (t!("all").to_string(), self.repos.len()),
        };
        let mut style = ui.theme();
        style.radius_sm = 9.;
        if self.filter.category == id {
            style.muted = style.accent;
            style.foreground = style.accent_foreground;
            style.muted_foreground = style.accent_foreground;
        }
        ui.with_theme(style, |ui| {
            ui.sidebar_item(&mut self.filter.category, id, label)
                .icon(icon)
                .when(count > 0, |item| item.badge(count));
        });
    }

    fn library(&mut self, ui: &mut Ui<'_>, sidebar: f32) {
        ui.column().fill().children(|ui| {
            ui.separator();
            self.filters(ui);
            ui.separator();
            if self.rows.is_empty() {
                let (title, hint) = if self.repos.is_empty() {
                    ("empty", "empty-hint")
                } else {
                    ("no-results", "filter-hint")
                };
                ui.column().fill().center().gap(10).children(|ui| {
                    let muted = ui.theme().muted_foreground;
                    ui.icon(Icon::Star).size(44).text_color(muted);
                    ui.title(t!(title));
                    let offline = self.repos.is_empty() && self.session == Session::Local;
                    if offline {
                        if ui.button(t!("import")).clicked() {
                            self.choose_archive(ui, true);
                        }
                    } else {
                        ui.text(t!(hint)).muted();
                    }
                });
            } else if self.prefs.cards {
                self.grid(ui, sidebar);
            } else {
                self.table(ui);
            }
        });
    }

    fn toolbar(&mut self, ui: &mut Ui<'_>) {
        let busy = self.busy() || self.account_action.is_some();
        let right = ui.title_bar_insets().right + 10.;
        ui.row().fill().pl(14).pr(right).gap(8).children(|ui| {
            ui.heading(t!("stars")).text_size(15).font_semibold();
            ui.spacer();
            let data = ui
                .button(t!("data"))
                .icon(Icon::HardDrive)
                .icon_only()
                .tooltip(t!("data"))
                .disabled(busy)
                .response();
            ui.dropdown_menu(&data).children(|ui| {
                if ui
                    .menu_item(t!("export"))
                    .icon(Icon::Upload)
                    .disabled(self.repos.is_empty())
                    .clicked()
                {
                    self.choose_archive(ui, false);
                }
                if ui.menu_item(t!("import")).icon(Icon::Download).clicked() {
                    self.choose_archive(ui, true);
                }
            });
            if self.session == Session::Online {
                let label = if self.syncing { "syncing" } else { "sync" };
                if icon_button(ui, label, Icon::Refresh, busy) {
                    self.sync(ui);
                }
                if self.syncing {
                    ui.spinner().size(14);
                }
            }
            self.account_menu(ui);
        });
    }

    pub(super) fn choose_archive(&mut self, ui: &mut Ui<'_>, import: bool) {
        if self.busy() || self.detail.is_some() {
            return;
        }
        self.file_dialog = Some((ui.window(), self.api.account_id));
        if import {
            ui.show_file_dialog("import", FileDialog::open_file().filter("JSON", &["json"]));
        } else {
            ui.show_file_dialog(
                "export",
                FileDialog::save_file()
                    .file_name("StarMagpie-Repositories.json")
                    .filter("JSON", &["json"]),
            );
        }
    }

    fn filters(&mut self, ui: &mut Ui<'_>) {
        ui.row().w_fill().p(8).gap(8).children(|ui| {
            let filter = &mut self.filter;
            let search = ui
                .text_input(&mut filter.query)
                .icon(Icon::Search)
                .placeholder(t!("search"))
                .clearable()
                .w_fill()
                .small()
                .response();
            if self.detail.is_none() && ui.shortcut_pressed(cpui::Shortcut::command('f')) {
                ui.focus(&search);
            }
            let mut changed = search.changed();
            ui.text(t!("lang")).font_medium();
            let mut languages = vec![(None, t!("languages").to_string())];
            languages.extend(
                self.languages
                    .iter()
                    .map(|name| (Some(name.clone()), name.clone())),
            );
            changed |= ui
                .select(&mut filter.language, &languages)
                .small()
                .w(124)
                .changed();
            changed |= sort_menu(ui, filter);
            if changed {
                self.rows = filter.results(&self.repos);
            }
            ui.text(format_args!("{} / {}", self.rows.len(), self.repos.len()))
                .muted()
                .tabular_nums(true)
                .text_sm();
            ui.text(t!("view")).font_medium();
            let mut segments = ui.theme();
            segments.surface = segments.accent;
            segments.foreground = segments.accent_foreground;
            ui.with_theme(segments, |ui| {
                ui.segmented(&mut self.prefs.cards)
                    .small()
                    .aria_label(t!("view"))
                    .children(|g| {
                        g.item(false, t!("list"));
                        g.item(true, t!("cards"));
                    });
            });
        });
    }

    fn table(&mut self, ui: &mut Ui<'_>) {
        let labels = [
            "repository",
            "lang",
            "stars",
            "forks",
            "category",
            "updated",
        ]
        .map(|key| t!(key).to_string());
        let columns = [
            TableColumn::new(&labels[0]).w_fill(),
            TableColumn::new(&labels[1]).w(96),
            TableColumn::new(&labels[2]).w(78),
            TableColumn::new(&labels[3]).w(78),
            TableColumn::new(&labels[4]).w(112),
            TableColumn::new(&labels[5]).w(104),
        ];
        let mut selected = None;
        let table = ui
            .table(&columns, self.rows.len())
            .selected(&mut selected)
            .row_height(if self.global.compact { 39. } else { 44. } * self.global.size.scale())
            .h_fill()
            .show(|row, i| {
                let repo = &self.repos[self.rows[i]];
                row.cell(|ui| {
                    ui.column().w_fill().gap(1).children(|ui| {
                        ui.text(&repo.full_name).w_fill().font_semibold().truncate();
                        ui.text(format::description(repo))
                            .w_fill()
                            .text_sm()
                            .muted()
                            .truncate();
                    });
                });
                row.text(format::language(repo)).truncate();
                row.text(format::count(repo.stars)).tabular_nums(true);
                row.text(format::count(repo.forks)).tabular_nums(true);
                row.text(format::category_name(repo.category())).truncate();
                row.text(format::date(
                    repo.pushed_at.unwrap_or(repo.updated_at),
                    false,
                ));
            });
        if let Some(row) = selected.or(table.activated()) {
            self.action(ui, self.rows[row], Action::Details);
        }
    }

    fn grid(&mut self, ui: &mut Ui<'_>, sidebar: f32) {
        let width = ui.window_size().0 - sidebar - 2. * 18. - 16.;
        let columns = (((width + 16.) / 296.).floor() as usize).max(1);
        let card_width = ((width + 16.) / columns as f32 - 16.).min(360.);
        let online = self.session == Session::Online;
        let prefs = self.prefs;
        let gap = card_gap(self.global);
        let scale = self.global.size.scale();
        let mut height = 16. + 2. * (gap + 2.) + (36. + gap + 28.) * scale;
        if prefs.description {
            height += 52. * scale + gap;
        }
        if prefs.topics {
            height += 23. * scale + gap;
        }
        if prefs.stars || prefs.updated {
            height += 19. * scale + 2. * gap;
        }
        let busy = self.busy() || self.account_action.is_some();
        let mut clicked = None;
        ui.column().fill().py(10).children(|ui| {
            let list = ui
                .list(self.rows.len().div_ceil(columns))
                .row_height(height.ceil())
                .fill()
                .show(|ui, row| {
                    ui.row().fill().px(18).py(8).gap(16).children(|ui| {
                        for &index in self.rows.iter().skip(row * columns).take(columns) {
                            let repo = &self.repos[index];
                            let action = ui.key(repo.id, |ui| {
                                let api = online.then_some(&self.api);
                                card(
                                    ui,
                                    repo,
                                    &mut self.avatars,
                                    api,
                                    CardStyle {
                                        width: card_width,
                                        prefs,
                                        global: self.global,
                                    },
                                    busy,
                                )
                            });
                            if let Some(action) = action {
                                clicked = Some((index, action));
                            }
                        }
                    });
                });

            // Keep the same repository in the top row when the grid gains or
            // loses a column. Retain the anchor on reversal until the user scrolls.
            let (row, offset) = ui.top_row(&list);
            let new_row = ui.local_mut(
                "grid-anchor",
                || (columns, 0),
                |(previous, anchor)| {
                    if *anchor / *previous != row {
                        *anchor = row * *previous;
                    }
                    let changed = *previous != columns;
                    *previous = columns;
                    changed.then_some(*anchor / columns)
                },
            );
            if let Some(top) = new_row {
                ui.set_top_row(&list, top, offset);
            }
        });
        if let Some((index, action)) = clicked {
            self.action(ui, index, action);
        }
    }

    pub(super) fn action(&mut self, ui: &mut Ui<'_>, index: usize, action: Action) {
        if matches!(action, Action::Unstar)
            && (self.busy() || self.unsaved() || self.account_action.is_some())
        {
            return;
        }
        let repo = &self.repos[index];
        match action {
            Action::Details => self.open_detail(ui, index),
            Action::Copy => {
                ui.copy_text(&repo.html_url);
                ui.toast(t!("copied")).key("status").success();
            }
            Action::Open => {
                if !readme::open_link(&repo.html_url) {
                    ui.toast(t!("error-link")).key("status").danger();
                }
            }
            Action::Unstar => {
                self.unstar_candidate = Some((repo.id, repo.full_name.clone()));
                ui.open_dialog("unstar");
            }
        }
    }
}

fn icon_button(ui: &mut Ui<'_>, label: &str, icon: Icon, disabled: bool) -> bool {
    ui.button(t!(label))
        .icon(icon)
        .icon_only()
        .ghost()
        .tooltip(t!(label))
        .disabled(disabled)
        .clicked()
}

fn direction_key(sort: Sort, ascending: bool) -> &'static str {
    match (sort, ascending) {
        (Sort::Stars, true) => "low-high",
        (Sort::Stars, false) => "high-low",
        (Sort::Name, true) => "a-z",
        (Sort::Name, false) => "z-a",
        (_, true) => "oldest",
        (_, false) => "newest",
    }
}

fn sort_menu(ui: &mut Ui<'_>, filter: &mut Filter) -> bool {
    let field = match filter.sort {
        Sort::Stars => "stars",
        Sort::Name => "name",
        Sort::Starred => "starred",
        Sort::Updated => "updated",
    };
    let order = direction_key(filter.sort, filter.ascending);
    let summary = t!(
        "sort-summary",
        field = &t!(field).to_string(),
        direction = &t!(order).to_string()
    )
    .to_string();
    let button = ui
        .button(&summary)
        .icon(Icon::Sort)
        .icon_end(Icon::ChevronDown)
        .small()
        .aria_label(t!("sort"))
        .aria_value(&summary)
        .tooltip(&summary)
        .response();
    let mut changed = false;
    ui.dropdown_menu(&button).children(|ui| {
        ui.menu_label(t!("sort-by"));
        for (value, key, icon) in [
            (Sort::Stars, "stars", Icon::Star),
            (Sort::Starred, "starred-date", Icon::Calendar),
            (Sort::Updated, "updated-date", Icon::Clock),
            (Sort::Name, "name", Icon::Type),
        ] {
            if ui
                .menu_item(t!(key))
                .icon(if filter.sort == value {
                    Icon::Check
                } else {
                    icon
                })
                .clicked()
            {
                filter.sort = value;
                changed = true;
            }
        }
        ui.menu_separator();
        ui.menu_label(t!("sort-order"));
        for (ascending, icon) in [(true, Icon::ArrowUp), (false, Icon::ArrowDown)] {
            if ui
                .menu_item(t!(direction_key(filter.sort, ascending)))
                .icon(if filter.ascending == ascending {
                    Icon::Check
                } else {
                    icon
                })
                .clicked()
            {
                filter.ascending = ascending;
                changed = true;
            }
        }
    });
    changed
}

fn card_gap(global: Global) -> f32 {
    if global.compact { 8. } else { 14. }
}

struct CardStyle {
    width: f32,
    prefs: Library,
    global: Global,
}

fn card(
    ui: &mut Ui<'_>,
    repo: &Repository,
    avatars: &mut Avatars,
    api: Option<&GitHub>,
    style: CardStyle,
    busy: bool,
) -> Option<Action> {
    let CardStyle {
        width,
        prefs,
        global,
    } = style;
    let gap = card_gap(global);
    let scale = global.size.scale();
    let theme = ui.theme();
    let (action, response) = ui
        .column()
        .w(width)
        .h_fill()
        .p(gap + 2.)
        .gap(gap)
        .rounded(8)
        .bg_surface()
        .border(1, theme.border)
        .overflow_hidden()
        .hover(|s| {
            s.bg(theme.surface.mix(theme.accent, 0.08))
                .border(1, theme.border_strong)
        })
        .children_with_response(|ui| {
            ui.row().w_fill().gap(10).children(|ui| {
                if prefs.avatar {
                    avatars.show(ui, api, repo, 34);
                }
                ui.column().w_fill().gap(2).children(|ui| {
                    ui.text(&repo.name).w_fill().truncate().font_bold();
                    ui.text(&repo.owner_login)
                        .w_fill()
                        .truncate()
                        .muted()
                        .text_sm();
                });
            });
            let action = quick_actions(ui, busy || api.is_none());
            if prefs.description {
                ui.column().w_fill().h(52. * scale).children(|ui| {
                    ui.text(format::description(repo))
                        .w_fill()
                        .text_size(12)
                        .line_height(16)
                        .line_clamp(3);
                });
            }
            if prefs.topics {
                ui.row().w_fill().gap(6).children(|ui| {
                    if repo.topics.is_empty() {
                        chip(ui, &format::category_name(repo.category()), width - 34.);
                    } else {
                        let topics = &repo.topics[..repo.topics.len().min(3)];
                        let mut remaining = width - 34.;
                        for (i, topic) in topics.iter().enumerate() {
                            let max_width = remaining - 48. * (topics.len() - i - 1) as f32;
                            remaining -= chip(ui, topic, max_width) + 6.;
                        }
                    }
                });
            }
            if prefs.stars || prefs.updated {
                ui.spacer();
                ui.separator();
                ui.row().gap(14).muted().text_size(12).children(|ui| {
                    if prefs.stars {
                        ui.row().gap(6).children(|ui| {
                            ui.icon(Icon::Star).size(13);
                            ui.text(format::count(repo.stars)).tabular_nums(true);
                        });
                    }
                    if prefs.updated {
                        ui.row().gap(6).children(|ui| {
                            ui.icon(Icon::Calendar).size(13);
                            ui.text(format::date(
                                repo.pushed_at.unwrap_or(repo.updated_at),
                                false,
                            ));
                        });
                    }
                });
            }
            action
        });
    if response.hovered() {
        ui.set_cursor(CursorIcon::Pointer);
        ui.tooltip(&response, t!("open-details"));
    }
    action.or_else(|| response.clicked().then_some(Action::Details))
}

fn quick_actions(ui: &mut Ui<'_>, disabled: bool) -> Option<Action> {
    let mut controls = ui.theme();
    controls.foreground = controls.muted_foreground;
    ui.with_theme(controls, |ui| {
        ui.row().gap(8).children(|ui| {
            let mut clicked = None;
            for (action, key, icon) in [
                (Action::Details, "open-details", Icon::FileMarkdown),
                (Action::Copy, "copy", Icon::Copy),
                (Action::Open, "open-github", Icon::ExternalLink),
            ] {
                if ui
                    .button(t!(key))
                    .icon(icon)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip(t!(key))
                    .clicked()
                {
                    clicked = Some(action);
                }
            }
            let unstar = ui.stack().size(24, 24).center().children(|ui| {
                let clicked = ui
                    .button(t!("unstar"))
                    .icon(Icon::Star)
                    .icon_only()
                    .small()
                    .ghost()
                    .tooltip(t!("unstar"))
                    .disabled(disabled)
                    .clicked();
                ui.canvas(24, 24).pointer_events_none().paint(|p| {
                    let color = if disabled {
                        controls.foreground.alpha(controls.disabled_opacity)
                    } else {
                        controls.foreground
                    };
                    p.line((6., 6.), (18., 18.), 1.2, color);
                });
                clicked
            });
            if unstar {
                Some(Action::Unstar)
            } else {
                clicked
            }
        })
    })
}

pub(super) fn chip(ui: &mut Ui<'_>, text: &str, max_width: f32) -> f32 {
    let font = Font::ui(11. * ui.theme().text_scale);
    let width = (ui.font_system().measure(font, text).ceil() + 18.).min(max_width);
    ui.row()
        .w(width)
        .px(8)
        .py(4)
        .rounded(6)
        .bg_muted()
        .children(|ui| {
            ui.text(text).text_size(11).truncate().w_fill();
        });
    width
}
