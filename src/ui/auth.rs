use super::{Completion, Job, Session, StarMagpie, format};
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
                ui.column().w_fill().gap(12).children(|ui| {
                    let submitted = self.token_field(ui);
                    self.token_error(ui);
                    self.submit_button(ui, submitted, false);
                });
                permissions(ui);
                if ui
                    .button(t!("continue-local"))
                    .ghost()
                    .w_fill()
                    .disabled(self.pending.is_some())
                    .clicked()
                {
                    self.token_input.clear();
                    self.auth_error = None;
                    self.session = Session::Local;
                    ui.request_repaint();
                }
            });
            ui.spacer();
            ui.column().h(60).children(|_| {});
        });
    }

    pub(super) fn update_token(&mut self, ui: &mut Ui<'_>) {
        let busy = self.pending.is_some();
        ui.dialog("token").children(|ui| {
            ui.row().w_fill().gap(8).children(|ui| {
                ui.icon(Icon::Key);
                ui.heading(t!("update-token"));
                ui.spacer();
                if ui
                    .button(t!("close"))
                    .icon(Icon::Close)
                    .icon_only()
                    .ghost()
                    .tooltip(t!("close"))
                    .disabled(busy)
                    .clicked()
                {
                    ui.close_dialog("token");
                }
            });
            ui.text(t!("update-help")).w_fill().muted();
            let submitted = self.token_field(ui);
            permissions(ui);
            self.token_error(ui);
            ui.row().w_fill().children(|ui| {
                if ui.button(t!("cancel")).disabled(busy).clicked() {
                    ui.close_dialog("token");
                }
                ui.spacer();
                self.submit_button(ui, submitted, true);
            });
        });
        if ui.dialog_dismissed("token") && busy {
            // Once submitted, the Keychain write may already be in progress.
            ui.open_dialog("token");
        }
        if !ui.is_dialog_open("token") {
            self.token_input.clear();
            self.auth_error = None;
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

    fn submit_button(&mut self, ui: &mut Ui<'_>, submitted: bool, replacing: bool) {
        let busy = self.pending.is_some();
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
                api.connect(&token)?;
                Ok(Completion::Connected)
            }));
        }
    }

    pub(super) fn sign_out_dialog(&mut self, ui: &mut Ui<'_>) {
        if ui
            .alert_dialog("sign-out", t!("sign-out"))
            .description(t!("confirm-sign-out"))
            .danger()
            .cancel(t!("cancel"))
            .confirm(t!("sign-out"))
            .confirmed()
        {
            let api = self.api.clone();
            self.pending = Some(Job::start(ui, move || {
                api.sign_out()?;
                Ok(Completion::SignedOut)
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
