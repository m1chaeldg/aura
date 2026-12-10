use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::views::workspace_view) fn render_keychain_section(
        &self,
        border: Hsla,
        _muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child("OS KEYCHAIN / CREDENTIAL MANAGER (keyring://service/key)"),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        div().w(px(140.0)).when_some(
                            self.inputs.get_input(&InputKey::KeychainService),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::KeychainKey),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::KeychainValue),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("kc-store-btn")
                            .label("Save to Keychain")
                            .xsmall()
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let svc = this.state.keychain_service.trim().to_string();
                                let key = this.state.keychain_key.trim().to_string();
                                let val = this.state.keychain_value.clone();
                                if key.is_empty() {
                                    this.state.status_message = Some("Keychain key name is required".to_string());
                                    cx.notify();
                                    return;
                                }
                                cx.spawn(async move |view, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            aura_engine::keychain_set(&svc, &key, &val)
                                                .map(|_| {
                                                    let eff = if svc.is_empty() { "aura" } else { svc.as_str() };
                                                    format!("Saved secret to OS Keychain (reference: keyring://{eff}/{key})")
                                                })
                                                .map_err(|e| format!("{e}"))
                                        })
                                        .await;
                                    let _ = view.update(cx, |this, cx| {
                                        this.state.status_message = Some(match res {
                                            Ok(msg) => msg,
                                            Err(e) => e,
                                        });
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    )
                    .child(
                        Button::new("kc-load-btn")
                            .label("Load Secret")
                            .xsmall()
                            .outline()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let svc = this.state.keychain_service.trim().to_string();
                                let key = this.state.keychain_key.trim().to_string();
                                if key.is_empty() {
                                    this.state.status_message = Some("Keychain key name is required".to_string());
                                    cx.notify();
                                    return;
                                }
                                let key_for_bg = key.clone();
                                cx.spawn(async move |view, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            aura_engine::keychain_get(&svc, &key_for_bg)
                                                .map_err(|e| format!("{e}"))
                                        })
                                        .await;
                                    let _ = view.update(cx, |this, cx| {
                                        match res {
                                            Ok(Some(v)) => {
                                                this.state.keychain_value = v;
                                                this.state.status_message = Some("Loaded secret from OS Keychain".to_string());
                                            }
                                            Ok(None) => {
                                                this.state.status_message = Some(format!("No OS keychain secret found for '{key}'"));
                                            }
                                            Err(e) => {
                                                this.state.status_message = Some(e);
                                            }
                                        }
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    )
                    .child(
                        Button::new("kc-del-btn")
                            .label("Delete")
                            .xsmall()
                            .danger()
                            .on_click(cx.listener(|this, _, _, cx| {
                                let svc = this.state.keychain_service.trim().to_string();
                                let key = this.state.keychain_key.trim().to_string();
                                if key.is_empty() {
                                    this.state.status_message = Some("Keychain key name is required".to_string());
                                    cx.notify();
                                    return;
                                }
                                cx.spawn(async move |view, cx| {
                                    let res = cx
                                        .background_executor()
                                        .spawn(async move {
                                            aura_engine::keychain_delete(&svc, &key)
                                                .map_err(|e| format!("{e}"))
                                        })
                                        .await;
                                    let _ = view.update(cx, |this, cx| {
                                        match res {
                                            Ok(()) => {
                                                this.state.keychain_value.clear();
                                                this.state.status_message = Some("Deleted secret from OS Keychain".to_string());
                                            }
                                            Err(e) => {
                                                this.state.status_message = Some(e);
                                            }
                                        }
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::views::workspace_view) fn render_mtls_certs_section(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        let certs = self.state.domain_client_certs.clone();
        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child("DOMAIN CLIENT CERTIFICATES (mTLS: .pem / .pfx / .p12)"),
            )
            .children(certs.into_iter().enumerate().map(|(idx, c)| {
                let dom = c.domain.unwrap_or_else(|| "*".to_string());
                let path = c.cert_path;
                let enabled = c.enabled;
                let view_tog = cx.entity().clone();
                h_flex()
                    .justify_between()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                Switch::new(ElementId::NamedInteger(
                                    "dom-cert-sw".into(),
                                    idx as u64,
                                ))
                                .checked(enabled)
                                .small()
                                .on_change(move |_, _, app| {
                                    view_tog.update(app, |this, cx| {
                                        this.state.toggle_domain_cert(idx);
                                        cx.notify();
                                    });
                                }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(dom),
                            )
                            .child(div().text_xs().text_color(muted).child(path)),
                    )
                    .child(
                        Button::new(ElementId::NamedInteger("dom-cert-del".into(), idx as u64))
                            .label("Remove")
                            .xsmall()
                            .ghost()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.remove_domain_cert(idx);
                                cx.notify();
                            })),
                    )
            }))
            .child(
                h_flex()
                    .gap_1p5()
                    .child(div().w(px(140.0)).when_some(
                        self.inputs.get_input(&InputKey::DomainCertDomain),
                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                    ))
                    .child(div().flex_1().when_some(
                        self.inputs.get_input(&InputKey::DomainCertPath),
                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                    ))
                    .child(div().flex_1().when_some(
                        self.inputs.get_input(&InputKey::DomainCertKeyPath),
                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                    ))
                    .child(div().w(px(110.0)).when_some(
                        self.inputs.get_input(&InputKey::DomainCertPassphrase),
                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                    ))
                    .child(
                        Button::new("dom-cert-add-btn")
                            .label("Add")
                            .xsmall()
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                match this.state.add_domain_cert() {
                                    Ok(()) => {
                                        this.state.status_message =
                                            Some("Added domain client certificate".to_string());
                                    }
                                    Err(e) => {
                                        this.state.status_message = Some(e);
                                    }
                                }
                                cx.notify();
                            })),
                    ),
            )
    }
}
