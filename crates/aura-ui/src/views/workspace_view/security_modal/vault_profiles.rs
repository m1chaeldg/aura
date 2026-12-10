use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::views::workspace_view) fn render_vault_profiles_section(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        let hc_profiles = self.state.vault_config.hashicorp_profiles.clone();
        let aws_profiles = self.state.vault_config.aws_profiles.clone();
        let kp_profiles = self.state.vault_config.keepass_profiles.clone();
        v_flex()
            .gap_2()
            .child(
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
                    .child("HASHICORP VAULT (vault://[profile@]path#field)"),
            )
            .children(hc_profiles.into_iter().enumerate().map(|(idx, p)| {
                let p_addr = p.addr.clone();
                let p_ns = p.namespace.clone();
                let p_id = p.id.clone();
                let p_verify = p.verify_ssl;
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
                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(fg).child(p.name))
                            .child(div().text_xs().text_color(muted).child(p.addr)),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new(ElementId::NamedInteger("hc-test".into(), idx as u64))
                                    .label("Test")
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        let addr = p_addr.clone();
                                        let ns = p_ns.clone();
                                        let id = p_id.clone();
                                        let fallback_tok = this.state.vault_config.vault_token.clone();
                                        cx.spawn(async move |view, cx| {
                                            let res = cx.background_executor().spawn(async move {
                                                let tok = aura_engine::get_vault_profile_token(&id)
                                                    .ok()
                                                    .flatten()
                                                    .unwrap_or(fallback_tok);
                                                let rt = tokio::runtime::Runtime::new().map_err(|e| format!("{e}"))?;
                                                rt.block_on(aura_engine::test_hashicorp_vault_connection(
                                                    &addr,
                                                    &tok,
                                                    ns.as_deref(),
                                                    p_verify,
                                                ))
                                                .map_err(|e| format!("{e}"))
                                            }).await;
                                            let _ = view.update(cx, |this, cx| {
                                                this.state.status_message = Some(match res {
                                                    Ok(msg) | Err(msg) => msg,
                                                });
                                                cx.notify();
                                            });
                                        }).detach();
                                    })),
                            )
                            .child(
                                Button::new(ElementId::NamedInteger("hc-del".into(), idx as u64))
                                    .label("Remove")
                                    .xsmall()
                                    .ghost()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.remove_hashicorp_vault_profile(idx);
                                        cx.notify();
                                    })),
                            ),
                    )
            }))
            .child(
                h_flex()
                    .gap_1p5()
                    .child(
                        div().w(px(120.0)).when_some(
                            self.inputs.get_input(&InputKey::VaultProfileName),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::VaultAddr),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::VaultToken),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().w(px(110.0)).when_some(
                            self.inputs.get_input(&InputKey::VaultNamespace),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        Button::new("hc-add-btn")
                            .label("Add")
                            .xsmall()
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                match this.state.add_hashicorp_vault_profile() {
                                    Ok(name) => {
                                        this.state.status_message = Some(format!("Added HashiCorp Vault profile '{name}' (token stored in Keychain)"));
                                    }
                                    Err(e) => this.state.status_message = Some(e),
                                }
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .pt_2()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child("AWS SECRETS MANAGER (aws-sm://[profile@]secret_id#key)"),
            )
            .children(aws_profiles.into_iter().enumerate().map(|(idx, p)| {
                let reg = p.region.clone();
                let prof = p.profile.clone();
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
                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(fg).child(p.name))
                            .child(div().text_xs().text_color(muted).child(format!("{} ({})", p.region, p.profile.as_deref().unwrap_or("default/env")))),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new(ElementId::NamedInteger("aws-test".into(), idx as u64))
                                    .label("Test")
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(move |_this, _, _, cx| {
                                        let r = reg.clone();
                                        let pr = prof.clone();
                                        cx.spawn(async move |view, cx| {
                                            let res = cx.background_executor().spawn(async move {
                                                aura_engine::test_aws_credentials(&r, pr.as_deref())
                                                    .map_err(|e| format!("{e}"))
                                            }).await;
                                            let _ = view.update(cx, |this, cx| {
                                                this.state.status_message = Some(match res {
                                                    Ok(msg) | Err(msg) => msg,
                                                });
                                                cx.notify();
                                            });
                                        }).detach();
                                    })),
                            )
                            .child(
                                Button::new(ElementId::NamedInteger("aws-del".into(), idx as u64))
                                    .label("Remove")
                                    .xsmall()
                                    .ghost()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.remove_aws_vault_profile(idx);
                                        cx.notify();
                                    })),
                            ),
                    )
            }))
            .child(
                h_flex()
                    .gap_1p5()
                    .child(
                        div().w(px(130.0)).when_some(
                            self.inputs.get_input(&InputKey::AwsProfileName),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::VaultAwsRegion),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::VaultAwsProfile),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        Button::new("aws-add-btn")
                            .label("Add")
                            .xsmall()
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                match this.state.add_aws_vault_profile() {
                                    Ok(name) => {
                                        this.state.status_message = Some(format!("Added AWS Secrets Manager profile '{name}'"));
                                    }
                                    Err(e) => this.state.status_message = Some(e),
                                }
                                cx.notify();
                            })),
                    ),
            ),
    )
    // 2b. KeePass (.kdbx) Profiles
    .child(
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
                    .child("KEEPASS .KDBX DATABASES (keepass://[profile@]Group/Entry#Password)"),
            )
            .children(kp_profiles.into_iter().enumerate().map(|(idx, p)| {
                let p_id = p.id.clone();
                let p_db = p.db_path.clone();
                let p_kf = p.keyfile_path.clone();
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
                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(fg).child(p.name))
                            .child(div().text_xs().text_color(muted).child(p.db_path)),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new(ElementId::NamedInteger("kp-test".into(), idx as u64))
                                    .label("Test")
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(move |_this, _, _, cx| {
                                        let id = p_id.clone();
                                        let db = p_db.clone();
                                        let kf = p_kf.clone();
                                        cx.spawn(async move |view, cx| {
                                            let res = cx.background_executor().spawn(async move {
                                                let pw = aura_engine::get_keepass_profile_password(&id)
                                                    .ok()
                                                    .flatten();
                                                let rt = tokio::runtime::Runtime::new().map_err(|e| format!("{e}"))?;
                                                rt.block_on(aura_engine::test_keepass_connection(
                                                    &db,
                                                    pw.as_deref(),
                                                    kf.as_deref(),
                                                ))
                                                .map_err(|e| format!("{e}"))
                                            }).await;
                                            let _ = view.update(cx, |this, cx| {
                                                this.state.status_message = Some(match res {
                                                    Ok(msg) | Err(msg) => msg,
                                                });
                                                cx.notify();
                                            });
                                        }).detach();
                                    })),
                            )
                            .child(
                                Button::new(ElementId::NamedInteger("kp-del".into(), idx as u64))
                                    .label("Remove")
                                    .xsmall()
                                    .ghost()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.remove_keepass_profile(idx);
                                        cx.notify();
                                    })),
                            ),
                    )
            }))
            .child(
                h_flex()
                    .gap_1p5()
                    .child(
                        div().w(px(110.0)).when_some(
                            self.inputs.get_input(&InputKey::KeePassProfileName),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().flex_1().when_some(
                            self.inputs.get_input(&InputKey::KeePassDbPath),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().w(px(130.0)).when_some(
                            self.inputs.get_input(&InputKey::KeePassKeyfilePath),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        div().w(px(130.0)).when_some(
                            self.inputs.get_input(&InputKey::KeePassPassword),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(
                        Button::new("kp-add-btn")
                            .label("Add")
                            .xsmall()
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                match this.state.add_keepass_profile() {
                                    Ok(name) => {
                                        this.state.status_message = Some(format!("Added KeePass profile '{name}' (password stored in Keychain)"));
                                    }
                                    Err(e) => this.state.status_message = Some(e),
                                }
                                cx.notify();
                            })),
                    ),
            ),
            )
    }
}
