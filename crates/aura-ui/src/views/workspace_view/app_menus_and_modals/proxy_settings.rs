use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::{icon, subtle_surface};
use aura_core::model::ProxyMode;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_proxy_settings_section(
        &self,
        el: Div,
        fg: Hsla,
        muted: Hsla,
        border: Hsla,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let surface = subtle_surface(cx);
        let danger = cx.theme().danger;
        let proxy = &self.state.global_proxy;
        let mode = proxy.mode;
        let view_en = cx.entity().clone();
        let view_auth = cx.entity().clone();
        let http_err = self.state.proxy_http_url_error.clone();
        let https_err = self.state.proxy_https_url_error.clone();
        let detected_summary = self
            .state
            .detected_system_proxy
            .as_ref()
            .map(|d| d.summary())
            .unwrap_or_else(|| "Click Refresh to inspect OS proxy settings".to_string());

        el.child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(border)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("Proxy Mode"),
                        )
                        .child(Tag::secondary().xsmall().child("Global (All Workspaces)")),
                )
                .child(
                    v_flex().gap_1p5().children(ProxyMode::ALL.into_iter().map(|m| {
                        let active = mode == m;
                        let bg = if active { surface } else { gpui::transparent_black() };
                        div()
                            .id(ElementId::Name(format!("proxy-mode-{m:?}").into()))
                            .p_2()
                            .rounded(radius)
                            .bg(bg)
                            .border_1()
                            .border_color(if active { cx.theme().primary } else { border })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _window, cx| {
                                this.state.set_global_proxy_mode(m);
                                cx.notify();
                            }))
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(fg)
                                                    .child(m.label()),
                                            )
                                            .when(m == ProxyMode::Automatic, |h| {
                                                h.child(Tag::info().xsmall().child("Default"))
                                            }),
                                    )
                                    .child(div().text_xs().text_color(muted).child(m.description())),
                            )
                    })),
                ),
        )
        .when(mode == ProxyMode::Automatic, |el| {
            el.child(
                v_flex()
                    .gap_2()
                    .p_3()
                    .rounded(radius)
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("Detected OS Proxy"),
                            )
                            .child(
                                Button::new("proxy-refresh-system-btn")
                                    .icon(icon(IconName::RefreshCw))
                                    .label("Refresh")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.state.refresh_detected_system_proxy();
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(div().text_xs().text_color(muted).child(detected_summary)),
            )
        })
        .when(mode == ProxyMode::Custom, |el| {
            el.child(
                v_flex()
                    .gap_2p5()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("Custom Proxy Configuration"),
                            )
                            .child(
                                Checkbox::new("custom-proxy-enabled-cb")
                                    .checked(proxy.enabled)
                                    .label("Enable proxy")
                                    .small()
                                    .on_click(move |_, _window, app| {
                                        view_en.update(app, |this, cx| {
                                            this.state.toggle_global_proxy_enabled();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(fg)
                                    .child("HTTP Proxy (routes http:// requests)"),
                            )
                            .when_some(self.inputs.get_input(&InputKey::GlobalProxyHttpUrl), |d, inp| {
                                d.child(Input::new(inp).xsmall().w_full())
                            })
                            .when_some(http_err, |d, err| {
                                d.child(div().text_xs().text_color(danger).child(err))
                            }),
                    )
                    .child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(fg)
                                    .child("HTTPS Proxy (routes https:// requests)"),
                            )
                            .when_some(self.inputs.get_input(&InputKey::GlobalProxyHttpsUrl), |d, inp| {
                                d.child(Input::new(inp).xsmall().w_full())
                            })
                            .when_some(https_err, |d, err| {
                                d.child(div().text_xs().text_color(danger).child(err))
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Leave either field empty to use no proxy for that protocol. Supports http://, https://, and socks5:// (e.g. socks5://localhost:1080)."),
                    ),
            )
        })
        .when(mode != ProxyMode::NoProxy, |el| {
            el.child(
                v_flex()
                    .gap_2()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("Proxy Authentication (HTTP Basic)"),
                            )
                            .child(
                                Switch::new("global-proxy-auth-sw")
                                    .checked(proxy.auth_enabled)
                                    .small()
                                    .on_change(move |_, _, app| {
                                        view_auth.update(app, |this, cx| {
                                            this.state.toggle_global_proxy_auth();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .when(proxy.auth_enabled, |d| {
                        d.child(
                            h_flex()
                                .gap_2()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("User"))
                                        .when_some(
                                            self.inputs.get_input(&InputKey::GlobalProxyUsername),
                                            |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                        ),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("Password"))
                                        .when_some(
                                            self.inputs.get_input(&InputKey::GlobalProxyPassword),
                                            |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                        ),
                                ),
                        )
                    }),
            )
            .child(
                v_flex()
                    .gap_1p5()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child("Bypass Rules"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Comma-separated hosts that connect directly (e.g. 127.0.0.1, localhost, *.internal.company.com, localhost:3000)."),
                    )
                    .when_some(self.inputs.get_input(&InputKey::GlobalProxyBypass), |d, inp| {
                        d.child(Input::new(inp).xsmall().w_full())
                    }),
            )
        })
    }
}
