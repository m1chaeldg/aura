//! ResponsePane View: Status pills, metrics, tabs, tests, console logs, and custom viewers.

mod active_response;
mod body_panel;
mod diagnostics_panel;
mod formatters;
mod state_views;
mod stream_panel;
mod table_panel;
mod tree_panel;
mod visualize_panel;

use crate::services::{AggregationOp, ChartType, ResponseLanguage};
use crate::stores::{ResponseBodyMode, ResponseTab};
use crate::theme::subtle_surface;
use aura_core::model::AuraResponse;
use gpui::*;
use gpui_kit::component::input::{EditorState, InputState};
use gpui_kit::component::ActiveTheme as _;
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
}
