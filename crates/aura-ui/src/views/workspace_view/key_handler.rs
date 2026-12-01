use super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::keybindings::{Action, KeybindingPreset};
use gpui::*;
use std::time::{Duration, Instant};

const DOUBLE_SHIFT_WINDOW: Duration = Duration::from_millis(400);

impl AuraWorkspaceView {
    /// Intercepts application-level keystrokes before GPUI action bindings/input handlers
    /// so global shortcuts work reliably regardless of focus and without hijacking text editing.
    pub(super) fn handle_intercepted_keystroke(
        &mut self,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let mods = keystroke.modifiers;
        let ctrl_or_cmd = if cfg!(target_os = "macos") {
            mods.platform || mods.control
        } else {
            mods.control
        };

        // Normalize platform key variations (e.g. Shift+Tab reported as "backtab").
        let (raw_key, shift) = if keystroke.key.eq_ignore_ascii_case("backtab") {
            ("tab".to_string(), true)
        } else if keystroke.key.eq_ignore_ascii_case("return") {
            ("enter".to_string(), mods.shift)
        } else {
            (keystroke.key.to_lowercase(), mods.shift)
        };
        let key = raw_key.as_str();

        // Save shortcut inside Environment Editor modal.
        if self.state.environment_editor.is_some()
            && ctrl_or_cmd
            && !shift
            && !mods.alt
            && key == "s"
        {
            self.last_shift_tap_at = None;
            if let Err(e) = self.state.save_environment_editor() {
                self.state.status_message = Some(format!("Failed to save environment: {e}"));
            }
            cx.notify();
            return true;
        }

        // Escape dismisses menus/dropdowns/inline-rename/modals cleanly.
        if key == "escape" && !ctrl_or_cmd && !shift && !mods.alt {
            self.last_shift_tap_at = None;
            if self.dismiss_topmost_overlay(window, cx) {
                cx.notify();
                return true;
            }
            return false;
        }

        // Modal-specific keyboard navigation & palette toggle.
        if self.state.move_to_dialog.is_some() {
            self.last_shift_tap_at = None;
            match key {
                "up" if !ctrl_or_cmd && !shift && !mods.alt => {
                    self.state.move_to_select_prev();
                    cx.notify();
                    return true;
                }
                "down" if !ctrl_or_cmd && !shift && !mods.alt => {
                    self.state.move_to_select_next();
                    cx.notify();
                    return true;
                }
                _ => return false,
            }
        }

        if self.state.is_command_palette_open {
            self.last_shift_tap_at = None;
            if self.state.keybinding_preset.resolve(key, ctrl_or_cmd, shift, mods.alt)
                == Some(Action::OpenCommandPalette)
            {
                self.state.close_command_palette();
                self.restore_workspace_focus(window, cx);
                cx.notify();
                return true;
            }
            match key {
                "up" if !ctrl_or_cmd && !shift && !mods.alt => {
                    self.state.palette_select_prev();
                    cx.notify();
                    return true;
                }
                "down" if !ctrl_or_cmd && !shift && !mods.alt => {
                    self.state.palette_select_next();
                    cx.notify();
                    return true;
                }
                _ => return false,
            }
        }

        // Allow ToggleLogViewer shortcut to close the log viewer when no other modal sits above it.
        if self.state.is_log_viewer_open
            && !self.has_modal_above_log_viewer()
            && self
                .state
                .keybinding_preset
                .resolve(key, ctrl_or_cmd, shift, mods.alt)
                == Some(Action::ToggleLogViewer)
        {
            self.last_shift_tap_at = None;
            self.state.toggle_log_viewer();
            self.restore_workspace_focus(window, cx);
            cx.notify();
            return true;
        }

        // Block all workspace/tab/sidebar shortcuts while any modal dialog is open.
        if self.has_blocking_modal() {
            self.last_shift_tap_at = None;
            return false;
        }

        // IntelliJ preset: Shift+Shift double-tap opens Command Palette when not typing.
        if key == "shift" && !ctrl_or_cmd && !shift && !mods.alt && !mods.platform && !mods.control
        {
            if self.state.keybinding_preset == KeybindingPreset::IntelliJ
                && !self.inputs.any_focused(window, cx)
                && self.state.inline_rename.is_none()
            {
                let now = Instant::now();
                if self
                    .last_shift_tap_at
                    .is_some_and(|prev| now.duration_since(prev) <= DOUBLE_SHIFT_WINDOW)
                {
                    self.last_shift_tap_at = None;
                    self.open_command_palette_and_focus(window, cx);
                    cx.notify();
                    return true;
                }
                self.last_shift_tap_at = Some(now);
            }
            return false;
        }
        self.last_shift_tap_at = None;

        let Some(action) = self
            .state
            .keybinding_preset
            .resolve(key, ctrl_or_cmd, shift, mods.alt)
        else {
            return false;
        };

        if action.is_global() {
            self.dispatch_global_shortcut(action, window, cx);
            cx.notify();
            return true;
        }

        if !self.inputs.any_focused(window, cx) && self.state.inline_rename.is_none() {
            if self.dispatch_sidebar_shortcut(action, window, cx) {
                cx.notify();
                return true;
            }
        }

        false
    }

