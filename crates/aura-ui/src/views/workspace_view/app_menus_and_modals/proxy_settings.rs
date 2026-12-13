use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::{icon, subtle_surface};
use aura_core::model::{ProxyMode, ProxyProtocol};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, Textarea};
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
        let per_protocol = self.state.proxy_per_protocol
            || (!proxy.http_proxy.trim().is_empty() || !proxy.https_proxy.trim().is_empty());
        let http_err = self.state.proxy_http_url_error.clone();
        let https_err = self.state.proxy_https_url_error.clone();
        let port_err = self.state.proxy_port_error.clone();
        let detected_summary = self
            .state
            .detected_system_proxy
            .as_ref()
            .map(|d| d.summary())
            .unwrap_or_else(|| "Click Refresh to inspect OS proxy settings".to_string());

        let view_en = cx.entity().clone();
        let view_per_proto = cx.entity().clone();
        let view_auth = cx.entity().clone();
        let view_socks_dns = cx.entity().clone();

        let protocols = [
            (ProxyProtocol::Http, "HTTP"),
            (ProxyProtocol::Https, "HTTPS"),
            (ProxyProtocol::Socks5, "SOCKS5"),
        ];
        let is_socks5 = matches!(
            proxy.protocol,
            ProxyProtocol::Socks5 | ProxyProtocol::Socks5h
        );

        el.child(
            v_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(border)
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("Proxy Mode"),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .child(Tag::secondary().xsmall().child("Global (All Workspaces)")),
                        ),
                )
                .child(
                    v_flex().w_full().gap_1p5().children(ProxyMode::ALL.into_iter().map(|m| {
                        let active = mode == m;
                        let bg = if active { surface } else { gpui::transparent_black() };
                        div()
                            .id(ElementId::Name(format!("proxy-mode-{m:?}").into()))
                            .w_full()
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
                                    .w_full()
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
                    .w_full()
                    .min_w_0()
                    .gap_2()
                    .p_3()
                    .rounded(radius)
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("Detected OS Proxy"),
                            )
                            .child(
                                div().flex_shrink_0().child(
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
                            ),
                    )
                    .child(div().w_full().text_xs().text_color(muted).child(detected_summary)),
            )
        })
        .when(mode == ProxyMode::Custom, |el| {
            let mut proto_row = h_flex().flex_wrap().gap_1p5();
            for (idx, (proto, label)) in protocols.into_iter().enumerate() {
                let is_sel = if proto == ProxyProtocol::Socks5 {
                    is_socks5
                } else {
                    proxy.protocol == proto
                };
                let btn = Button::new(ElementId::NamedInteger("proxy-proto-btn".into(), idx as u64))
                    .label(label)
                    .xsmall()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, _window, cx| {
                        let target_proto = if proto == ProxyProtocol::Socks5
                            && this.state.global_proxy.protocol == ProxyProtocol::Socks5h
                        {
                            ProxyProtocol::Socks5h
                        } else {
                            proto
                        };
                        this.state.set_global_proxy_protocol(target_proto);
                        cx.notify();
                    }));
                proto_row = proto_row.child(if is_sel { btn.primary() } else { btn.outline() });
            }

            el.child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap_3()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child("Custom Proxy Server"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Route outbound requests through a manual HTTP, HTTPS, or SOCKS5 proxy."),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .gap_2()
                                    .items_center()
                                    .child(div().text_xs().text_color(muted).child("Enabled"))
                                    .child(
                                        Switch::new("custom-proxy-enabled-sw")
                                            .checked(proxy.enabled)
                                            .small()
                                            .on_change(move |_, _, app| {
                                                view_en.update(app, |this, cx| {
                                                    this.state.toggle_global_proxy_enabled();
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .px_2p5()
                            .py_2()
                            .rounded(radius)
                            .bg(surface)
                            .border_1()
                            .border_color(border)
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(fg)
                                            .child("Use different proxy per protocol"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Configure separate proxy URLs for http:// and https:// requests."),
                                    ),
                            )
                            .child(
                                div().flex_shrink_0().child(
                                    Switch::new("custom-proxy-per-proto-sw")
                                        .checked(per_protocol)
                                        .small()
                                        .on_change(move |_, _, app| {
                                            view_per_proto.update(app, |this, cx| {
                                                this.state.toggle_global_proxy_per_protocol();
                                                cx.notify();
                                            });
                                        }),
                                ),
                            ),
                    )
                    .when(!per_protocol, |d| {
                        d.child(
                            v_flex()
                                .w_full()
                                .gap_1p5()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(fg)
                                        .child("Proxy Protocol"),
                                )
                                .child(proto_row),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .items_start()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_1()
                                        .child(div().text_xs().text_color(fg).child("Proxy Host"))
                                        .when_some(
                                            self.inputs.get_input(&InputKey::GlobalProxyHost),
                                            |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                        ),
                                )
                                .child(
                                    v_flex()
                                        .w(px(120.0))
                                        .flex_shrink_0()
                                        .gap_1()
                                        .child(div().text_xs().text_color(fg).child("Port"))
                                        .when_some(
                                            self.inputs.get_input(&InputKey::GlobalProxyPort),
                                            |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                        ),
                                ),
                        )
                        .when(is_socks5, |d| {
                            d.child(
                                Checkbox::new("proxy-socks5-dns-cb")
                                    .checked(proxy.protocol == ProxyProtocol::Socks5h)
                                    .label("Proxy DNS when using SOCKS5")
                                    .small()
                                    .on_click(move |_, _window, app| {
                                        view_socks_dns.update(app, |this, cx| {
                                            let next = if this.state.global_proxy.protocol
                                                == ProxyProtocol::Socks5h
                                            {
                                                ProxyProtocol::Socks5
                                            } else {
                                                ProxyProtocol::Socks5h
                                            };
                                            this.state.set_global_proxy_protocol(next);
                                            cx.notify();
                                        });
                                    }),
                            )
                        })
                        .when_some(port_err, |d, err| {
                            d.child(div().text_xs().text_color(danger).child(err))
                        })
                    })
                    .when(per_protocol, |d| {
                        d.child(
                            v_flex()
                                .w_full()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(fg)
                                        .child("HTTP Proxy URL (routes http:// requests)"),
                                )
                                .when_some(
                                    self.inputs.get_input(&InputKey::GlobalProxyHttpUrl),
                                    |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                )
                                .when_some(http_err, |el, err| {
                                    el.child(div().text_xs().text_color(danger).child(err))
                                }),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .gap_1()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(fg)
                                        .child("HTTPS Proxy URL (routes https:// requests)"),
                                )
                                .when_some(
                                    self.inputs.get_input(&InputKey::GlobalProxyHttpsUrl),
                                    |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                )
                                .when_some(https_err, |el, err| {
                                    el.child(div().text_xs().text_color(danger).child(err))
                                }),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Supports http://, https://, socks5://, and socks5h:// (e.g. socks5://localhost:1080). Leave empty for direct connection."),
                        )
                    })
                    .child(div().w_full().h(px(1.0)).bg(border))
                    .child(
                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .child(
                                v_flex()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child("Proxy Authentication"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Send username & password credentials to the proxy server."),
                                    ),
                            )
                            .child(
                                div().flex_shrink_0().child(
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
                            ),
                    )
                    .when(proxy.auth_enabled, |d| {
                        d.child(
                            h_flex()
                                .w_full()
                                .gap_2()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("Username"))
                                        .when_some(
                                            self.inputs.get_input(&InputKey::GlobalProxyUsername),
                                            |el, inp| el.child(Input::new(inp).xsmall().w_full()),
                                        ),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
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
        })
        .when(mode != ProxyMode::NoProxy, |el| {
            el.child(
                v_flex()
                    .w_full()
                    .min_w_0()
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
                            .child("Hosts that connect directly without using the proxy. Enter one host or wildcard pattern per line (or comma-separated)."),
                    )
                    .when_some(
                        self.inputs.get_textarea(&InputKey::GlobalProxyBypass),
                        |d, ta| {
                            d.child(
                                div()
                                    .w_full()
                                    .h(px(96.0))
                                    .child(Textarea::new(ta).size_full().text_xs()),
                            )
                        },
                    ),
            )
        })
    }
}
