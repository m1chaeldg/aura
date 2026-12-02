use super::super::AuraWorkspaceView;
use crate::app_state::LoadChartMetric;
use aura_engine::compute_time_series;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_time_series_charts(
        &self,
        records: &[aura_engine::RunnerExecutionRecord],
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let metric = self.state.load_chart_metric;
        let buckets = compute_time_series(records, None);
        let chart_h = 92.0_f32;

        let max_val: f64 = buckets
            .iter()
            .map(|b| match metric {
                LoadChartMetric::Rps => b.rps,
                LoadChartMetric::ActiveVus => b.active_vus as f64,
                LoadChartMetric::LatencyPercentiles => b.p99_ms as f64,
                LoadChartMetric::ErrorRate => b.error_rate_percent,
            })
            .fold(0.0_f64, f64::max)
            .max(1.0);

        let bar_color = match metric {
            LoadChartMetric::Rps => cx.theme().blue,
            LoadChartMetric::ActiveVus => cx.theme().cyan,
            LoadChartMetric::LatencyPercentiles => cx.theme().yellow,
            LoadChartMetric::ErrorRate => cx.theme().red,
        };
        let green = cx.theme().green;
        let yellow = cx.theme().yellow;
        let red = cx.theme().red;

        v_flex()
            .gap_1p5()
            .p_2()
            .rounded(radius)
            .bg(cx.theme().background)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        h_flex()
                            .gap_1()
                            .children(LoadChartMetric::ALL.into_iter().map(|m| {
                                let active = metric == m;
                                let b = Button::new(ElementId::Name(format!("load-metric-{}", m.label()).into()))
                                    .label(m.label())
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.load_chart_metric = m;
                                        cx.notify();
                                    }));
                                if active { b.primary() } else { b.ghost() }
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("Peak: {:.1}", max_val)),
                    ),
            )
            .when(buckets.is_empty(), |el| {
                el.child(
                    div()
                        .h(px(chart_h))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(muted)
                        .child("Start a load test to see live RPS, Active VUs, p50/p95/p99, and Error Rate charts."),
                )
            })
            .when(!buckets.is_empty(), |el| {
                el.child(
                    div()
                        .flex()
                        .items_end()
                        .gap_1()
                        .h(px(chart_h + 16.0))
                        .pt_2()
                        .children(buckets.iter().take(20).map(|b| {
                            let val_label = match metric {
                                LoadChartMetric::Rps => format!("{:.0}", b.rps),
                                LoadChartMetric::ActiveVus => format!("{}", b.active_vus),
                                LoadChartMetric::LatencyPercentiles => format!("{}", b.p95_ms),
                                LoadChartMetric::ErrorRate => format!("{:.0}%", b.error_rate_percent),
                            };
                            let bars = if metric == LoadChartMetric::LatencyPercentiles {
                                let h50 = ((b.p50_ms as f64 / max_val) * chart_h as f64).max(2.0) as f32;
                                let h95 = ((b.p95_ms as f64 / max_val) * chart_h as f64).max(2.0) as f32;
                                let h99 = ((b.p99_ms as f64 / max_val) * chart_h as f64).max(2.0) as f32;
                                h_flex()
                                    .gap_0p5()
                                    .items_end()
                                    .justify_center()
                                    .w_full()
                                    .child(div().w(px(5.0)).h(px(h50)).rounded_t_sm().bg(green))
                                    .child(div().w(px(5.0)).h(px(h95)).rounded_t_sm().bg(yellow))
                                    .child(div().w(px(5.0)).h(px(h99)).rounded_t_sm().bg(red))
                            } else {
                                let raw = match metric {
                                    LoadChartMetric::Rps => b.rps,
                                    LoadChartMetric::ActiveVus => b.active_vus as f64,
                                    LoadChartMetric::ErrorRate => b.error_rate_percent,
                                    LoadChartMetric::LatencyPercentiles => 0.0,
                                };
                                let bh = ((raw / max_val) * chart_h as f64).max(2.0) as f32;
                                h_flex()
                                    .justify_center()
                                    .w_full()
                                    .child(div().w(px(14.0)).h(px(bh)).rounded_t_sm().bg(bar_color))
                            };

                            v_flex()
                                .flex_1()
                                .min_w(px(20.0))
                                .items_center()
                                .justify_end()
                                .gap_0p5()
                                .child(div().text_xs().text_color(fg).child(val_label))
                                .child(bars)
                        })),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .children(buckets.iter().take(20).map(|b| {
                            div()
                                .flex_1()
                                .min_w(px(20.0))
                                .text_xs()
                                .text_color(muted)
                                .truncate()
                                .child(b.bucket_label.clone())
                        })),
                )
            })
            .into_any_element()
    }
}
