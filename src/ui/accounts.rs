use super::{AccountAction, Avatars, Completion, Job, Session, StarMagpie, report};
use crate::github::User;
use crate::preferences::SyncMode;
use crate::store;
use cpui::{Ui, t};

impl StarMagpie {
    pub(super) fn active_name(&self) -> String {
        match self
            .accounts
            .iter()
            .find(|user| Some(user.id) == self.api.account_id)
        {
            Some(user) => format!("@{}", user.login),
            None => t!("local-library").to_string(),
        }
    }

    pub(super) fn can_change_account(&self) -> bool {
        self.session != Session::Starting
            && !self.busy()
            && !self.unsaved()
            && self.account_action.is_none()
    }

    fn clear_session(&mut self) {
        self.detail = None;
        self.avatars = Avatars::default();
        self.unstar_candidate = None;
        self.auth_error = None;
        self.token_input.clear();
        self.account_action = None;
        self.last_sync = None;
        self.api.account_id = None;
        self.account_store = None;
    }

    // Read the entire destination before publishing the new identity to either window.
    pub(super) fn select_library(
        &mut self,
        ui: &mut Ui<'_>,
        id: Option<u64>,
        startup: bool,
    ) -> Result<(), store::Error> {
        if let Some(id) = id
            && !self.signed_in.contains(&id)
        {
            return Err(store::Error::Storage);
        }
        let account = id
            .map(|id| self.store.open_account(id, false))
            .transpose()?;
        let target = account.as_ref().unwrap_or(&self.store);
        let prefs = target.preferences()?;
        let last_sync = target.read_json("last_sync")?;
        let repos = target.load()?;
        let first = id.is_some() && target.read_json::<bool>("initial_sync")?;
        self.store.write_json("last_library", &id)?;
        if first {
            target.write_json("initial_sync", &false)?;
        }
        self.clear_session();
        self.account_store = account;
        self.api.account_id = id;
        self.session = if id.is_some() {
            Session::Online
        } else {
            Session::Local
        };
        self.last_sync = last_sync;
        self.prefs = prefs;
        self.repos = repos;
        self.restore_filter();
        self.reindex();
        ui.clear_focus();
        ui.close_toast("status");
        ui.waker().wake();
        if first || (startup && prefs.sync == SyncMode::Startup) {
            self.sync(ui);
        }
        Ok(())
    }

    pub(super) fn switch_to(&mut self, ui: &mut Ui<'_>, id: Option<u64>) {
        if !self.can_change_account() {
            return;
        }
        if let Err(error) = self.select_library(ui, id, false) {
            report(ui, error);
        }
    }

    fn remember(&mut self, user: User) -> Result<(), store::Error> {
        if !self.signed_in.contains(&user.id) {
            self.signed_in.push(user.id);
        }
        let mut accounts = self.accounts.clone();
        if let Some(entry) = accounts.iter_mut().find(|a| a.id == user.id) {
            if *entry == user {
                return Ok(());
            }
            *entry = user;
        } else {
            // A migrated credential can be discovered while the offline library is selected.
            // Keep its first sync pending until that account is actually opened.
            self.store
                .open_account(user.id, true)?
                .write_json("initial_sync", &true)?;
            accounts.push(user);
        }
        self.store.write_json("accounts", &accounts)?;
        self.accounts = accounts;
        Ok(())
    }

    pub(super) fn restore(
        &mut self,
        ui: &mut Ui<'_>,
        users: Vec<User>,
    ) -> Result<(), store::Error> {
        let last = self.store.setting("last_library")?;
        let mut target = last
            .as_deref()
            .map(serde_json::from_str::<Option<u64>>)
            .transpose()
            .map_err(|_| store::Error::Storage)?
            .flatten();
        for user in users {
            if last.is_none() && target.is_none() {
                target = Some(user.id);
            }
            self.remember(user)?;
        }
        if self.global.start_local || (last.is_some() && target.is_none()) {
            return self.select_library(ui, None, true);
        }
        if let Some(id) = target
            && self.signed_in.contains(&id)
        {
            return self.select_library(ui, Some(id), true);
        }
        self.session = Session::Login;
        Ok(())
    }

    pub(super) fn connected(&mut self, ui: &mut Ui<'_>, user: User) -> Result<(), store::Error> {
        let id = user.id;
        self.remember(user)?;
        self.sync_retries.remove(&id);
        self.token_input.clear();
        self.auth_error = None;
        self.account_action = None;
        if self.api.account_id == Some(id) {
            ui.toast(t!("token-updated")).key("status").success();
            return Ok(());
        }
        self.select_library(ui, Some(id), false)
    }

    pub(super) fn disconnect(&mut self, ui: &Ui<'_>, id: u64, remove: bool) {
        let api = self.api.clone();
        self.pending = Some(Job::start(ui, move || {
            api.sign_out(id)?;
            Ok(Completion::SignedOut(id, remove))
        }));
    }

    pub(super) fn disconnected(&mut self, id: u64, remove: bool) -> Result<(), store::Error> {
        self.signed_in.retain(|saved| *saved != id);
        self.sync_retries.remove(&id);
        self.account_action = None;
        self.auth_error = None;
        if self.api.account_id == Some(id) {
            self.clear_session();
            self.repos.clear();
            self.restore_filter();
            self.reindex();
            self.session = Session::Login;
        }
        if remove {
            self.store.delete_account(id)?;
            if self.store.read_json::<Option<u64>>("last_library")? == Some(id) {
                self.store.write_json("last_library", &None::<u64>)?;
            }
            let mut accounts = self.accounts.clone();
            accounts.retain(|a| a.id != id);
            self.store.write_json("accounts", &accounts)?;
            self.accounts = accounts;
        }
        Ok(())
    }

    pub(super) fn account_menu(&mut self, ui: &mut Ui<'_>) {
        let button = ui
            .button(self.active_name())
            .icon(cpui::IconName::Users)
            .disabled(!self.can_change_account())
            .response();
        ui.dropdown_menu(&button).children(|ui| {
            let mut selected = None;
            for account in &self.accounts {
                if !self.signed_in.contains(&account.id) {
                    continue;
                }
                if ui
                    .menu_item(format!("@{}", account.login))
                    .disabled(self.api.account_id == Some(account.id))
                    .clicked()
                {
                    selected = Some(Some(account.id));
                }
            }
            if ui
                .menu_item(t!("local-library"))
                .disabled(self.session == Session::Local)
                .clicked()
            {
                selected = Some(None);
            }
            if let Some(id) = selected {
                self.switch_to(ui, id);
            }
            ui.menu_separator();
            if ui.menu_item(t!("manage-accounts")).clicked() {
                self.settings_page = super::settings::Page::Accounts;
                ui.open_window(
                    super::settings::window(),
                    self.window_options(super::settings::options()),
                );
            }
        });
    }

    pub(super) fn begin_account_action(&mut self, action: AccountAction) {
        self.token_input.clear();
        self.auth_error = None;
        self.account_action = Some(action);
    }
}
