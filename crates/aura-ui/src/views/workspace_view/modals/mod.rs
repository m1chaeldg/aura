mod env_editor_body;
mod env_editor_footer;
mod env_editor_modal;
mod import_dialogs;
mod item_dialogs;

use super::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn apply_workspace_modals(&self, el: Div, cx: &mut Context<Self>) -> Div {
        let el = self.render_item_dialogs(el, cx);
        let el = self.render_environment_editor_modal(el, cx);
        let el = self.render_import_dialogs(el, cx);
        let el = self.render_security_vault_modal(el, cx);
        let el = self.render_git_modal(el, cx);
        let el = self.render_load_tester_modal(el, cx);
        self.render_network_modals(el, cx)
    }
}
