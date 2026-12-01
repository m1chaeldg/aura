//! ResponsePane View: Status pills, metrics, tabs, tests, console logs, and custom viewers.

mod body_panel;
mod diagnostics_panel;
mod stream_panel;
mod table_panel;
mod tree_panel;
mod visualize_panel;

use crate::services::{AggregationOp, ChartType, FormatService, ResponseLanguage};
use crate::stores::{ResponseBodyMode, ResponseTab};
use crate::theme::{icon, status_tag_variant, subtle_surface};
use aura_core::model::{AuraResponse, TestAssertion};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded};
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle};
use gpui_kit::component::input::{EditorState, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Selectable, Sizable};
use std::collections::HashSet;

/// Actions emitted by `ResponsePaneView`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponsePaneAction {
    SelectTab(ResponseTab),
    SetBodyMode(ResponseBodyMode),
    ToggleBodyMode,
    CycleLanguage(ResponseLanguage),
    ToggleLanguageDropdown,
    DismissLanguageDropdown,
    SetLanguage(ResponseLanguage),
    ToggleSoftWrap,
    CopyBody,
    CopyText { label: &'static str, text: String },
    ToggleTreeNode(String),
    ExpandAllTree,
    ToggleTableSort(usize),
    SetBiChartType(ChartType),
    CycleBiAggOp,
    CycleBiXCol(Vec<String>),
    CycleBiYCol(Vec<String>),
    CycleBiPivotCol(Vec<String>),
    ClearStream,
}

pub struct ResponsePaneView;

impl ResponsePaneView {
    pub fn format_body(body: &str, mode: ResponseBodyMode) -> String {
        let lang = FormatService::detect_language(body, None);
        FormatService::format_response_body(body, lang, mode)
    }

    pub fn assertion_counts(assertions: &[TestAssertion]) -> (usize, usize) {
        let total = assertions.len();
        let passed = assertions.iter().filter(|a| a.passed).count();
        (passed, total)
    }

    pub fn format_tests_text(resp: &AuraResponse) -> String {
        if resp.assertions.is_empty() {
            return "// No test assertions executed.".to_string();
        }
        let (passed, total) = Self::assertion_counts(&resp.assertions);
        let failed = total.saturating_sub(passed);
        let mut lines = vec![format!(
            "# Test Summary: {passed}/{total} passed, {failed} failed"
        )];
        for (idx, a) in resp.assertions.iter().enumerate() {
            let badge = if a.passed { "[PASS]" } else { "[FAIL]" };
            lines.push(format!(
                "{:>2}. {} {} ({} ms)",
                idx + 1,
                badge,
                a.name,
                a.duration_ms
            ));
            if !a.passed {
                if let Some(msg) = &a.message {
                    for mline in msg.lines() {
                        lines.push(format!("    Error: {mline}"));
                    }
                }
            }
        }
        lines.join("\n")
    }

