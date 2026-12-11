use super::AuraWorkspaceView;
use crate::theme::subtle_surface;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_mock_inspector(&self, cx: &mut Context<Self>) -> Div {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let hit_logs = self
            .state
            .mock
            .server_handle
            .as_ref()
            .map(|h| h.hit_logs())
            .unwrap_or_default();
        let selected_hit = self
            .state
            .mock
            .selected_hit_idx
            .and_then(|i| hit_logs.get(i));

        v_flex()
            .h(px(165.0))
            .min_h(px(120.0))
            .flex_shrink_0()
            .overflow_hidden()
            .p_2()
            .gap_1p5()
            .bg(subtle_surface(cx))
            .child(
                h_flex()
                    .flex_shrink_0()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(format!("Live Hit Inspector ({})", hit_logs.len())),
                    )
                    .child(
                        Button::new("mock-ws-clear-logs-btn")
                            .label("Clear")
                            .xsmall()
                            .ghost()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(h) = &this.state.mock.server_handle {
                                    h.clear_hit_logs();
                                }
                                this.state.mock.selected_hit_idx = None;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .gap_2()
                    .child(
                        v_flex()
                            .id("mock-hits-list")
                            .flex_1()
                            .h_full()
                            .min_h_0()
                            .min_w_0()
                            .overflow_y_scrollbar()
                            .gap_1()
                            .children(hit_logs.iter().enumerate().rev().map(|(idx, log)| {
                                let is_sel = self.state.mock.selected_hit_idx == Some(idx);
                                h_flex()
                                    .id(("mock-hit-row", idx))
                                    .w_full()
                                    .flex_shrink_0()
                                    .gap_2()
                                        .items_center()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded(px(4.0))
                                        .border_1()
                                        .border_color(if is_sel {
                                            cx.theme().primary
                                        } else {
                                            border
                                        })
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.state.mock.selected_hit_idx = Some(idx);
                                            cx.notify();
                                        }))
                                        .child(Tag::secondary().xsmall().child(log.method.clone()))
                                        .child(
                                            div()
                                                .flex_1()
                                                .text_xs()
                                                .text_color(fg)
                                                .truncate()
                                                .child(log.path.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(
                                                    log.matched_route
                                                        .clone()
                                                        .unwrap_or_else(|| "Unmatched".to_string()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(muted)
                                                .child(format!("{} ({}ms)", log.status, log.duration_ms)),
                                        )
                            })),
                    )
                    .when_some(selected_hit, |el, hit| {
                        el.child(
                            v_flex()
                                .id("mock-hit-detail")
                                .w(px(420.0))
                                .flex_shrink_0()
                                .h_full()
                                .min_h_0()
                                .overflow_y_scrollbar()
                                .p_1p5()
                                .rounded(px(4.0))
                                .border_1()
                                .border_color(border)
                                .gap_1()
                                .text_xs()
                                .text_color(muted)
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg)
                                        .child(format!(
                                            "{} {} → {}",
                                            hit.method, hit.path, hit.status
                                        )),
                                )
                                .when(!hit.request_body_preview.is_empty(), |d| {
                                    d.child(format!("Req: {}", hit.request_body_preview))
                                })
                                .when(!hit.response_body_preview.is_empty(), |d| {
                                    d.child(format!("Res: {}", hit.response_body_preview))
                                }),
                        )
                    }),
            )
    }
}
