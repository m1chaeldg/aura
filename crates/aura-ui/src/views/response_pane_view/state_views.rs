use super::{ResponsePaneAction, ResponsePaneView};
use crate::services::{AggregationOp, ChartType, ResponseLanguage};
use crate::stores::{ResponseBodyMode, ResponseTab};
use crate::theme::icon;
use aura_core::model::AuraResponse;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle};
use gpui_kit::component::input::{EditorState, InputState};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};
use std::collections::HashSet;

impl ResponsePaneView {
    pub(super) fn render_in_flight_state(
        elapsed_ms: u64,
        border: Hsla,
        surface: Hsla,
        text_muted: Hsla,
        cx: &App,
    ) -> Div {
        let elapsed_label = Self::format_elapsed(elapsed_ms);
        v_flex()
            .flex_1()
            .size_full()
            .child(
                h_flex()
                    .justify_between()
                    .px_3()
                    .py_2()
                    .bg(surface)
                    .border_b_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .gap_2()
                            .child(Tag::info().small().child("In Progress"))
                            .child(
                                Tag::secondary().outline().small().child(
                                    h_flex()
                                        .gap_1()
                                        .child(icon(IconName::Clock).xsmall())
                                        .child(elapsed_label.clone()),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(text_muted)
                            .child("Waiting for response..."),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .p_4()
                    .child(
                        Tag::info().outline().child(
                            h_flex()
                                .gap_1()
                                .child(icon(IconName::Clock).small())
                                .child(elapsed_label),
                        ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().foreground)
                            .child("Sending request..."),
                    )
                    .child(div().text_xs().text_color(text_muted).child(
                        "Request is ongoing. The response will be displayed once completed.",
                    )),
            )
    }

    pub(super) fn render_empty_state(border: Hsla, text_muted: Hsla, cx: &App) -> Div {
        v_flex()
            .flex_1()
            .p_4()
            .child(
                h_flex()
                    .justify_between()
                    .border_b_1()
                    .border_color(border)
                    .py_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(cx.theme().success)
                            .child("RESPONSE PANE"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(text_muted)
                            .child("Status: --  ·  Time: --ms  ·  Size: --B"),
                    ),
            )
            .child(
                Empty::new().header(
                    EmptyHeader::new()
                        .title(EmptyTitle::new().child("Ready to dispatch request"))
                        .description(EmptyDescription::new().child(
                            "Send a request with Send or Ctrl+Enter to inspect headers, body, and formatting.",
                        )),
                ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_tab_content<V: 'static>(
        resp: &AuraResponse,
        tab: ResponseTab,
        body_mode: ResponseBodyMode,
        language_override: Option<ResponseLanguage>,
        is_lang_dropdown_open: bool,
        soft_wrap: bool,
        tree_collapsed: &HashSet<String>,
        table_search: &str,
        table_sort_col: Option<usize>,
        table_sort_asc: bool,
        bi_chart_type: ChartType,
        bi_agg_op: AggregationOp,
        bi_x_col: Option<&str>,
        bi_y_col: Option<&str>,
        bi_pivot_col: Option<&str>,
        body_editor: Option<&Entity<EditorState>>,
        raw_editor: Option<&Entity<EditorState>>,
        tests_editor: Option<&Entity<EditorState>>,
        console_editor: Option<&Entity<EditorState>>,
        table_search_input: Option<&Entity<InputState>>,
        border: Hsla,
        muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        match tab {
            ResponseTab::Body | ResponseTab::Json => Self::render_body_tab(
                resp,
                body_mode,
                language_override,
                is_lang_dropdown_open,
                soft_wrap,
                body_editor,
                border,
                muted,
                cx,
                on_action,
            ),
            ResponseTab::Raw => {
                Self::render_raw_tab(resp, raw_editor, border, muted, cx.theme().foreground)
            }
            ResponseTab::Table => Self::render_table_panel(
                resp,
                table_search,
                table_sort_col,
                table_sort_asc,
                table_search_input,
                border,
                muted,
                cx,
                on_action,
            ),
            ResponseTab::Tree => {
                Self::render_tree_panel(resp, tree_collapsed, border, muted, cx, on_action)
            }
            ResponseTab::Headers => Self::render_headers_tab(resp, border, muted, cx),
            ResponseTab::Tests => {
                Self::render_tests_tab(resp, tests_editor, border, muted, cx, on_action)
            }
            ResponseTab::Console => {
                Self::render_console_tab(resp, console_editor, border, muted, cx, on_action)
            }
            ResponseTab::Visualize => Self::render_visualize_panel(
                resp,
                bi_chart_type,
                bi_agg_op,
                bi_x_col,
                bi_y_col,
                bi_pivot_col,
                border,
                muted,
                cx,
                on_action,
            ),
            ResponseTab::Stream => Self::render_stream_panel(resp, border, muted, cx, on_action),
        }
    }
}
