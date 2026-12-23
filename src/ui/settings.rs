use super::{StarMagpie, report};
use cpui::{Appearance, Key, Options, Shortcut, Ui, Window, t};

pub(super) fn window() -> Window {
    Window::named("settings")
}

pub(super) fn options() -> Options {
    Options::new(t!("settings").to_string())
        .size(400, 204)
        .resizable(false)
        .centered()
}

impl StarMagpie {
    pub(super) fn settings(&mut self, ui: &mut Ui<'_>) {
        ui.column()
            .fill()
            .justify_center()
            .px(26)
            .gap(18)
            .children(|ui| {
                ui.row().w_fill().children(|ui| {
                    ui.text(t!("language")).font_medium();
                    ui.spacer();
                    self.language_picker(ui);
                });
                ui.row().w_fill().children(|ui| {
                    ui.text(t!("appearance")).font_medium();
                    ui.spacer();
                    self.appearance_picker(ui);
                });
            });
        ui.set_title(t!("settings"));
        if ui.key_pressed(Key::Escape) || ui.shortcut_pressed(Shortcut::command('w')) {
            ui.close_window();
        }
    }

    fn language_picker(&mut self, ui: &mut Ui<'_>) {
        let options = [
            ("", t!("system")),
            ("en-US", t!("english")),
            ("zh-CN", t!("chinese")),
        ];
        let mut selected = self.language;
        if ui
            .select(&mut selected, &options)
            .w(188)
            .aria_label(t!("language"))
            .changed()
        {
            if let Err(error) = self.store.set_setting("language", selected) {
                report(ui, error);
                return;
            }
            self.language = selected;
            ui.set_language(if selected.is_empty() {
                &self.system_language
            } else {
                selected
            });
            #[cfg(target_os = "macos")]
            if let Some(menu) = &self.settings_menu {
                menu.localize();
            }
        }
    }

    fn appearance_picker(&mut self, ui: &mut Ui<'_>) {
        let options = [
            (Appearance::System, t!("system")),
            (Appearance::Light, t!("light")),
            (Appearance::Dark, t!("dark")),
        ];
        let mut selected = self.appearance;
        if ui
            .select(&mut selected, &options)
            .w(188)
            .aria_label(t!("appearance"))
            .changed()
        {
            let value = match selected {
                Appearance::System => "system",
                Appearance::Light => "light",
                Appearance::Dark => "dark",
            };
            if let Err(error) = self.store.set_setting("appearance", value) {
                report(ui, error);
                return;
            }
            self.appearance = selected;
            ui.set_appearance(selected);
        }
    }
}