    pub fn format_console_text(resp: &AuraResponse) -> String {
        if resp.console_logs.is_empty() {
            return "// No console output recorded.".to_string();
        }
        resp.console_logs
            .iter()
            .map(|log| {
                format!(
                    "[{}] [{:<5}] {}",
                    log.timestamp.format("%H:%M:%S%.3f"),
                    log.level.to_uppercase(),
                    log.message
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn status_color(status: u16, cx: &App) -> Hsla {
        crate::theme::status_color(status, cx)
    }

    pub fn format_size(bytes: usize) -> String {
        if bytes < 1024 {
            format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            format!("{:.2} KB", bytes as f64 / 1024.0)
        } else {
            format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
        }
    }

    pub fn format_elapsed(elapsed_ms: u64) -> String {
        if elapsed_ms < 60_000 {
            format!("{:.1} s", elapsed_ms as f64 / 1000.0)
        } else {
            let mins = elapsed_ms / 60_000;
            let secs = (elapsed_ms % 60_000) as f64 / 1000.0;
            format!("{mins}m {secs:04.1}s")
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render<V: 'static>(
        _split_ratio: f32,
        _is_horizontal: bool,
        response: Option<&AuraResponse>,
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
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        let border = cx.theme().border;
        let surface = subtle_surface(cx);
        let text_muted = cx.theme().muted_foreground;

        div()
            .flex()
            .flex_col()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .bg(cx.theme().background)
            .child(match (in_flight_elapsed_ms, response) {
                (Some(elapsed_ms), Some(resp)) if active_tab == ResponseTab::Stream => {
                    Self::render_active_response(
                        resp,
                        Some(elapsed_ms),
                        active_tab,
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
                        surface,
                        text_muted,
                        cx,
                        on_action,
                    )
                }
                (Some(elapsed_ms), _) => {
                    Self::render_in_flight_state(elapsed_ms, border, surface, text_muted, cx)
                }
                (None, None) => Self::render_empty_state(border, text_muted, cx),
                (None, Some(resp)) => Self::render_active_response(
                    resp,
                    None,
                    active_tab,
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
                    surface,
                    text_muted,
                    cx,
                    on_action,
                ),
            })
    }

    fn render_in_flight_state(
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

    fn render_empty_state(border: Hsla, text_muted: Hsla, cx: &App) -> Div {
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
                            .child("Status: --  Â·  Time: --ms  Â·  Size: --B"),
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
    fn render_active_response<V: 'static>(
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


    fn render_tab_content<V: 'static>(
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

#[cfg(test)]
mod tests {
    use super::ResponsePaneView;
    use aura_core::model::{AuraResponse, TestAssertion};

    #[test]
    fn format_elapsed_renders_seconds_and_minutes() {
        assert_eq!(ResponsePaneView::format_elapsed(0), "0.0 s");
        assert_eq!(ResponsePaneView::format_elapsed(350), "0.3 s");
        assert_eq!(ResponsePaneView::format_elapsed(1_240), "1.2 s");
        assert_eq!(ResponsePaneView::format_elapsed(65_400), "1m 05.4s");
    }

    #[test]
    fn format_size_formats_bytes_kb_and_mb() {
        assert_eq!(ResponsePaneView::format_size(512), "512 B");
        assert_eq!(ResponsePaneView::format_size(2048), "2.00 KB");
        assert_eq!(ResponsePaneView::format_size(2 * 1024 * 1024), "2.00 MB");
    }

    #[test]
    fn format_tests_text_handles_empty_and_mixed_assertions() {
        let mut resp = AuraResponse {
            status: 200,
            status_text: "OK".into(),
            duration_ms: 10,
            size_bytes: 0,
            headers: std::collections::HashMap::new(),
            body: String::new(),
            timestamp: chrono::Utc::now(),
            assertions: Vec::new(),
            console_logs: Vec::new(),
            script_errors: Vec::new(),
            sse_events: Vec::new(),
            stream_messages: Vec::new(),
            timing: None,
            captured_cookies: Vec::new(),
            next_request: None,
            stop_chain: false,
            exported_variables: std::collections::HashMap::new(),
        };
        assert_eq!(
            ResponsePaneView::format_tests_text(&resp),
            "// No test assertions executed."
        );
        resp.assertions = vec![
            TestAssertion {
                name: "status 200".into(),
                passed: true,
                message: None,
                duration_ms: 2,
            },
            TestAssertion {
                name: "body has id".into(),
                passed: false,
                message: Some("expected id\ngot null".into()),
                duration_ms: 5,
            },
        ];
        assert_eq!(ResponsePaneView::assertion_counts(&resp.assertions), (1, 2));
        let rendered = ResponsePaneView::format_tests_text(&resp);
        assert!(rendered.contains("1/2 passed, 1 failed"));
        assert!(rendered.contains("[PASS] status 200 (2 ms)"));
        assert!(rendered.contains("[FAIL] body has id (5 ms)"));
        assert!(rendered.contains("    Error: expected id"));
        assert!(rendered.contains("    Error: got null"));
    }
}
