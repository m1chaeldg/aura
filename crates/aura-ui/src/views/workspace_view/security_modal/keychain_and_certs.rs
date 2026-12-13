use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::views::workspace_view) fn render_keychain_section(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        v_flex()
            .w_full()
            .min_w_0()
            .gap_3()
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
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("OS Keychain & Credential Manager"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("Store and retrieve secrets securely in your operating system keychain."),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .child(Tag::secondary().xsmall().child("keyring://service/key")),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_start()
                    .child(
                        v_flex()
                            .w(px(160.0))
                            .flex_shrink_0()
                            .gap_1()
                            .child(div().text_xs().text_color(fg).child("Service"))
                            .when_some(self.inputs.get_input(&InputKey::KeychainService), |d, inp| {
                                d.child(Input::new(inp).xsmall().w_full())
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(div().text_xs().text_color(fg).child("Key Name"))
                            .when_some(self.inputs.get_input(&InputKey::KeychainKey), |d, inp| {
                                d.child(Input::new(inp).xsmall().w_full())
                            }),
                    ),
            )
            .child(
                v_flex()
                    .w_full()
                    .gap_1()
                    .child(div().text_xs().text_color(fg).child("Secret Value"))
                    .when_some(self.inputs.get_input(&InputKey::KeychainValue), |d, inp| {
                        d.child(Input::new(inp).xsmall().w_full())
                    }),
            )
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Button::new("kc-store-btn")
                                    .label("Save to Keychain")
                                    .xsmall()
                                    .primary()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let svc = this.state.keychain_service.trim().to_string();
                                        let key = this.state.keychain_key.trim().to_string();
                                        let val = this.state.keychain_value.clone();
                                        if key.is_empty() {
                                            this.state.status_message =
                                                Some("Keychain key name is required".to_string());
                                            cx.notify();
                                            return;
                                        }
                                        cx.spawn(async move |view, cx| {
                                            let res = cx
                                                .background_executor()
                                                .spawn(async move {
                                                    aura_engine::keychain_set(&svc, &key, &val)
                                                        .map(|_| {
                                                            let eff = if svc.is_empty() {
                                                                "aura"
                                                            } else {
                                                                svc.as_str()
                                                            };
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
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let svc = this.state.keychain_service.trim().to_string();
                                        let key = this.state.keychain_key.trim().to_string();
                                        if key.is_empty() {
                                            this.state.status_message =
                                                Some("Keychain key name is required".to_string());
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
                                                        this.state.status_message = Some(
                                                            "Loaded secret from OS Keychain"
                                                                .to_string(),
                                                        );
                                                    }
                                                    Ok(None) => {
                                                        this.state.status_message = Some(format!(
                                                            "No OS keychain secret found for '{key}'"
                                                        ));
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
                    .child(
                        Button::new("kc-del-btn")
                            .label("Delete")
                            .xsmall()
                            .danger()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                let svc = this.state.keychain_service.trim().to_string();
                                let key = this.state.keychain_key.trim().to_string();
                                if key.is_empty() {
                                    this.state.status_message =
                                        Some("Keychain key name is required".to_string());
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
                                                this.state.status_message = Some(
                                                    "Deleted secret from OS Keychain".to_string(),
                                                );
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
            .w_full()
            .min_w_0()
            .gap_3()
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
                        v_flex()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("Domain Client Certificates (mTLS)"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("Present client certificates automatically when connecting to matching domains."),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .child(Tag::secondary().xsmall().child(".pem / .pfx / .p12")),
                    ),
            )
            .when(certs.is_empty(), |d| {
                d.child(
                    div()
                        .w_full()
                        .px_2p5()
                        .py_2()
                        .rounded(radius)
                        .border_1()
                        .border_color(border)
                        .text_xs()
                        .text_color(muted)
                        .child("No domain client certificates configured yet."),
                )
            })
            .children(certs.into_iter().enumerate().map(|(idx, c)| {
                let dom = c.domain.unwrap_or_else(|| "*".to_string());
                let path = c.cert_path;
                let enabled = c.enabled;
                let view_tog = cx.entity().clone();
                h_flex()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .px_2p5()
                    .py_1p5()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .items_center()
                            .child(
                                div().flex_shrink_0().child(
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
                                ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(dom),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(path),
                            ),
                    )
                    .child(
                        div().flex_shrink_0().child(
                            Button::new(ElementId::NamedInteger("dom-cert-del".into(), idx as u64))
                                .label("Remove")
                                .xsmall()
                                .ghost()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.remove_domain_cert(idx);
                                    cx.notify();
                                })),
                        ),
                    )
            }))
            .child(div().w_full().h(px(1.0)).bg(border))
            .child(
                v_flex()
                    .w_full()
                    .gap_2()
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
                                    .child(div().text_xs().text_color(fg).child("Domain Pattern"))
                                    .when_some(
                                        self.inputs.get_input(&InputKey::DomainCertDomain),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(div().text_xs().text_color(fg).child("Passphrase (Optional)"))
                                    .when_some(
                                        self.inputs.get_input(&InputKey::DomainCertPassphrase),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_end()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(div().text_xs().text_color(fg).child("Certificate File (.pem / .pfx / .p12)"))
                                    .when_some(
                                        self.inputs.get_input(&InputKey::DomainCertPath),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ),
                            )
                            .child(
                                Button::new("dom-cert-browse-btn")
                                    .icon(icon(IconName::FolderOpen))
                                    .label("Browse")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_modal_file_dialog(
                                            crate::services::WorkspaceService::client_cert_dialog(),
                                            cx,
                                            |d| async move {
                                                d.pick_file().await.map(|h| h.path().to_path_buf())
                                            },
                                            |this, path, cx| {
                                                if let Some(p) = path {
                                                    this.state.draft_cert_path =
                                                        p.to_string_lossy().to_string();
                                                    cx.notify();
                                                }
                                            },
                                        );
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .w_full()
                            .gap_2()
                            .items_end()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_1()
                                    .child(div().text_xs().text_color(fg).child("Private Key File (Optional for .pem)"))
                                    .when_some(
                                        self.inputs.get_input(&InputKey::DomainCertKeyPath),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ),
                            )
                            .child(
                                Button::new("dom-cert-key-browse-btn")
                                    .icon(icon(IconName::FolderOpen))
                                    .label("Browse")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_modal_file_dialog(
                                            crate::services::WorkspaceService::client_cert_dialog(),
                                            cx,
                                            |d| async move {
                                                d.pick_file().await.map(|h| h.path().to_path_buf())
                                            },
                                            |this, path, cx| {
                                                if let Some(p) = path {
                                                    this.state.draft_cert_key_path =
                                                        p.to_string_lossy().to_string();
                                                    cx.notify();
                                                }
                                            },
                                        );
                                    })),
                            ),
                    )
                    .child(
                        h_flex().w_full().justify_end().child(
                            Button::new("dom-cert-add-btn")
                                .label("Add Certificate")
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Small)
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
                    ),
            )
    }
}