    /// Fallback key-down handler for events that propagate past focused child inputs
    /// (e.g. pressing Escape inside an input after any completion menu has closed).
    pub(super) fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.keystroke.key == "escape" && self.state.active_input_target.is_some() {
            self.state.blur_active_input();
            self.restore_workspace_focus(window, cx);
            cx.notify();
        }
    }

    fn has_modal_above_log_viewer(&self) -> bool {
        self.state.environment_editor.is_some()
            || self.state.editor_dialog.is_some()
            || self.state.rename_dialog.is_some()
            || self.state.move_to_dialog.is_some()
            || self.state.pending_delete_path.is_some()
            || self.state.import_dialog.is_some()
            || self.state.wsdl_import_dialog.is_some()
            || self.state.is_command_palette_open
            || self.state.is_settings_modal_open
            || self.state.is_help_modal_open
            || self.state.is_about_modal_open
            || self.state.is_update_modal_open
            || self.state.is_codegen_modal_open
            || self.state.is_cookie_modal_open
            || self.state.is_proxy_modal_open
            || self.state.is_interceptor_modal_open
            || self.state.is_security_vault_modal_open
            || self.state.is_load_tester_modal_open
            || self.state.mock.is_open
            || self.state.git.is_open
    }

    fn has_blocking_modal(&self) -> bool {
        self.state.is_log_viewer_open || self.has_modal_above_log_viewer()
    }

    /// Dismisses the topmost dropdown, context menu, inline rename, or modal overlay.
    /// Returns `true` if something was open and dismissed.
    fn dismiss_topmost_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.state.workspace_store.active_context_menu.is_some() {
            self.state.workspace_store.close_context_menu();
            return true;
        }
        if self.state.open_top_menu.is_some() {
            self.state.close_top_menu();
            return true;
        }
        if self.state.is_env_dropdown_open {
            self.state.close_env_dropdown();
            return true;
        }
        if self.state.is_protocol_dropdown_open {
            self.state.close_protocol_dropdown();
            return true;
        }
        if self.state.is_method_dropdown_open {
            self.state.close_method_dropdown();
            return true;
        }
        if self.state.is_body_format_dropdown_open {
            self.state.close_body_format_dropdown();
            return true;
        }
        if self.state.is_response_lang_dropdown_open {
            self.state.close_response_lang_dropdown();
            return true;
        }
        if self.state.inline_rename.is_some() {
            self.state.cancel_inline_rename();
            self.restore_workspace_focus(window, cx);
            return true;
        }

        if self.state.environment_editor.is_some() {
            self.state.request_close_environment_editor();
        } else if self.state.editor_dialog.is_some() {
            self.state.cancel_editor_dialog();
        } else if self.state.rename_dialog.is_some() {
            self.state.cancel_rename();
        } else if self.state.move_to_dialog.is_some() {
            self.state.cancel_move_to();
        } else if self.state.pending_delete_path.is_some() {
            self.state.cancel_delete();
        } else if self.state.import_dialog.is_some() {
            self.state.close_import_dialog();
        } else if self.state.wsdl_import_dialog.is_some() {
            self.state.close_wsdl_import_dialog();
        } else if self.state.is_command_palette_open {
            self.state.close_command_palette();
        } else if self.state.is_log_viewer_open {
            self.state.is_log_viewer_open = false;
        } else if self.state.is_settings_modal_open {
            self.state.is_settings_modal_open = false;
        } else if self.state.is_help_modal_open {
            self.state.is_help_modal_open = false;
        } else if self.state.is_about_modal_open {
            self.state.is_about_modal_open = false;
        } else if self.state.is_update_modal_open {
            self.state.is_update_modal_open = false;
        } else if self.state.is_codegen_modal_open {
            self.state.is_codegen_modal_open = false;
        } else if self.state.is_cookie_modal_open {
            self.state.is_cookie_modal_open = false;
        } else if self.state.is_proxy_modal_open {
            self.state.is_proxy_modal_open = false;
        } else if self.state.is_interceptor_modal_open {
            self.state.is_interceptor_modal_open = false;
        } else if self.state.is_security_vault_modal_open {
            self.state.is_security_vault_modal_open = false;
        } else if self.state.is_load_tester_modal_open {
            self.state.is_load_tester_modal_open = false;
        } else if self.state.mock.is_open {
            self.state.mock.is_open = false;
        } else if self.state.git.is_open {
            self.state.git.is_open = false;
        } else {
            return false;
        }

        self.restore_workspace_focus(window, cx);
        true
    }

    fn dispatch_global_shortcut(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            Action::SendRequest => {
                self.dispatch_send_request(cx);
            }
            Action::SaveRequest => {
                self.dispatch_save_active_tab(false, cx);
            }
            Action::NewRequest => {
                self.spawn_create_new_request(cx);
            }
            Action::CloseActiveTab => {
                self.state.close_active_tab();
                if self.state.tabs.is_empty() {
                    self.state.blur_active_input();
                }
                self.restore_workspace_focus(window, cx);
            }
            Action::OpenCommandPalette => {
                self.open_command_palette_and_focus(window, cx);
            }
            Action::CloseCommandPalette => {
                if self.state.is_command_palette_open {
                    self.state.close_command_palette();
                    self.restore_workspace_focus(window, cx);
                }
            }
            Action::ToggleLogViewer => {
                self.state.toggle_log_viewer();
            }
            Action::ToggleLayout => {
                self.state.toggle_orientation();
                self.save_preferences_sync();
            }
            Action::ResetDivider => {
                self.state.reset_divider();
                self.save_preferences_sync();
            }
            Action::NextTab => {
                self.state.next_tab();
            }
            Action::PrevTab => {
                self.state.prev_tab();
            }
            _ => {}
        }
    }

    fn dispatch_sidebar_shortcut(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match action {
            Action::TreeUp => {
                self.state.workspace_store.select_prev_node();
                self.sync_sidebar_tree_selection(cx);
                true
            }
            Action::TreeDown => {
                self.state.workspace_store.select_next_node();
                self.sync_sidebar_tree_selection(cx);
                true
            }
            Action::TreeExpand => {
                self.state.workspace_store.expand_selected();
                true
            }
            Action::TreeCollapse => {
                self.state.workspace_store.collapse_selected();
                true
            }
            Action::TreeOpen => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                if selected.is_file() {
                    let _ = self.state.open_file_in_tab(&selected);
                    true
                } else if selected.is_dir() {
                    self.state.toggle_folder(&selected);
                    true
                } else {
                    false
                }
            }
            Action::DuplicateItem => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                let Some(root) = self
                    .state
                    .workspace_store
                    .collection_root_for_path(&selected)
                else {
                    return false;
                };
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Ok(p) = srv.duplicate_item(&root, &selected).await {
                            let _ = this.update(&mut cx, |this, cx| {
                                if p.is_file() {
                                    let _ = this.state.open_file_in_tab(&p);
                                }
                                let _ = this.state.reconcile_workspace_sync();
                                this.state.workspace_store.select_node(p);
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
                true
            }
            Action::CopyItem => {
                if self.state.workspace_store.selected_path.is_some() {
                    self.state.workspace_store.copy_selected();
                    true
                } else {
                    false
                }
            }
            Action::PasteItem => {
                let Some(payload) = self.state.workspace_store.clipboard_item.clone() else {
                    return false;
                };
                let Some(target) = self
                    .state
                    .workspace_store
                    .selected_path
                    .clone()
                    .or_else(|| self.state.workspace_store.workspace_root.clone())
                else {
                    return false;
                };
                let target_dir = if target.is_dir() {
                    target
                } else {
                    target.parent().unwrap_or(&target).to_path_buf()
                };
                let Some(root) = self
                    .state
                    .workspace_store
                    .collection_root_for_path(&target_dir)
                else {
                    return false;
                };
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if srv.paste_item(&root, &payload, &target_dir).await.is_ok() {
                            let _ = this.update(&mut cx, |this, cx| {
                                let _ = this.state.reconcile_workspace_sync();
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
                true
            }
            Action::DeleteItem => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                self.state.request_delete(selected);
                true
            }
            Action::RenameItem => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                let is_folder = selected.is_dir();
                self.state.request_rename(selected, is_folder);
                self.inputs.focus_input(&InputKey::RenameDialog, window, cx);
                true
            }
            _ => false,
        }
    }

    pub(super) fn open_command_palette_and_focus(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.open_command_palette();
        self.inputs
            .focus_input(&InputKey::CommandPaletteSearch, window, cx);
    }

    fn restore_workspace_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(ref focus) = self.focus_handle {
            window.focus(focus, cx);
        }
    }

    fn sync_sidebar_tree_selection(&mut self, cx: &mut Context<Self>) {
        let Some(selected) = self.state.workspace_store.selected_path.clone() else {
            return;
        };
        let target_id = if selected.is_dir() {
            format!("folder:{}", selected.display())
        } else {
            format!("file:{}", selected.display())
        };
        self.sidebar_tree_state.update(cx, |ts, cx| {
            let key = SharedString::from(target_id);
            if let Some(ix) = ts.index_of(&key) {
                ts.set_selected_index(Some(ix), cx);
                ts.scroll_to_item(ix, gpui::ScrollStrategy::Nearest);
            } else {
                ts.set_selected_index(None, cx);
            }
        });
    }
}
