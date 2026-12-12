use super::AiAssistantAction;
use crate::app_state::AuraAppState;
use crate::services::{AiChatRole, AuraAgentAction};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

pub(super) fn render_chat_history<V: 'static>(
    state: &AuraAppState,
    cx: &mut Context<V>,
    on_action: impl Fn(&mut V, AiAssistantAction, &mut Window, &mut Context<V>) + 'static + Copy,
) -> impl IntoElement {
    let fg = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let radius = cx.theme().radius;
    let card_bg = cx.theme().sidebar;

    div()
        .id("ai-chat-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scrollbar()
        .p_3()
        .flex()
        .flex_col()
        .gap_2p5()
        .when(state.ai_chat_history.is_empty(), |el| {
            el.child(
                v_flex()
                    .gap_2()
                    .p_3()
                    .rounded(radius)
                    .bg(card_bg)
                    .border_1()
                    .border_color(border)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child("Ask Aura AI to build or modify your request"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Create or edit requests, headers, auth, assertions, JS scripts, .aura & env .toml files, mock rules, imports, or run Aura commands."),
                    ),
            )
        })
        .children(state.ai_chat_history.iter().enumerate().map(|(msg_idx, msg)| {
            let is_user = msg.role == AiChatRole::User;
            v_flex()
                .gap_1p5()
                .p_2p5()
                .rounded(radius)
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .child(
                    h_flex()
                        .justify_between()
                        .child(
                            Tag::secondary().xsmall().child(if is_user {
                                "You"
                            } else {
                                "Aura AI"
                            }),
                        )
                        .when(msg.actions.len() > 1, |el| {
                            el.child(
                                Button::new(ElementId::NamedInteger(
                                    "ai-apply-all".into(),
                                    msg_idx as u64,
                                ))
                                .label(format!("Apply All ({})", msg.actions.len()))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        AiAssistantAction::ApplyAllInMessage(msg_idx),
                                        window,
                                        cx,
                                    );
                                })),
                            )
                        }),
                )
                .when(!msg.tool_traces.is_empty(), |el| {
                    el.child(
                        v_flex()
                            .gap_1()
                            .p_1p5()
                            .rounded(radius)
                            .border_1()
                            .border_color(border)
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child(format!(
                                        "Inspected workspace ({} tool call{})",
                                        msg.tool_traces.len(),
                                        if msg.tool_traces.len() == 1 { "" } else { "s" }
                                    )),
                            )
                            .children(msg.tool_traces.iter().map(|t| {
                                let mark = if t.success { "✓" } else { "✗" };
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("{mark} {}: {}", t.tool, t.summary))
                            })),
                    )
                })
                .when(!msg.content.trim().is_empty(), |el| {
                    el.child(
                        div()
                            .text_xs()
                            .text_color(fg)
                            .child(msg.content.clone()),
                    )
                })
                .children(msg.actions.iter().enumerate().map(|(act_idx, act)| {
                    let action_clone = act.clone();
                    let btn_id = format!("ai-apply-{msg_idx}-{act_idx}");
                    v_flex()
                        .gap_1()
                        .p_2()
                        .rounded(radius)
                        .border_1()
                        .border_color(border)
                        .child(
                            h_flex()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg)
                                        .child(act.title()),
                                )
                                .child(
                                    Button::new(SharedString::from(btn_id))
                                        .label(match act {
                                            AuraAgentAction::RunCommand { .. } => "Run",
                                            a if a.requires_explicit_confirmation() => "Confirm",
                                            _ => "Apply",
                                        })
                                        .xsmall()
                                        .primary()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(
                                            move |this, _, window, cx| {
                                                on_action(
                                                    this,
                                                    AiAssistantAction::ApplyAction(
                                                        action_clone.clone(),
                                                    ),
                                                    window,
                                                    cx,
                                                );
                                            },
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(act.preview_snippet()),
                        )
                }))
        }))
}
