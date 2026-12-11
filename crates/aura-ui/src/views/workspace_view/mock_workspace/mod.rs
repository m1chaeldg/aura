mod inspector;
mod reference_panel;
mod rule_editor;
mod rules_list;
mod toolbar;

use super::AuraWorkspaceView;
use gpui::*;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _};

impl AuraWorkspaceView {
    /// Renders the full main-pane Mock Server Workspace (Toolbar + Left Rules List + Right
    /// When/Then & TOML Code Editor + Bottom Live Hit Inspector).
    pub(in crate::views::workspace_view) fn render_mock_workspace(
        &self,
        cx: &mut Context<Self>,
    ) -> Div {
        let bg = cx.theme().background;
        let border = cx.theme().border;

        v_flex()
            .flex_1()
            .size_full()
            .min_h_0()
            .min_w_0()
            .bg(bg)
            .child(self.render_mock_toolbar(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .border_b_1()
                    .border_color(border)
                    .child(self.render_mock_rules_list(cx))
                    .child(self.render_mock_rule_editor(cx)),
            )
            .child(self.render_mock_inspector(cx))
    }
}
