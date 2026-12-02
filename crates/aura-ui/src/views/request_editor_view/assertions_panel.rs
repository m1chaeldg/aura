use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::ActiveInputTarget;
use crate::input_registry::{InputKey, InputRegistry};
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_declarative_assertions_section<V: 'static>(
        rules: &[aura_core::assertions::DeclarativeAssertion],
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        use aura_core::assertions::AssertOperator;

        let row_active_bg = cx.theme().secondary.opacity(0.35);
        let row_disabled_bg = cx.theme().muted.opacity(0.2);
        let focus_border = cx.theme().primary;
        let field_bg = cx.theme().background;
        let radius = cx.theme().radius;

        v_flex()
            .gap_2()
            .p_2()
            .rounded(radius)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .flex_wrap()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child("NO-CODE ASSERTIONS ([assert])"),
                            )
                            .child(Self::render_assert_preset_chip(
                                "Status 200",
                                "res.status",
                                AssertOperator::Eq,
                                "200",
                                cx,
                                on_action,
                            ))
                            .child(Self::render_assert_preset_chip(
                                "body.id isNumber",
                                "res.body.id",
                                AssertOperator::IsNumber,
                                "",
                                cx,
                                on_action,
                            ))
                            .child(Self::render_assert_preset_chip(
                                "Time < 500ms",
                                "res.duration_ms",
                                AssertOperator::Lt,
                                "500",
                                cx,
                                on_action,
                            )),
                    )
                    .child(
                        Button::new("btn-add-assert")
                            .icon(icon(IconName::Plus))
                            .label("Add Rule")
                            .xsmall()
                            .secondary()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(this, RequestEditorAction::AddAssertion, window, cx);
                            })),
                    ),
            )
            .when(rules.is_empty(), |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("No declarative assertions yet. Add a rule or click a preset (e.g. res.status == 200, res.body.id isNumber)."),
                )
            })
            .children(rules.iter().enumerate().map(|(idx, rule)| {
                let enabled = rule.enabled;
                let expr = rule.expression.clone();
                let expected = rule.expected.clone();
                let op_label = rule.operator.symbol();
                let is_unary = rule.operator.is_unary();
                let is_expr_focused =
                    matches!(active_input, Some(ActiveInputTarget::AssertExpr(i)) if *i == idx);
                let is_exp_focused =
                    matches!(active_input, Some(ActiveInputTarget::AssertExpected(i)) if *i == idx);
                let view_entity = cx.entity().clone();

                h_flex()
                    .id(ElementId::NamedInteger("assert-row".into(), idx as u64))
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(radius)
                    .bg(if enabled {
                        row_active_bg
                    } else {
                        row_disabled_bg
                    })
                    .border_1()
                    .border_color(if is_expr_focused || is_exp_focused {
                        focus_border
                    } else {
                        border
                    })
                    .child(
                        Checkbox::new(ElementId::NamedInteger("toggle-assert".into(), idx as u64))
                            .checked(enabled)
                            .small()
                            .on_click(move |_, window, app| {
                                view_entity.update(app, |this, cx| {
                                    on_action(
                                        this,
                                        RequestEditorAction::ToggleAssertion(idx),
                                        window,
                                        cx,
                                    );
                                });
                            }),
                    )
                    .child(Self::render_inline_input(
                        ElementId::NamedInteger("edit-assert-expr".into(), idx as u64),
                        inputs.get_input(&InputKey::AssertExpr(idx)),
                        &expr,
                        is_expr_focused,
                        false,
                        field_bg,
                        border,
                        if enabled { normal } else { muted },
                    ))
                    .child(
                        Button::new(ElementId::NamedInteger("cycle-assert-op".into(), idx as u64))
                            .label(op_label)
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .tooltip("Click to cycle assertion operator")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(
                                    this,
                                    RequestEditorAction::CycleAssertionOperator(idx),
                                    window,
                                    cx,
                                );
                            })),
                    )
                    .when(!is_unary, |el| {
                        el.child(Self::render_inline_input(
                            ElementId::NamedInteger("edit-assert-expected".into(), idx as u64),
                            inputs.get_input(&InputKey::AssertExpected(idx)),
                            &expected,
                            is_exp_focused,
                            false,
                            field_bg,
                            border,
                            if enabled { normal } else { muted },
                        ))
                    })
                    .child(
                        Button::new(ElementId::NamedInteger("del-assert-btn".into(), idx as u64))
                            .icon(icon(IconName::X))
                            .xsmall()
                            .ghost()
                            .tooltip("Remove assertion rule")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(
                                    this,
                                    RequestEditorAction::RemoveAssertion(idx),
                                    window,
                                    cx,
                                );
                            })),
                    )
            }))
    }

    fn render_assert_preset_chip<V: 'static>(
        label: &'static str,
        expr: &'static str,
        op: aura_core::assertions::AssertOperator,
        expected: &'static str,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        Button::new(ElementId::Name(format!("assert-preset-{label}").into()))
            .label(label)
            .xsmall()
            .outline()
            .rounded(ButtonRounded::Small)
            .on_click(cx.listener(move |this, _, window, cx| {
                on_action(
                    this,
                    RequestEditorAction::AddPresetAssertion(expr, op, expected),
                    window,
                    cx,
                );
            }))
    }
}
