mod ai_settings;
mod commands;
mod general_settings;
mod info_modals;
mod menu_bar;
mod proxy_settings;
mod settings_modal;

use super::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn apply_app_info_and_settings_modals(
        &self,
        el: Div,
        cx: &mut Context<Self>,
    ) -> Div {
        let el = self.render_settings_modal(el, cx);
        self.render_info_modals(el, cx)
    }
}
