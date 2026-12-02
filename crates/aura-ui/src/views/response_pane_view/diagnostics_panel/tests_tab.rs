use crate::theme::{icon, subtle_surface};
use crate::views::response_pane_view::{ResponsePaneAction, ResponsePaneView};
use aura_core::model::AuraResponse;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::input::EditorState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl ResponsePaneView {
    pub(in crate::views::response_pane_view) fn render_tests_tab<V: 'static>(
        resp: &AuraResponse,
        _tests_editor: Option<&Entity<EditorState>>,
        border: Hsla,
        muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let (passed, total) = Self::assertion_counts(&resp.assertions);
        let failed = total.saturating_sub(passed);
        let formatted_text = Self::format_tests_text(resp);
        let pass_color = cx.theme().success;
        let fail_color = cx.theme().danger;
        let surface = subtle_surface(cx);
        let radius = cx.theme().radius;

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child(format!("TEST RESULTS ({passed}/{total})")),
                            )
                            .when(total > 0, |el| {
                                el.child(
                                    Tag::new().with_variant(TagVariant::Success).xsmall().child(
                                        h_flex()
                                            .gap_1()
                                            .child(icon(IconName::Check).size(px(11.0)))
                                            .child(format!("{passed} Passed")),
                                    ),
                                )
                                .when(failed > 0, |el| {
                                    el.child(
                                        Tag::new().with_variant(TagVariant::Danger).xsmall().child(
                                            h_flex()
                                                .gap_1()
                                                .child(icon(IconName::X).size(px(11.0)))
                                                .child(format!("{failed} Failed")),
                                        ),
                                    )
                                })
                            }),
                    )
                    .when(total > 0, |el| {
                        let copy_text = formatted_text.clone();
                        el.child(
                            Button::new("resp-copy-tests-btn")
                                .label("Copy All")
                                .xsmall()
                                .secondary()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        ResponsePaneAction::CopyText {
                                            label: "Test Results",
                                            text: copy_text.clone(),
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        )
                    }),
            )
            .child(if resp.assertions.is_empty() {
                Empty::new()
                    .header(
                        EmptyHeader::new().description(
                            EmptyDescription::new().child("No test assertions executed."),
                        ),
                    )
                    .into_any_element()
            } else {
                v_flex()
                    .id("response-tests-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .gap_1p5()
                    .p_2()
                    .rounded(radius)
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .children(resp.assertions.iter().enumerate().map(|(idx, assertion)| {
                        let accent = if assertion.passed {
                            pass_color
                        } else {
                            fail_color
                        };
                        let row_bg = accent.opacity(0.08);
                        let row_border = accent.opacity(0.32);
                        let status_icon = if assertion.passed {
                            IconName::Check
                        } else {
                            IconName::X
                        };
                        let badge = if assertion.passed {
                            Tag::success().xsmall().child("PASS")
                        } else {
                            Tag::danger().xsmall().child("FAIL")
                        };

                        v_flex()
                            .id(ElementId::NamedInteger("resp-test-row".into(), idx as u64))
                            .gap_1()
                            .px_2p5()
                            .py_1p5()
                            .rounded(radius)
                            .bg(row_bg)
                            .border_1()
                            .border_color(row_border)
                            .child(
                                h_flex()
                                    .justify_between()
                                    .gap_2()
                                    .min_w_0()
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .min_w_0()
                                            .flex_1()
                                            .child(
                                                div()
                                                    .text_color(accent)
                                                    .flex_shrink_0()
                                                    .child(icon(status_icon).size(px(13.0))),
                                            )
                                            .child(badge)
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(cx.theme().foreground)
                                                    .truncate()
                                                    .child(assertion.name.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_family("monospace")
                                            .text_color(muted)
                                            .flex_shrink_0()
                                            .child(format!("{} ms", assertion.duration_ms)),
                                    ),
                            )
                            .when(!assertion.passed, |el| {
                                el.when_some(assertion.message.as_ref(), |el, msg| {
                                    el.child(
                                        div()
                                            .pl(px(21.0))
                                            .font_family("monospace")
                                            .text_xs()
                                            .text_color(fail_color)
                                            .child(msg.clone()),
                                    )
                                })
                            })
                    }))
                    .into_any_element()
            })
    }
}
