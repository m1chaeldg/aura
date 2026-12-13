use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::tag::Tag;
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
            .w_full()
            .min_w_0()
            .gap_3()
            // 1. HashiCorp Vault
            .child(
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
                                            .child("HashiCorp Vault"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Connect to Vault KV v2 secrets engines (tokens stored in OS Keychain)."),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .child(Tag::secondary().xsmall().child("vault://[profile@]path#field")),
                            ),
                    )
                    .when(hc_profiles.is_empty(), |d| {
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
                                .child("No HashiCorp Vault profiles configured."),
                        )
                    })
                    .children(hc_profiles.into_iter().enumerate().map(|(idx, p)| {
                        let p_addr = p.addr.clone();
                        let p_ns = p.namespace.clone();
                        let p_id = p.id.clone();
                        let p_verify = p.verify_ssl;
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
                                        div()
                                            .flex_shrink_0()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child(p.name),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(p.addr),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .gap_1()
                                    .child(
                                        Button::new(ElementId::NamedInteger("hc-test".into(), idx as u64))
                                            .label("Test")
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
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
                                            .w(px(160.0))
                                            .flex_shrink_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("Profile Name"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::VaultProfileName),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("Vault Address"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::VaultAddr),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    ),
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
                                            .child(div().text_xs().text_color(fg).child("Token"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::VaultToken),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .w(px(160.0))
                                            .flex_shrink_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("Namespace (Optional)"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::VaultNamespace),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex().w_full().justify_end().child(
                                    Button::new("hc-add-btn")
                                        .label("Add Vault Profile")
                                        .xsmall()
                                        .primary()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            match this.state.add_hashicorp_vault_profile() {
                                                Ok(name) => {
                                                    this.state.status_message = Some(format!(
                                                        "Added HashiCorp Vault profile '{name}' (token stored in Keychain)"
                                                    ));
                                                }
                                                Err(e) => this.state.status_message = Some(e),
                                            }
                                            cx.notify();
                                        })),
                                ),
                            ),
                    ),
            )
            // 2. AWS Secrets Manager
            .child(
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
                                            .child("AWS Secrets Manager"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Resolve secrets using local AWS SDK profiles and regions."),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .child(Tag::secondary().xsmall().child("aws-sm://[profile@]secret_id#key")),
                            ),
                    )
                    .when(aws_profiles.is_empty(), |d| {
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
                                .child("No AWS Secrets Manager profiles configured."),
                        )
                    })
                    .children(aws_profiles.into_iter().enumerate().map(|(idx, p)| {
                        let reg = p.region.clone();
                        let prof = p.profile.clone();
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
                                        div()
                                            .flex_shrink_0()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child(p.name),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!(
                                                "{} ({})",
                                                p.region,
                                                p.profile.as_deref().unwrap_or("default/env")
                                            )),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .gap_1()
                                    .child(
                                        Button::new(ElementId::NamedInteger("aws-test".into(), idx as u64))
                                            .label("Test")
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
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
                                            .child(div().text_xs().text_color(fg).child("Profile Name"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::AwsProfileName),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("AWS Region"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::VaultAwsRegion),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("AWS CLI Profile"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::VaultAwsProfile),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex().w_full().justify_end().child(
                                    Button::new("aws-add-btn")
                                        .label("Add AWS Profile")
                                        .xsmall()
                                        .primary()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            match this.state.add_aws_vault_profile() {
                                                Ok(name) => {
                                                    this.state.status_message = Some(format!(
                                                        "Added AWS Secrets Manager profile '{name}'"
                                                    ));
                                                }
                                                Err(e) => this.state.status_message = Some(e),
                                            }
                                            cx.notify();
                                        })),
                                ),
                            ),
                    ),
            )
            // 3. KeePass (.kdbx) Databases
            .child(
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
                                            .child("KeePass Databases (.kdbx)"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child("Read entries directly from local KeePass databases (passwords stored in OS Keychain)."),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .child(Tag::secondary().xsmall().child("keepass://[profile@]Group/Entry#Password")),
                            ),
                    )
                    .when(kp_profiles.is_empty(), |d| {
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
                                .child("No KeePass databases configured."),
                        )
                    })
                    .children(kp_profiles.into_iter().enumerate().map(|(idx, p)| {
                        let p_id = p.id.clone();
                        let p_db = p.db_path.clone();
                        let p_kf = p.keyfile_path.clone();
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
                                        div()
                                            .flex_shrink_0()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(fg)
                                            .child(p.name),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(p.db_path),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .flex_shrink_0()
                                    .gap_1()
                                    .child(
                                        Button::new(ElementId::NamedInteger("kp-test".into(), idx as u64))
                                            .label("Test")
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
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
                                            .w(px(160.0))
                                            .flex_shrink_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("Profile Name"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::KeePassProfileName),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_1()
                                            .child(div().text_xs().text_color(fg).child("Master Password"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::KeePassPassword),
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
                                            .child(div().text_xs().text_color(fg).child("Database File (.kdbx)"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::KeePassDbPath),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        Button::new("kp-db-browse-btn")
                                            .icon(icon(IconName::FolderOpen))
                                            .label("Browse")
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.spawn_modal_file_dialog(
                                                    crate::services::WorkspaceService::keepass_db_dialog(),
                                                    cx,
                                                    |d| async move {
                                                        d.pick_file().await.map(|h| h.path().to_path_buf())
                                                    },
                                                    |this, path, cx| {
                                                        if let Some(p) = path {
                                                            this.state.draft_keepass_db_path =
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
                                            .child(div().text_xs().text_color(fg).child("Keyfile Path (Optional)"))
                                            .when_some(
                                                self.inputs.get_input(&InputKey::KeePassKeyfilePath),
                                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                            ),
                                    )
                                    .child(
                                        Button::new("kp-keyfile-browse-btn")
                                            .icon(icon(IconName::FolderOpen))
                                            .label("Browse")
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.spawn_modal_file_dialog(
                                                    crate::services::WorkspaceService::keepass_keyfile_dialog(),
                                                    cx,
                                                    |d| async move {
                                                        d.pick_file().await.map(|h| h.path().to_path_buf())
                                                    },
                                                    |this, path, cx| {
                                                        if let Some(p) = path {
                                                            this.state.draft_keepass_keyfile_path =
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
                                    Button::new("kp-add-btn")
                                        .label("Add KeePass Database")
                                        .xsmall()
                                        .primary()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            match this.state.add_keepass_profile() {
                                                Ok(name) => {
                                                    this.state.status_message = Some(format!(
                                                        "Added KeePass profile '{name}' (password stored in Keychain)"
                                                    ));
                                                }
                                                Err(e) => this.state.status_message = Some(e),
                                            }
                                            cx.notify();
                                        })),
                                ),
                            ),
                    ),
            )
    }
}
