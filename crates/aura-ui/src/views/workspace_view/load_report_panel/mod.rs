//! Live Time-Series Charts, Per-Endpoint Aggregate Report Table, and CSV/JSON/HTML Export UI.

use super::load_actions::LoadExportFormat;
use super::AuraWorkspaceView;
use crate::app_state::LoadResultsViewTab;
use crate::theme::subtle_surface;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_load_results_section(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let surface = subtle_surface(cx);
        let records: &[aura_engine::RunnerExecutionRecord] = match &self.state.load_report {
            Some(r) => &r.execution_log,
            None => &self.state.load_live_records,
        };
        let total_dur_ms = self
            .state
            .load_report
            .as_ref()
            .map(|r| r.total_duration_ms)
            .unwrap_or_else(|| records.iter().map(|r| r.elapsed_ms).max().unwrap_or(1));
        let has_data = !records.is_empty();
        let tab = self.state.load_results_tab;

        v_flex()
            .gap_2()
            .p_2()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .when_some(self.state.load_report.as_ref(), |el, r| {
                el.child(
                    h_flex()
                        .gap_1p5()
                        .flex_wrap()
                        .child(
                            Tag::info()
                                .small()
                                .child(format!("Total: {}", r.total_requests)),
                        )
                        .child(
                            Tag::success()
                                .small()
                                .child(format!("RPS: {:.1}/s", r.requests_per_second)),
                        )
                        .child(
                            Tag::secondary()
                                .small()
                                .child(format!("Peak VUs: {}", r.peak_vus)),
                        )
                        .child(if r.failed_requests == 0 {
                            Tag::success().small().child("Errors: 0.0%")
                        } else {
                            Tag::danger().small().child(format!(
                                "Errors: {} ({:.1}%)",
                                r.failed_requests, r.error_rate_percent
                            ))
                        })
                        .child(
                            Tag::secondary()
                                .small()
                                .child(format!("p50: {}ms", r.p50_latency_ms)),
                        )
                        .child(
                            Tag::secondary()
                                .small()
                                .child(format!("p95: {}ms", r.p95_latency_ms)),
                        )
                        .child(
                            Tag::secondary()
                                .small()
                                .child(format!("p99: {}ms", r.p99_latency_ms)),
                        )
                        .child(if r.sla_passed {
                            Tag::success().small().child("SLA PASSED")
                        } else {
                            Tag::danger().small().child("SLA FAILED")
                        }),
                )
            })
            // Listener Tabs & Export Actions
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        h_flex()
                            .gap_1()
                            .children(LoadResultsViewTab::ALL.into_iter().map(|t| {
                                let active = tab == t;
                                let b = Button::new(ElementId::Name(
                                    format!("load-rtab-{}", t.label()).into(),
                                ))
                                .label(t.label())
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.load_results_tab = t;
                                        cx.notify();
                                    },
                                ));
                                if active {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            })),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .child(
                                Button::new("load-exp-csv-btn")
                                    .label("CSV (.jtl)")
                                    .xsmall()
                                    .outline()
                                    .disabled(!has_data)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_export_load_report(LoadExportFormat::CsvJtl, cx);
                                    })),
                            )
                            .child(
                                Button::new("load-exp-json-btn")
                                    .label("JSON")
                                    .xsmall()
                                    .outline()
                                    .disabled(!has_data)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_export_load_report(LoadExportFormat::Json, cx);
                                    })),
                            )
                            .child(
                                Button::new("load-exp-html-btn")
                                    .label("HTML Report")
                                    .xsmall()
                                    .secondary()
                                    .disabled(!has_data)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_export_load_report(LoadExportFormat::Html, cx);
                                    })),
                            ),
                    ),
            )
            .child(match tab {
                LoadResultsViewTab::TimeSeriesCharts => {
                    self.render_time_series_charts(records, border, muted, fg, radius, cx)
                }
                LoadResultsViewTab::AggregateTable => self.render_aggregate_table(
                    records,
                    total_dur_ms,
                    border,
                    muted,
                    fg,
                    radius,
                    cx,
                ),
                LoadResultsViewTab::RawStream => {
                    self.render_raw_stream(records, border, muted, fg, radius, cx)
                }
            })
    }
}

mod charts;
mod tables;
