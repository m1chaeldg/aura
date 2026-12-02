use super::{ResponsePaneAction, ResponsePaneView};
use crate::services::{AggregationOp, ChartType, ResponseLanguage};
use crate::stores::{ResponseBodyMode, ResponseTab};
use crate::theme::{icon, status_tag_variant};
use aura_core::model::AuraResponse;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded};
use gpui_kit::component::input::{EditorState, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Selectable, Sizable};
use std::collections::HashSet;

impl ResponsePaneView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_active_response<V: 'static>(
        resp: &AuraResponse,
        in_flight_elapsed_ms: Option<u64>,
        active_tab: ResponseTab,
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
        surface: Hsla,
        muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let effective_tab = if active_tab == ResponseTab::Json {
            ResponseTab::Body
        } else {
            active_tab
        };
        let (passed_tests, total_tests) = Self::assertion_counts(&resp.assertions);
        let stream_total = resp.sse_events.len() + resp.stream_messages.len();
        let tabs = [
            (ResponseTab::Body, "Body".to_string()),
            (
                ResponseTab::Stream,
                if stream_total > 0 {
                    format!("Stream ({stream_total})")
                } else {
                    "Stream".to_string()
                },
            ),
            (
                ResponseTab::Headers,
                format!("Headers ({})", resp.headers.len()),
            ),
            (ResponseTab::Table, "Table".to_string()),
            (ResponseTab::Tree, "Tree".to_string()),
            (ResponseTab::Visualize, "Visualize".to_string()),
            (ResponseTab::Raw, "Raw".to_string()),
            (
                ResponseTab::Tests,
                if total_tests > 0 {
                    "Tests".to_string()
                } else {
                    "Tests (0/0)".to_string()
                },
            ),
            (
                ResponseTab::Console,
                format!("Console ({})", resp.console_logs.len()),
            ),
        ];

        let status_variant = status_tag_variant(resp.status);

        v_flex()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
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
                            .child(
                                Tag::new()
                                    .with_variant(status_variant)
                                    .small()
                                    .child(format!("{} {}", resp.status, resp.status_text)),
                            )
                            .child(
                                Tag::secondary().outline().small().child(
                                    h_flex()
                                        .gap_1()
                                        .child(icon(IconName::Clock).xsmall())
                                        .child(match in_flight_elapsed_ms {
                                            Some(ms) => Self::format_elapsed(ms),
                                            None => format!("{} ms", resp.duration_ms),
                                        }),
                                ),
                            )
                            .child(
                                Tag::secondary().outline().small().child(
                                    h_flex()
                                        .gap_1()
                                        .child(icon(IconName::Package).xsmall())
                                        .child(Self::format_size(resp.size_bytes)),
                                ),
                            )
                            .when(!resp.captured_cookies.is_empty(), |el| {
                                el.child(
                                    Tag::info()
                                        .small()
                                        .child(format!("Cookies +{}", resp.captured_cookies.len())),
                                )
                            })
                            .when(!resp.script_errors.is_empty(), |el| {
                                el.child(
                                    Tag::new().with_variant(TagVariant::Danger).small().child(
                                        h_flex()
                                            .gap_1()
                                            .child(icon(IconName::TriangleAlert).xsmall())
                                            .child(format!(
                                                "{} Script Error{}",
                                                resp.script_errors.len(),
                                                if resp.script_errors.len() == 1 {
                                                    ""
                                                } else {
                                                    "s"
                                                }
                                            )),
                                    ),
                                )
                            }),
                    )
                    .child(
                        Button::new("body-mode-toggle-btn")
                            .label(match body_mode {
                                ResponseBodyMode::Pretty => "Format: Pretty",
                                ResponseBodyMode::Compress => "Format: Compress",
                                ResponseBodyMode::Raw => "Format: Raw",
                            })
                            .dropdown_caret(true)
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_action(this, ResponsePaneAction::ToggleBodyMode, window, cx);
                            })),
                    ),
            )
            .when(!resp.script_errors.is_empty(), |el| {
                el.child(Self::render_script_errors_banner(&resp.script_errors, cx))
            })
            .when_some(resp.timing.as_ref(), |el, t| {
                el.child(Self::render_phase_timing_bar(t, border, surface, muted, cx))
            })
            .child(
                h_flex()
                    .px_3()
                    .py_1()
                    .bg(cx.theme().tab_bar)
                    .border_b_1()
                    .border_color(border)
                    .child({
                        let mut bar = TabBar::new("response-tabs");
                        for (tab, label) in tabs {
                            let is_active = tab == effective_tab;
                            let mut item =
                                Tab::new()
                                    .label(label)
                                    .selected(is_active)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            ResponsePaneAction::SelectTab(tab),
                                            window,
                                            cx,
                                        );
                                    }));
                            if tab == ResponseTab::Tests && total_tests > 0 {
                                let count_label = format!("{passed_tests}/{total_tests}");
                                let badge = if passed_tests == total_tests {
                                    Tag::success().xsmall().child(count_label)
                                } else {
                                    Tag::danger().xsmall().child(count_label)
                                };
                                item = item.suffix(badge);
                            }
                            bar = bar.child(item);
                        }
                        bar
                    }),
            )
            .child({
                let is_full_height_tab = matches!(
                    effective_tab,
                    ResponseTab::Body
                        | ResponseTab::Json
                        | ResponseTab::Raw
                        | ResponseTab::Tests
                        | ResponseTab::Console
                        | ResponseTab::Tree
                );
                let content = Self::render_tab_content(
                    resp,
                    effective_tab,
                    body_mode,
                    language_override,
                    is_lang_dropdown_open,
                    soft_wrap,
                    tree_collapsed,
                    table_search,
                    table_sort_col,
                    table_sort_asc,
                    bi_chart_type,
                    bi_agg_op,
                    bi_x_col,
                    bi_y_col,
                    bi_pivot_col,
                    body_editor,
                    raw_editor,
                    tests_editor,
                    console_editor,
                    table_search_input,
                    border,
                    muted,
                    cx,
                    on_action,
                );
                if is_full_height_tab {
                    div()
                        .id("response-panel-flex")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .overflow_hidden()
                        .p_4()
                        .child(content)
                        .into_any_element()
                } else {
                    div()
                        .id("response-panel-scroll")
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .p_4()
                        .overflow_y_scrollbar()
                        .child(content)
                        .into_any_element()
                }
            })
    }
}
