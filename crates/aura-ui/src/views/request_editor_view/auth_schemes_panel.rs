use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::ActiveInputTarget;
use crate::input_registry::{InputKey, InputRegistry};
use aura_core::model::AuthConfig;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_extended_auth_scheme<V: 'static>(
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
        let mut root = v_flex().gap_3();
        let mut fields: Vec<(&'static str, String, usize, bool)> = Vec::new();

        match auth {
            AuthConfig::Digest {
                username,
                password,
                realm,
                nonce,
                qop,
                algorithm,
            } => {
                root = root.child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child("DIGEST AUTH (AUTO-NEGOTIATES 401 CHALLENGE)"),
                );
                fields.push(("Username", username.clone(), 0, false));
                fields.push(("Password", password.clone(), 1, true));
                fields.push((
                    "Realm (optional)",
                    realm.clone().unwrap_or_default(),
                    2,
                    false,
                ));
                fields.push((
                    "Nonce (optional)",
                    nonce.clone().unwrap_or_default(),
                    3,
                    false,
                ));
                fields.push(("QoP (optional)", qop.clone().unwrap_or_default(), 4, false));
                fields.push((
                    "Algorithm (MD5 / MD5-sess / SHA-256)",
                    algorithm.clone().unwrap_or_default(),
                    5,
                    false,
                ));
            }
            AuthConfig::Ntlm {
                username,
                password,
                domain,
                workstation,
            } => {
                root = root.child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child("NTLM / NTLMv2 CHALLENGE-RESPONSE"),
                );
                fields.push(("Username", username.clone(), 0, false));
                fields.push(("Password", password.clone(), 1, true));
                fields.push(("Domain", domain.clone(), 2, false));
                fields.push(("Workstation", workstation.clone(), 3, false));
            }
            AuthConfig::OAuth1 {
                consumer_key,
                consumer_secret,
                token,
                token_secret,
                signature_method,
                callback_url,
                realm,
                add_to_query,
            } => {
                let view_q = cx.entity().clone();
                let methods: [&'static str; 3] = ["HMAC-SHA1", "HMAC-SHA256", "PLAINTEXT"];
                root = root
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child("OAUTH 1.0"),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .flex_wrap()
                            .children(methods.into_iter().map(|m| {
                                let active = signature_method.eq_ignore_ascii_case(m);
                                let btn =
                                    Button::new(ElementId::Name(format!("oauth1-{m}").into()))
                                        .label(m)
                                        .xsmall()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::SetOAuth1SigMethod(m),
                                                window,
                                                cx,
                                            );
                                        }));
                                if active {
                                    btn.primary()
                                } else {
                                    btn.outline()
                                }
                            }))
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .items_center()
                                    .ml_2()
                                    .child(
                                        Switch::new("oauth1-query-switch")
                                            .checked(*add_to_query)
                                            .small()
                                            .on_change(move |_, window, app| {
                                                view_q.update(app, |this, cx| {
                                                    on_action(
                                                        this,
                                                        RequestEditorAction::ToggleOAuth1Query,
                                                        window,
                                                        cx,
                                                    );
                                                });
                                            }),
                                    )
                                    .child(
                                        div().text_xs().text_color(normal).child("Add to Query"),
                                    ),
                            ),
                    );
                fields.push(("Consumer Key", consumer_key.clone(), 0, false));
                fields.push(("Consumer Secret", consumer_secret.clone(), 1, true));
                fields.push(("Access Token", token.clone(), 2, false));
                fields.push(("Token Secret", token_secret.clone(), 3, true));
                fields.push((
                    "Callback URL",
                    callback_url.clone().unwrap_or_default(),
                    4,
                    false,
                ));
                fields.push(("Realm", realm.clone().unwrap_or_default(), 5, false));
            }
            AuthConfig::Hawk {
                id,
                key,
                algorithm,
                ext,
                app,
                dlg,
            } => {
                root =
                    root.child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child("HAWK AUTHENTICATION"),
                    )
                    .child(h_flex().gap_1p5().children(
                        ["sha256", "sha1"].into_iter().map(|alg| {
                            let active = algorithm.eq_ignore_ascii_case(alg);
                            let btn = Button::new(ElementId::Name(format!("hawk-{alg}").into()))
                                .label(alg)
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        RequestEditorAction::SetHawkAlgorithm(alg),
                                        window,
                                        cx,
                                    );
                                }));
                            if active {
                                btn.primary()
                            } else {
                                btn.outline()
                            }
                        }),
                    ));
                fields.push(("Hawk ID", id.clone(), 0, false));
                fields.push(("Hawk Key", key.clone(), 1, true));
                fields.push(("Ext (optional)", ext.clone().unwrap_or_default(), 2, false));
                fields.push(("App (optional)", app.clone().unwrap_or_default(), 3, false));
                fields.push(("Dlg (optional)", dlg.clone().unwrap_or_default(), 4, false));
            }
            AuthConfig::AkamaiEdgeGrid {
                client_token,
                client_secret,
                access_token,
                max_body,
            } => {
                root = root.child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted)
                        .child("AKAMAI EDGEGRID (EG1-HMAC-SHA256)"),
                );
                fields.push(("Client Token", client_token.clone(), 0, false));
                fields.push(("Client Secret", client_secret.clone(), 1, true));
                fields.push(("Access Token", access_token.clone(), 2, false));
                fields.push(("Max Body Size", max_body.to_string(), 3, false));
            }
            AuthConfig::Wsse {
                username,
                password,
                digest_password,
            } => {
                let view_w = cx.entity().clone();
                root = root
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child("WSSE USERNAMETOKEN"),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(
                                Switch::new("wsse-digest-switch")
                                    .checked(*digest_password)
                                    .small()
                                    .on_change(move |_, window, app| {
                                        view_w.update(app, |this, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::ToggleWsseDigest,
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
                                    .child("SHA-1 PasswordDigest (recommended)"),
                            ),
                    );
                fields.push(("Username", username.clone(), 0, false));
                fields.push(("Password", password.clone(), 1, true));
            }
            _ => {}
        }

        root.children(fields.into_iter().map(|(label, val, f_idx, is_masked)| {
            let is_f = matches!(
                active_input,
                Some(ActiveInputTarget::AuthSchemeField(i)) if *i == f_idx
            );
            v_flex()
                .gap_1()
                .child(div().text_xs().text_color(muted).child(label))
                .child(Self::render_inline_input(
                    ElementId::NamedInteger("input-auth-scheme-field".into(), f_idx as u64),
                    inputs.get_input(&InputKey::AuthSchemeField(f_idx)),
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
