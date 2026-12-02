use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::ActiveInputTarget;
use crate::input_registry::{InputKey, InputRegistry};
use crate::theme::subtle_surface;
use aura_core::model::AuthConfig;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_bearer_auth_panel(
        token: &str,
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        field_bg: Hsla,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &App,
    ) -> Div {
        let surface = subtle_surface(cx);
        let primary_color = cx.theme().primary;
        let radius = cx.theme().radius;
        let is_token_focused = matches!(active_input, Some(ActiveInputTarget::AuthBearerToken));
        let is_jwt = token.split('.').count() == 3;
        let decoded = if is_jwt {
            aura_core::security::inspect_jwt(token).ok()
        } else {
            None
        };

        v_flex()
            .gap_3()
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child("BEARER TOKEN / JWT"),
                    )
                    .child(Self::render_inline_input(
                        "input-bearer-token",
                        inputs.get_input(&InputKey::AuthBearerToken),
                        token,
                        is_token_focused,
                        false,
                        field_bg,
                        border,
                        normal,
                    )),
            )
            .when_some(decoded, |el, jwt| {
                el.child(
                    v_flex()
                        .p_3()
                        .rounded(radius)
                        .bg(surface)
                        .border_1()
                        .border_color(primary_color)
                        .gap_2()
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(primary_color)
                                                .child("JWT INSPECTOR"),
                                        )
                                        .child(
                                            Tag::secondary()
                                                .xsmall()
                                                .child(format!("alg: {}", jwt.algorithm)),
                                        ),
                                )
                                .child(if jwt.is_expired {
                                    Tag::danger().xsmall().child("EXPIRED")
                                } else {
                                    Tag::success().xsmall().child("VALID")
                                }),
                        )
                        .when_some(jwt.subject, |el, sub| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("Subject (sub): {sub}")),
                            )
                        })
                        .when_some(jwt.issuer, |el, iss| {
                            el.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("Issuer (iss): {iss}")),
                            )
                        })
                        .child(
                            div()
                                .p_2()
                                .rounded(radius)
                                .bg(field_bg)
                                .font_family("monospace")
                                .text_xs()
                                .text_color(normal)
                                .child(
                                    serde_json::to_string_pretty(&jwt.payload).unwrap_or_default(),
                                ),
                        ),
                )
            })
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_aws_sigv4_panel<V: 'static>(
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
        let AuthConfig::AwsSigV4 {
            use_profile,
            profile,
            credentials_path,
            access_key,
            secret_key,
            region,
            service,
            session_token,
        } = auth
        else {
            return v_flex();
        };

        let use_prof = *use_profile;
        let fields: Vec<(&str, &str, usize)> = if use_prof {
            vec![
                ("AWS Profile (defaults to 'default')", profile.as_str(), 5),
                (
                    "Credentials File Path (defaults to ~/.aws/credentials)",
                    credentials_path.as_deref().unwrap_or(""),
                    6,
                ),
                ("Region (or from ~/.aws/config)", region.as_str(), 2),
                ("Service", service.as_str(), 3),
            ]
        } else {
            vec![
                ("Access Key", access_key.as_str(), 0),
                ("Secret Key", secret_key.as_str(), 1),
                ("Region", region.as_str(), 2),
                ("Service", service.as_str(), 3),
                ("Session Token", session_token.as_deref().unwrap_or(""), 4),
            ]
        };

        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child("AWS SIGNATURE V4"),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new("aws-mode-profile")
                                    .label("AWS Profile")
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .when(use_prof, |b| b.primary())
                                    .when(!use_prof, |b| b.outline())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::ToggleAwsUseProfile(true),
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                Button::new("aws-mode-manual")
                                    .label("Manual Keys")
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .when(!use_prof, |b| b.primary())
                                    .when(use_prof, |b| b.outline())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::ToggleAwsUseProfile(false),
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            )
            .children(fields.into_iter().map(|(label, val, f_idx)| {
                let is_f =
                    matches!(active_input, Some(ActiveInputTarget::AuthAwsField(i)) if *i == f_idx);
                v_flex()
                    .gap_1()
                    .child(div().text_xs().text_color(muted).child(label))
                    .child(Self::render_inline_input(
                        ElementId::NamedInteger("input-aws-field".into(), f_idx as u64),
                        inputs.get_input(&InputKey::AuthAwsField(f_idx)),
                        val,
                        is_f,
                        f_idx == 1,
                        field_bg,
                        border,
                        normal,
                    ))
            }))
    }
}
