use super::{AccountAction, Completion, Job, StarMagpie, format};
use crate::readme;
use cpui::{Bitmap, IconName as Icon, Ui, t};
use std::sync::LazyLock;

static APP_ICON: LazyLock<Bitmap> = LazyLock::new(|| {
    Bitmap::from_png(include_bytes!(
        "../../macos/AppIcon.iconset/icon_256x256.png"
    ))
    .expect("invalid embedded StarMagpie icon")
});

impl StarMagpie {
    pub(super) fn login(&mut self, ui: &mut Ui<'_>) {
        let insets = ui.title_bar_insets();
        ui.column().fill().items_center().children(|ui| {
            ui.row()
                .w_fill()
                .h(insets.height.max(60.))
                .drag_window()
                .children(|_| {});
            ui.spacer();
            ui.column().w(420).gap(24).children(|ui| {
                ui.column().w_fill().items_center().gap(12).children(|ui| {
                    ui.image(&APP_ICON).size(80, 80).alt("StarMagpie");
                    ui.title("StarMagpie").font_bold().text_size(27);
                    ui.text(t!("login-title")).muted();
                });
                let busy = self.busy() || self.account_action.is_some();
                ui.column().w_fill().gap(12).disabled(busy).children(|ui| {
                    let submitted = self.token_field(ui);
                    self.token_error(ui);
                    self.submit_button(ui, submitted, None, false);
                });
                permissions(ui);
                if !self.accounts.is_empty()
                    && ui
                        .button(t!("manage-accounts"))
                        .w_fill()
                        .disabled(busy)
                        .clicked()
                {
                    self.settings_page = super::settings::Page::Accounts;
                    ui.open_window(
                        super::settings::window(),
                        self.window_options(super::settings::options()),
                    );
                }
                if ui
                    .button(t!("continue-local"))
                    .ghost()
                    .w_fill()
                    .disabled(busy)
                    .clicked()
                {
                    self.switch_to(ui, None);
                }
            });
            ui.spacer();
            ui.column().h(60).children(|_| {});
        });
    }

    pub(super) fn account_form(&mut self, ui: &mut Ui<'_>, action: AccountAction) {
        let (heading, id) = match action {
            AccountAction::Add => ("add-account", None),
            AccountAction::Login(id) => ("sign-in", Some(id)),
            AccountAction::Update(id) => ("update-token", Some(id)),
            AccountAction::SignOut(id) => ("sign-out", Some(id)),
            AccountAction::Remove(id) => ("remove-account", Some(id)),
        };
        let busy = self.busy() || self.unsaved();
        ui.row().w_fill().children(|ui| {
            ui.heading(t!(heading));
            ui.spacer();
            if ui.button(t!("cancel")).disabled(busy).clicked() {
                self.account_action = None;
                self.auth_error = None;
                self.token_input.clear();
            }
        });
        if let Some(user) = self.accounts.iter().find(|u| Some(u.id) == id) {
            ui.text(format!("@{}", user.login)).font_medium();
        }
        if let AccountAction::Remove(id) | AccountAction::SignOut(id) = action {
            let remove = matches!(action, AccountAction::Remove(_));
            let message = if remove {
                "confirm-remove"
            } else {
                "confirm-sign-out"
            };
            ui.text(t!(message)).w_fill();
            self.token_error(ui);
            if ui.button(t!(heading)).danger().disabled(busy).clicked() {
                self.disconnect(ui, id, remove);
            }
        } else {
            if id.is_some() {
                ui.text(t!("update-help")).muted().w_fill();
            }
            let submitted = self.token_field(ui);
            permissions(ui);
            self.token_error(ui);
            self.submit_button(
                ui,
                submitted,
                id,
                matches!(action, AccountAction::Update(_)),
            );
        }
    }

    fn token_field(&mut self, ui: &mut Ui<'_>) -> bool {
        ui.text(t!("token")).font_semibold();
        ui.text_input(&mut self.token_input)
            .password()
            .placeholder("ghp_…")
            .aria_label(t!("token"))
            .w_fill()
            .disabled(self.pending.is_some())
            .submitted()
    }

    fn token_error(&self, ui: &mut Ui<'_>) {
        if let Some(error) = &self.auth_error {
            let color = ui.theme().danger;
            ui.row().w_fill().gap(6).children(|ui| {
                ui.icon(Icon::Warning).text_color(color);
                ui.text(format::message(error)).w_fill().text_color(color);
            });
        }
    }

    fn submit_button(
        &mut self,
        ui: &mut Ui<'_>,
        submitted: bool,
        expected: Option<u64>,
        replacing: bool,
    ) {
        let busy = self.busy() || self.unsaved();
        let label = match (busy, replacing) {
            (true, _) => "connecting",
            (false, true) => "save-token",
            (false, false) => "connect",
        };
        let disabled = self.token_input.trim().is_empty() || busy;
        let clicked = ui
            .button(t!(label))
            .primary()
            .loading(busy)
            .when(!replacing, |b| b.w_fill().large())
            .disabled(disabled)
            .clicked();
        if (clicked || submitted) && !disabled {
            self.auth_error = None;
            let token = self.token_input.clone();
            let api = self.api.clone();
            self.pending = Some(Job::start(ui, move || {
                api.connect(&token, expected).map(Completion::Connected)
            }));
        }
    }
}

fn permissions(ui: &mut Ui<'_>) {
    ui.column().w_fill().gap(6).children(|ui| {
        ui.text(t!("token-permissions")).font_semibold();
        ui.text(t!("permissions-help")).text_sm().muted().w_fill();
        if ui.button(t!("token-settings")).link().clicked()
            && !readme::open_link("https://github.com/settings/tokens/new")
        {
            ui.toast(t!("error-link")).key("status").danger();
        }
    });
}
