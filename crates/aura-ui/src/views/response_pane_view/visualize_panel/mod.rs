//! Visualize (BI) panel for `ResponsePaneView`: KPI cards, Group-By builder, and Bar/Line/Donut charts.

mod charts;
mod pivot_table;

use super::{ResponsePaneAction, ResponsePaneView};
use crate::services::{AggregationOp, ChartType, ResponseBiService, ResponseDataService};
use crate::theme::subtle_surface;
use aura_core::model::AuraResponse;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::{v_flex, ActiveTheme as _, Sizable};

impl ResponsePaneView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_visualize_panel<V: 'static>(
        resp: &AuraResponse,
        chart_type: ChartType,
        agg_op: AggregationOp,
        x_col_pref: Option<&str>,
        y_col_pref: Option<&str>,
        pivot_col_pref: Option<&str>,
        border: Hsla,
        muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let dataset = match ResponseDataService::extract_table_dataset(&resp.body) {
            Ok(ds) if !ds.columns.is_empty() && !ds.rows.is_empty() => ds,
            Ok(_) => {
                return div().child(Empty::new().header(EmptyHeader::new().description(
                    EmptyDescription::new().child("JSON array is empty — no data to visualize."),
                )));
            }
            Err(err) => {
                return div().child(Empty::new().header(EmptyHeader::new().description(
                    EmptyDescription::new().child(format!(
                        "Visualize BI requires JSON array/object data ({err})."
                    )),
                )));
            }
        };

        let summary = ResponseBiService::summarize_dataset(&dataset);
        let x_col = x_col_pref
            .filter(|c| dataset.columns.iter().any(|dc| dc == c))
            .map(str::to_string)
            .or_else(|| summary.categorical_columns.first().cloned())
            .or_else(|| dataset.columns.first().cloned())
            .unwrap_or_default();

        let y_col = y_col_pref
            .filter(|c| summary.numeric_columns.iter().any(|nc| nc == c))
            .map(str::to_string)
            .or_else(|| summary.numeric_columns.first().cloned());

        let effective_op = if y_col.is_none() {
            AggregationOp::Count
        } else {
            agg_op
        };

        let points =
            ResponseBiService::aggregate_series(&dataset, &x_col, y_col.as_deref(), effective_op);

        let y_summary = y_col
            .as_deref()
            .and_then(|yc| summary.columns.iter().find(|c| c.name == yc));

        let chart_btn = |id: &'static str, label: &'static str, target: ChartType| {
            let btn = Button::new(id)
                .label(label)
                .xsmall()
                .rounded(ButtonRounded::Small)
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_action(this, ResponsePaneAction::SetBiChartType(target), window, cx);
                }));
            if chart_type == target {
                btn.primary()
            } else {
                btn.secondary()
            }
        };

        let cols_for_x = dataset.columns.clone();
        let cols_for_pivot = dataset.columns.clone();
        let num_cols_for_y = summary.numeric_columns.clone();
        let pivot_col = pivot_col_pref
            .filter(|c| dataset.columns.iter().any(|dc| dc == c))
            .map(str::to_string)
            .or_else(|| dataset.columns.iter().find(|c| *c != &x_col).cloned())
            .unwrap_or_else(|| x_col.clone());

        let pivot_data = if chart_type == ChartType::Pivot {
            Some(ResponseBiService::compute_pivot_table(
                &dataset,
                &x_col,
                &pivot_col,
                y_col.as_deref(),
                effective_op,
            ))
        } else {
            None
        };

        div()
            .flex()
            .flex_col()
            .gap_3()
            .min_w_0()
            // Controls Bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(chart_btn("bi-chart-bar", "Bar", ChartType::Bar))
                            .child(chart_btn("bi-chart-line", "Line", ChartType::Line))
                            .child(chart_btn("bi-chart-donut", "Donut", ChartType::Donut))
                            .child(chart_btn("bi-chart-pivot", "Pivot", ChartType::Pivot)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .flex_wrap()
                            .child(
                                Button::new("bi-x-col-btn")
                                    .label(if chart_type == ChartType::Pivot {
                                        format!("Row: {x_col}")
                                    } else {
                                        format!("Group: {x_col}")
                                    })
                                    .xsmall()
                                    .secondary()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            ResponsePaneAction::CycleBiXCol(cols_for_x.clone()),
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .when(chart_type == ChartType::Pivot, |el| {
                                el.child(
                                    Button::new("bi-pivot-col-btn")
                                        .label(format!("Col: {pivot_col}"))
                                        .xsmall()
                                        .secondary()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            on_action(
                                                this,
                                                ResponsePaneAction::CycleBiPivotCol(
                                                    cols_for_pivot.clone(),
                                                ),
                                                window,
                                                cx,
                                            );
                                        })),
                                )
                            })
                            .child(
                                Button::new("bi-y-col-btn")
                                    .label(format!(
                                        "Metric: {}",
                                        y_col.as_deref().unwrap_or("None")
                                    ))
                                    .xsmall()
                                    .secondary()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            ResponsePaneAction::CycleBiYCol(num_cols_for_y.clone()),
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                Button::new("bi-agg-op-btn")
                                    .label(format!("Agg: {}", effective_op.label()))
                                    .xsmall()
                                    .primary()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            ResponsePaneAction::CycleBiAggOp,
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            )
            // KPI Summary Cards
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .child(Self::kpi_card(
                        "ROWS",
                        format!("{}", summary.row_count),
                        &summary.source_path,
                        border,
                        muted,
                        cx,
                    ))
                    .child(Self::kpi_card(
                        "COLUMNS",
                        format!("{}", summary.column_count),
                        &format!(
                            "{} num / {} cat",
                            summary.numeric_columns.len(),
                            summary.categorical_columns.len()
                        ),
                        border,
                        muted,
                        cx,
                    ))
                    .child(Self::kpi_card(
                        "GROUPS",
                        format!("{}", points.len()),
                        &format!("by {x_col}"),
                        border,
                        muted,
                        cx,
                    ))
                    .child(Self::kpi_card(
                        "METRIC SUM / AVG",
                        y_summary
                            .and_then(|s| s.sum)
                            .map(format_num)
                            .unwrap_or_else(|| "--".to_string()),
                        &y_summary
                            .and_then(|s| s.avg)
                            .map(|a| format!("avg {}", format_num(a)))
                            .unwrap_or_else(|| "no numeric col".to_string()),
                        border,
                        muted,
                        cx,
                    )),
            )
            // Chart Surface
            .child(
                div()
                    .p_3()
                    .rounded(cx.theme().radius)
                    .bg(subtle_surface(cx))
                    .border_1()
                    .border_color(border)
                    .child(match chart_type {
                        ChartType::Bar => Self::render_bar_chart(&points, muted, cx),
                        ChartType::Line => Self::render_line_chart(&points, border, muted, cx),
                        ChartType::Donut => Self::render_donut_chart(&points, muted, cx),
                        ChartType::Pivot => match pivot_data.as_ref() {
                            Some(pivot) => Self::render_pivot_table(pivot, border, muted, cx),
                            None => div()
                                .text_xs()
                                .text_color(muted)
                                .child("No pivot data available."),
                        },
                    }),
            )
    }

    fn kpi_card(title: &str, value: String, sub: &str, border: Hsla, muted: Hsla, cx: &App) -> Div {
        v_flex()
            .flex_1()
            .min_w(px(120.0))
            .p_2p5()
            .rounded(cx.theme().radius)
            .bg(subtle_surface(cx))
            .border_1()
            .border_color(border)
            .gap_0p5()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(title.to_string()),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(cx.theme().foreground)
                    .child(value),
            )
            .child(div().text_xs().text_color(muted).child(sub.to_string()))
    }
}

pub(super) fn format_num(v: f64) -> String {
    if (v.fract()).abs() < 1e-6 {
        format!("{:.0}", v)
    } else {
        format!("{:.2}", v)
    }
}
