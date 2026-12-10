use super::AuraWorkspaceView;
use crate::app_state::MockEditorMode;
use crate::input_registry::InputKey;
use crate::theme::{icon, subtle_surface};
use aura_core::mock::MockUnmatchedPolicy;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_mock_toolbar(&self, cx: &mut Context<Self>) -> Div {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let running = self.state.mock.server_handle.is_some();
        let listen_addr = self
            .state
            .mock
            .server_handle
            .as_ref()
            .map(|h| format!("http://{}", h.listen_addr))
            .unwrap_or_else(|| format!("http://{}", self.state.mock.host_port));
        let is_passthrough = matches!(
            self.state.mock.config.unmatched,
            MockUnmatchedPolicy::ProxyPassthrough { .. }
        );
        let cors = self.state.mock.config.cors_preflight;
        let collection_name = self
            .state
            .workspace_store
            .active_collection()
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Workspace".to_string());
        let active_profile = self.state.mock.active_profile.clone();

        v_flex()
            .gap_1p5()
            .p_2()
            .border_b_1()
            .border_color(border)
            .bg(subtle_surface(cx))
            // Row 1: Server controls, collection/profile selector, Back button
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .justify_between()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Tag::secondary()
                                    .xsmall()
                                    .child(format!("{collection_name}/mocks/{active_profile}.toml")),
                            )
                            .child(div().w(px(155.0)).when_some(
                                self.inputs.get_input(&InputKey::MockHostPort),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(
                                Button::new("mock-ws-toggle-btn")
                                    .label(if running { "Stop Server" } else { "Start Server" })
                                    .xsmall()
                                    .primary()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.dispatch_toggle_mock_server(cx);
                                    })),
                            )
                            .child(if running {
                                Tag::success().xsmall().child("LIVE")
                            } else {
                                Tag::secondary().xsmall().child("STOPPED")
                            })
                            .child(div().text_xs().text_color(muted).child(listen_addr)),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(self.render_mock_mode_btn(MockEditorMode::Visual, cx))
                            .child(self.render_mock_mode_btn(MockEditorMode::Code, cx))
                            .child(self.render_mock_mode_btn(MockEditorMode::Split, cx))
                            .child(
                                Button::new("mock-ws-back-btn")
                                    .icon(icon(IconName::ArrowLeft))
                                    .label("Requests")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.mock.is_open = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            // Row 2: Profiles, CORS, Unmatched policy, Generate from tabs
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .children(self.state.mock.available_profiles.iter().enumerate().map(
                        |(i, prof)| {
                            let prof_name = prof.clone();
                            let is_active = prof == &active_profile;
                            let btn = Button::new(("mock-prof-btn", i))
                                .label(format!("{prof}.toml"))
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.load_mock_profile(&prof_name);
                                    cx.notify();
                                }));
                            if is_active {
                                btn.primary()
                            } else {
                                btn.outline()
                            }
                        },
                    ))
                    .child(div().w(px(140.0)).when_some(
                        self.inputs.get_input(&InputKey::MockProfileName),
                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                    ))
                    .child(
                        Button::new("mock-save-prof-btn")
                            .label("Save As")
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let name = this.state.mock.new_profile_name.clone();
                                this.state.create_mock_profile(&name);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("mock-cors-btn")
                            .label(if cors { "CORS: On" } else { "CORS: Off" })
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.mock.config.cors_preflight =
                                    !this.state.mock.config.cors_preflight;
                                this.state.sync_mock_ui_to_toml();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("mock-ws-unmatched-btn")
                            .label(if is_passthrough {
                                "Unmatched: Passthrough"
                            } else {
                                "Unmatched: 404 JSON"
                            })
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.mock.config.unmatched = if matches!(
                                    this.state.mock.config.unmatched,
                                    MockUnmatchedPolicy::NotFound
                                ) {
                                    MockUnmatchedPolicy::ProxyPassthrough {
                                        target_base_url: this.state.mock.passthrough_url.clone(),
                                    }
                                } else {
                                    MockUnmatchedPolicy::NotFound
                                };
                                this.state.sync_mock_ui_to_toml();
                                cx.notify();
                            })),
                    )
                    .when(is_passthrough, |el| {
                        el.child(div().w(px(180.0)).when_some(
                            self.inputs.get_input(&InputKey::MockPassthroughUrl),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ))
                    })
                    .child(
                        Button::new("mock-ws-gen-tabs-btn")
                            .label("+ From Tabs")
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.generate_mock_routes_from_tabs();
                                cx.notify();
                            })),
                    )
                    .child(div().text_xs().text_color(fg).child("")),
            )
    }

    fn render_mock_mode_btn(&self, mode: MockEditorMode, cx: &mut Context<Self>) -> Button {
        let active = self.state.mock.editor_mode == mode;
        let id = match mode {
            MockEditorMode::Visual => "mock-mode-visual",
            MockEditorMode::Code => "mock-mode-code",
            MockEditorMode::Split => "mock-mode-split",
        };
        let btn = Button::new(id)
            .label(mode.label())
            .xsmall()
            .rounded(ButtonRounded::Small)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.state.mock.editor_mode = mode;
                cx.notify();
            }));
        if active {
            btn.primary()
        } else {
            btn.outline()
        }
    }
}
