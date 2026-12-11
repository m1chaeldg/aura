use super::super::AuraWorkspaceView;
use crate::services::{UpdateCheckOutcome, UpdateService, CURRENT_VERSION, GITHUB_REPO};
use gpui::*;

impl AuraWorkspaceView {
    pub fn handle_palette_execution(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.state.execute_selected_palette_item() {
            if id.starts_with("cmd:") {
                self.execute_app_command(&id, cx);
            }
        }
    }

    pub fn execute_app_command(&mut self, cmd_id: &str, cx: &mut Context<Self>) {
        self.state.close_top_menu();
        match cmd_id {
            "cmd:new_request" => {
                self.spawn_create_new_request(cx);
            }
            "cmd:save_request" => {
                self.dispatch_save_active_tab(false, cx);
            }
            "cmd:close_tab" | "cmd:window_close" => {
                self.state.close_active_tab();
            }
            "cmd:window_close_other" => {
                if let Some(id) = self
                    .state
                    .tabs
                    .get(self.state.active_tab_index)
                    .map(|t| t.id.clone())
                {
                    self.execute_tab_menu_action(&id, crate::views::TabMenuAction::CloseOther, cx);
                }
            }
            "cmd:window_close_all" => {
                self.state.close_all_tabs();
            }
            "cmd:window_toggle_pin" => {
                if let Some(id) = self
                    .state
                    .tabs
                    .get(self.state.active_tab_index)
                    .map(|t| t.id.clone())
                {
                    self.execute_tab_menu_action(&id, crate::views::TabMenuAction::TogglePin, cx);
                }
            }
            "cmd:window_copy_path" => {
                if let Some(id) = self
                    .state
                    .tabs
                    .get(self.state.active_tab_index)
                    .map(|t| t.id.clone())
                {
                    self.execute_tab_menu_action(&id, crate::views::TabMenuAction::CopyPath, cx);
                }
            }
            "cmd:window_copy_relative_path" => {
                if let Some(id) = self
                    .state
                    .tabs
                    .get(self.state.active_tab_index)
                    .map(|t| t.id.clone())
                {
                    self.execute_tab_menu_action(
                        &id,
                        crate::views::TabMenuAction::CopyRelativePath,
                        cx,
                    );
                }
            }
            "cmd:window_reveal_in_explorer" => {
                if let Some(id) = self
                    .state
                    .tabs
                    .get(self.state.active_tab_index)
                    .map(|t| t.id.clone())
                {
                    self.execute_tab_menu_action(
                        &id,
                        crate::views::TabMenuAction::RevealInExplorer,
                        cx,
                    );
                }
            }
            "cmd:export_code" => {
                self.state.is_codegen_modal_open = true;
            }
            "cmd:new_workspace" => match self.state.create_managed_workspace("New Workspace") {
                Ok(p) => {
                    self.start_workspace_multi_watcher(cx);
                    self.save_preferences_sync();
                    self.state.status_message = Some(format!("Created workspace: {}", p.display()));
                }
                Err(e) => {
                    self.state.status_message = Some(format!("Failed to create workspace: {e}"));
                }
            },
            "cmd:open_workspace_file" => {
                Self::spawn_open_workspace_manifest_picker(cx);
            }
            "cmd:save_workspace_as" => {
                Self::spawn_save_workspace_as_picker(cx);
            }
            "cmd:open_workspace" => {
                Self::spawn_open_workspace_picker(cx);
            }
            "cmd:add_collection" => {
                Self::spawn_add_collection_picker(cx);
            }
            "cmd:create_collection" => {
                Self::spawn_create_collection_picker(cx);
            }
            "cmd:new_environment" => {
                self.state.open_new_environment_editor();
            }
            "cmd:import" => {
                self.state
                    .open_import_dialog(crate::app_state::ImportFormatTab::Auto);
            }
            "cmd:import_wsdl" => {
                self.state.open_wsdl_import_dialog();
            }
            "cmd:git_sync" => {
                self.state.git.is_open = true;
                self.spawn_git_refresh(cx);
            }
            "cmd:toggle_sidebar" => {
                self.state.toggle_sidebar();
            }
            "cmd:expand_all" => {
                self.state.expand_all_folders();
            }
            "cmd:collapse_all" => {
                self.state.collapse_all_folders();
            }
            "cmd:toggle_layout" => {
                self.state.toggle_orientation();
                self.save_preferences_sync();
            }
            "cmd:reset_divider" => {
                self.state.reset_divider();
                self.save_preferences_sync();
            }
            "cmd:toggle_logs" => {
                self.state.toggle_log_viewer();
            }
            "cmd:cookies" => {
                self.state.is_cookie_modal_open = true;
            }
            "cmd:proxy" => {
                self.state.settings_category = crate::app_state::SettingsCategory::Proxy;
                self.state.settings_search_query.clear();
                self.state.refresh_detected_system_proxy();
                self.state.is_settings_modal_open = true;
            }
            "cmd:capture_proxy" => {
                self.state.is_interceptor_modal_open = true;
            }
            "cmd:mock_server" => {
                self.state.open_mock_workspace();
            }
            "cmd:security_vault" => {
                self.state.settings_category = crate::app_state::SettingsCategory::Security;
                self.state.settings_search_query.clear();
                self.state.is_settings_modal_open = true;
            }
            "cmd:load_tester" => {
                self.open_load_tester_modal(cx);
            }
            "cmd:ai_toggle" => {
                self.state.toggle_ai_drawer();
            }
            "cmd:ai_discover" => {
                self.state.is_ai_drawer_open = true;
                self.spawn_ai_discovery(cx);
            }
            "cmd:ai_settings" => {
                self.state.settings_category = crate::app_state::SettingsCategory::Ai;
                self.state.settings_search_query.clear();
                self.state.is_settings_modal_open = true;
            }
            "cmd:settings" => {
                self.state.settings_category = crate::app_state::SettingsCategory::General;
                self.state.settings_search_query.clear();
                self.state.is_settings_modal_open = true;
            }
            "cmd:help" => {
                self.state.is_help_modal_open = true;
            }
            "cmd:open_docs" => {
                let docs_url = format!("https://github.com/{GITHUB_REPO}/tree/main/docs");
                let _ = UpdateService::open_url_in_browser(&docs_url);
            }
            "cmd:open_repo" => {
                let repo_url = format!("https://github.com/{GITHUB_REPO}");
                let _ = UpdateService::open_url_in_browser(&repo_url);
            }
            "cmd:about" => {
                self.state.is_about_modal_open = true;
            }
            "cmd:check_updates" => {
                self.spawn_check_for_updates(true, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    pub fn spawn_check_for_updates(&mut self, open_modal_if_current: bool, cx: &mut Context<Self>) {
        if self.state.update_checking {
            return;
        }
        self.state.update_checking = true;
        self.state.update_status_message =
            Some("Checking GitHub Releases for updates...".to_string());
        if open_modal_if_current {
            self.state.is_update_modal_open = true;
        }
        cx.notify();

        let include_prereleases = self.state.include_prereleases;
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = UpdateService::check_latest_release(include_prereleases).await;
                let now_epoch = chrono::Utc::now().timestamp();
                let _ = this.update(&mut cx, |this, cx| {
                    this.state.update_checking = false;
                    this.state.last_update_check_epoch = Some(now_epoch);
                    match res {
                        Ok(UpdateCheckOutcome::UpdateAvailable(info)) => {
                            this.state.update_status_message = Some(format!(
                                "New release {} available (current: v{CURRENT_VERSION}).",
                                info.tag_name
                            ));
                            this.state.update_available = Some(info);
                            this.state.is_update_modal_open = true;
                        }
                        Ok(UpdateCheckOutcome::UpToDate { current_version }) => {
                            this.state.update_available = None;
                            this.state.update_status_message =
                                Some(format!("Aura v{current_version} is up to date."));
                        }
                        Err(e) => {
                            this.state.update_status_message =
                                Some(format!("Update check failed: {e}"));
                        }
                    }
                    this.save_preferences_sync();
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn spawn_install_update(
        &mut self,
        download_url: String,
        asset_name: String,
        cx: &mut Context<Self>,
    ) {
        if self.state.update_installing {
            return;
        }
        self.state.update_installing = true;
        self.state.update_status_message = Some(format!("Downloading {asset_name}..."));
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = UpdateService::download_and_install_update(&download_url, &asset_name).await;
                let _ = this.update(&mut cx, |this, cx| {
                    this.state.update_installing = false;
                    match res {
                        Ok(msg) => {
                            this.state.update_status_message = Some(msg);
                        }
                        Err(e) => {
                            this.state.update_status_message =
                                Some(format!("Auto-install failed: {e}. Use 'Open Release Page' to update manually."));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
