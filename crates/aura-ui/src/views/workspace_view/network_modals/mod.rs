mod capture_and_codegen;
mod cookie_and_proxy;

use super::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn render_network_modals(&self, el: Div, cx: &mut Context<Self>) -> Div {
        let el = self.render_cookie_jar_modal(el, cx);
        let el = self.render_global_proxy_modal(el, cx);
        let el = self.render_capture_proxy_modal(el, cx);
        let el = self.render_mock_server_modal(el, cx);
        self.render_codegen_modal(el, cx)
    }
}
