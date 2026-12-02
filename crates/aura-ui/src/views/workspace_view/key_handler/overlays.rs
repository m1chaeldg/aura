use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    /// Dismisses the topmost dropdown, context menu, inline rename, or modal overlay.
    /// Returns `true` if something was open and dismissed.
    pub(super) fn dismiss_topmost_overlay(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.state.workspace_store.active_context_menu.is_some() {
            self.state.workspace_store.close_context_menu();
            return true;
        }
        if self.state.active_tab_context_menu.is_some() {
            self.state.dismiss_tab_context_menu();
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
}
