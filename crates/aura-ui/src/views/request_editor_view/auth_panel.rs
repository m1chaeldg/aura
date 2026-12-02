use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::ActiveInputTarget;
use crate::input_registry::{InputKey, InputRegistry};
use crate::theme::subtle_surface;
use aura_core::model::{AuraRequest, AuthConfig};
use base64::Engine;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_auth_panel<V: 'static>(
        request: Option<&AuraRequest>,
        inherited_scopes: &[(
            aura_core::model::SettingSource,
            &aura_core::model::ParentScopeConfig,
        )],
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let auth = request.map(|r| &r.auth);
        let active_auth_type = auth.map(|a| a.type_name()).unwrap_or("Inherit");
        const STRATEGIES: [&str; 13] = [
            "Inherit",
            "None",
            "Bearer Token",
            "Basic Auth",
            "API Key",
            "AWS SigV4",
            "OAuth 2.0",
            "Digest Auth",
            "NTLM",
            "OAuth 1.0",
            "Hawk",
            "Akamai EdgeGrid",
            "WSSE",
        ];

        let surface = subtle_surface(cx);
        let field_bg = cx.theme().background;
        let success_color = cx.theme().success;
        let radius = cx.theme().radius;

        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .gap_1p5()
                    .flex_wrap()
                    .children(STRATEGIES.iter().copied().map(|strat| {
                        let is_active = active_auth_type == strat;
                        let btn = Button::new(strat)
                            .label(strat)
                            .xsmall()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(this, RequestEditorAction::SetAuthType(strat), window, cx);
                            }));
                        if is_active {
                            btn.primary()
                        } else {
                            btn.outline()
                        }
                    })),
            )
            .child(match auth {
                Some(AuthConfig::Inherit) | None => {
                    let resolved_parent = inherited_scopes.iter().rev().find_map(|(src, scope)| {
                        scope
                            .auth
                            .as_ref()
                            .filter(|a| !matches!(a, AuthConfig::Inherit))
                            .map(|a| (src, a))
                    });
                    let mut card = v_flex()
                        .p_4()
                        .rounded(radius)
                        .bg(surface)
                        .border_1()
                        .border_color(border)
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(normal)
                                .child("Inherit Auth from Parent"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("This item uses authentication settings defined on its parent collection or folder."),
                        );
                    if let Some((src, parent_auth)) = resolved_parent {
                        let kind_label = match parent_auth {
                            AuthConfig::Bearer { .. } => "Bearer Token",
                            AuthConfig::Basic { .. } => "Basic Auth",
                            AuthConfig::ApiKey { .. } => "API Key",
                            AuthConfig::OAuth2 { .. } => "OAuth 2.0",
                            AuthConfig::AwsSigV4 { .. } => "AWS SigV4",
                            AuthConfig::Digest { .. } => "Digest Auth",
                            AuthConfig::Ntlm { .. } => "NTLM",
                            AuthConfig::OAuth1 { .. } => "OAuth 1.0",
                            AuthConfig::Hawk { .. } => "Hawk",
                            AuthConfig::AkamaiEdgeGrid { .. } => "Akamai EdgeGrid",
                            AuthConfig::Wsse { .. } => "WSSE",
                            AuthConfig::None => "No Auth",
                            AuthConfig::Inherit => "Inherit",
                        };
                        card = card.child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(Self::render_scope_source_tag(src))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(normal)
                                        .child(format!("Active: {kind_label}")),
                                ),
                        );
                    } else {
                        card = card.child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("No parent authentication configured (effectively No Auth)."),
                        );
                    }
                    card
                }
                Some(AuthConfig::None) => v_flex()
                    .p_4()
                    .rounded(radius)
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(normal)
                            .child("No Authentication"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("No Authorization headers or authentication query parameters will be included in the request."),
                    ),
                Some(AuthConfig::Bearer { token }) => Self::render_bearer_auth_panel(
                    token,
                    active_input,
                    inputs,
                    field_bg,
                    border,
                    muted,
                    normal,
                    cx,
                ),
                Some(AuthConfig::Basic { username, password }) => {
                    let is_user_focused =
                        matches!(active_input, Some(ActiveInputTarget::AuthBasicUsername));
                    let is_pass_focused =
                        matches!(active_input, Some(ActiveInputTarget::AuthBasicPassword));
                    let preview = {
                        let encoded = base64::engine::general_purpose::STANDARD
                            .encode(format!("{username}:{password}"));
                        format!("Authorization: Basic {encoded}")
                    };

                    v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(muted)
                                .child("BASIC AUTHENTICATION"),
                        )
                        .child(
                            h_flex()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("Username"))
                                        .child(Self::render_inline_input(
                                            "input-basic-username",
                                            inputs.get_input(&InputKey::AuthBasicUsername),
                                            username,
                                            is_user_focused,
                                            false,
                                            field_bg,
                                            border,
                                            normal,
                                        )),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("Password"))
                                        .child(Self::render_inline_input(
                                            "input-basic-password",
                                            inputs.get_input(&InputKey::AuthBasicPassword),
                                            password,
                                            is_pass_focused,
                                            true,
                                            field_bg,
                                            border,
                                            normal,
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .p_2p5()
                                .rounded(radius)
                                .bg(field_bg)
                                .border_1()
                                .border_color(success_color)
                                .font_family("monospace")
                                .text_xs()
                                .text_color(success_color)
                                .child(preview),
                        )
                }
                Some(AuthConfig::ApiKey {
                    key,
                    value,
                    in_header,
                }) => {
                    let in_hdr = *in_header;
                    let is_key_focused =
                        matches!(active_input, Some(ActiveInputTarget::AuthApiKeyName));
                    let is_val_focused =
                        matches!(active_input, Some(ActiveInputTarget::AuthApiKeyValue));

                    v_flex()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(muted)
                                .child("API KEY AUTHENTICATION"),
                        )
                        .child(
                            h_flex()
                                .gap_3()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("Key Name"))
                                        .child(Self::render_inline_input(
                                            "input-apikey-name",
                                            inputs.get_input(&InputKey::AuthApiKeyName),
                                            key,
                                            is_key_focused,
                                            false,
                                            field_bg,
                                            border,
                                            normal,
                                        )),
                                )
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap_1()
                                        .child(div().text_xs().text_color(muted).child("Key Value"))
                                        .child(Self::render_inline_input(
                                            "input-apikey-val",
                                            inputs.get_input(&InputKey::AuthApiKeyValue),
                                            value,
                                            is_val_focused,
                                            false,
                                            field_bg,
                                            border,
                                            normal,
                                        )),
                                ),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .mt_1()
                                .child(div().text_xs().text_color(muted).child("Send In:"))
                                .child({
                                    let btn = Button::new("btn-apikey-hdr")
                                        .label("Header")
                                        .xsmall()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::ToggleApiKeyPlacement(true),
                                                window,
                                                cx,
                                            );
                                        }));
                                    if in_hdr {
                                        btn.primary()
                                    } else {
                                        btn.outline()
                                    }
                                })
                                .child({
                                    let btn = Button::new("btn-apikey-query")
                                        .label("Query Params")
                                        .xsmall()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::ToggleApiKeyPlacement(false),
                                                window,
                                                cx,
                                            );
                                        }));
                                    if !in_hdr {
                                        btn.primary()
                                    } else {
                                        btn.outline()
                                    }
                                }),
                        )
                }
                Some(aws @ AuthConfig::AwsSigV4 { .. }) => Self::render_aws_sigv4_panel(
                    aws,
                    active_input,
                    inputs,
                    field_bg,
                    border,
                    muted,
                    normal,
                    cx,
                    on_action,
                ),
                Some(oauth2 @ AuthConfig::OAuth2 { .. }) => Self::render_oauth2_panel(
                    oauth2,
                    active_input,
                    inputs,
                    field_bg,
                    border,
                    muted,
                    normal,
                    cx,
                    on_action,
                ),
                Some(other_auth) => Self::render_extended_auth_scheme(
                    other_auth,
                    active_input,
                    inputs,
                    field_bg,
                    border,
                    muted,
                    normal,
                    cx,
                    on_action,
                ),
            })
    }
}
