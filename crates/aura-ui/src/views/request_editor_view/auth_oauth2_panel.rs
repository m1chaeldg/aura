use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::ActiveInputTarget;
use crate::input_registry::{InputKey, InputRegistry};
use aura_core::model::AuthConfig;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_oauth2_panel<V: 'static>(
        auth: &AuthConfig,
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        field_bg: Hsla,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let AuthConfig::OAuth2 {
            grant_type,
            access_token,
            token_url,
            client_id,
            client_secret,
            auth_url,
            redirect_uri,
            scope,
            username,
            password,
            expires_at,
            use_pkce,
            auto_refresh,
            ..
        } = auth
        else {
            return v_flex();
        };

        let grants: [(&'static str, &'static str); 4] = [
            ("authorization_code", "Auth Code"),
            ("client_credentials", "Client Credentials"),
            ("password", "Password"),
            ("implicit", "Implicit"),
        ];

        let mut fields: Vec<(&'static str, String, usize, bool)> = vec![
            ("Access Token", access_token.clone(), 0, true),
            ("Grant Type", grant_type.clone(), 1, false),
            ("Token URL", token_url.clone().unwrap_or_default(), 2, false),
            ("Client ID", client_id.clone().unwrap_or_default(), 3, false),
            (
                "Client Secret",
                client_secret.clone().unwrap_or_default(),
                4,
                true,
            ),
        ];

        let gt_lower = grant_type.trim().to_ascii_lowercase();
        if gt_lower == "authorization_code" || gt_lower == "implicit" || gt_lower.is_empty() {
            fields.push((
                "Authorize URL",
                auth_url.clone().unwrap_or_default(),
                5,
                false,
            ));
            fields.push((
                "Redirect Callback URI",
                redirect_uri.clone().unwrap_or_default(),
                6,
                false,
            ));
        }
        fields.push(("Scope", scope.clone().unwrap_or_default(), 7, false));
        if gt_lower == "password" {
            fields.push(("Username", username.clone().unwrap_or_default(), 8, false));
            fields.push(("Password", password.clone().unwrap_or_default(), 9, true));
        }

        let now = chrono::Utc::now().timestamp();
        let expiry_tag = expires_at.map(|exp| {
            if exp <= now {
                Tag::danger().small().child("Token Expired")
            } else {
                let mins = ((exp - now) / 60).max(1);
                Tag::success()
                    .small()
                    .child(format!("Valid ({mins}m left)"))
            }
        });

        let view_pkce = cx.entity().clone();
        let view_refresh = cx.entity().clone();

        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child("OAUTH 2.0"),
                            )
                            .when_some(expiry_tag, |el, tag| el.child(tag)),
                    )
                    .child(
                        Button::new("oauth2-get-token-btn")
                            .label("Get New Access Token")
                            .xsmall()
                            .primary()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(this, RequestEditorAction::StartOAuth2Flow, window, cx);
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .flex_wrap()
                    .children(grants.into_iter().map(|(gt, label)| {
                        let active = grant_type.eq_ignore_ascii_case(gt);
                        let btn = Button::new(ElementId::Name(format!("oauth-gt-{gt}").into()))
                            .label(label)
                            .xsmall()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(
                                    this,
                                    RequestEditorAction::SetOAuth2GrantType(gt),
                                    window,
                                    cx,
                                );
                            }));
                        if active {
                            btn.primary()
                        } else {
                            btn.outline()
                        }
                    })),
            )
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(
                                Switch::new("oauth2-pkce-switch")
                                    .checked(*use_pkce)
                                    .small()
                                    .on_change(move |_, window, app| {
                                        view_pkce.update(app, |this, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::ToggleOAuth2Pkce,
                                                window,
                                                cx,
                                            );
                                        });
                                    }),
                            )
                            .child(div().text_xs().text_color(normal).child("Use PKCE (S256)")),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(
                                Switch::new("oauth2-refresh-switch")
                                    .checked(*auto_refresh)
                                    .small()
                                    .on_change(move |_, window, app| {
                                        view_refresh.update(app, |this, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::ToggleOAuth2AutoRefresh,
                                                window,
                                                cx,
                                            );
                                        });
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(normal)
                                    .child("Auto-Refresh on Expiration"),
                            ),
                    ),
            )
            .children(fields.into_iter().map(|(label, val, f_idx, is_masked)| {
                let is_f = matches!(
                    active_input,
                    Some(ActiveInputTarget::AuthOAuth2Field(i)) if *i == f_idx
                );
                v_flex()
                    .gap_1()
                    .child(div().text_xs().text_color(muted).child(label))
                    .child(Self::render_inline_input(
                        ElementId::NamedInteger("input-oauth-field".into(), f_idx as u64),
                        inputs.get_input(&InputKey::AuthOAuth2Field(f_idx)),
                        &val,
                        is_f,
                        is_masked,
                        field_bg,
                        border,
                        normal,
                    ))
            }))
    }
}
