use super::super::AuraWorkspaceView;
use aura_engine::compute_aggregate_report;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_aggregate_table(
        &self,
        records: &[aura_engine::RunnerExecutionRecord],
        total_dur_ms: u64,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        cx: &Context<Self>,
    ) -> AnyElement {
        let rows = compute_aggregate_report(records, total_dur_ms);

        v_flex()
            .id("load-agg-scroll")
            .h(px(145.0))
            .overflow_y_scroll()
            .p_1p5()
            .gap_1()
            .rounded(radius)
            .bg(cx.theme().background)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .gap_1()
                    .px_1()
                    .pb_1()
                    .border_b_1()
                    .border_color(border)
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(div().flex_1().child("Endpoint"))
                    .child(div().w(px(46.0)).child("N"))
                    .child(div().w(px(52.0)).child("Avg"))
                    .child(div().w(px(46.0)).child("Med"))
                    .child(div().w(px(46.0)).child("p90"))
                    .child(div().w(px(46.0)).child("p95"))
                    .child(div().w(px(46.0)).child("p99"))
                    .child(div().w(px(44.0)).child("Min"))
                    .child(div().w(px(46.0)).child("Max"))
                    .child(div().w(px(48.0)).child("Err%"))
                    .child(div().w(px(52.0)).child("RPS"))
                    .child(div().w(px(56.0)).child("KB/s")),
            )
            .when(rows.is_empty(), |el| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .p_2()
                        .child("No endpoint metrics recorded yet."),
                )
            })
            .children(rows.into_iter().map(|r| {
                h_flex()
                    .gap_1()
                    .px_1()
                    .py_0p5()
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .child(format!("{} {}", r.method, r.request_name)),
                    )
                    .child(div().w(px(46.0)).child(r.samples.to_string()))
                    .child(div().w(px(52.0)).child(format!("{:.1}", r.avg_ms)))
                    .child(div().w(px(46.0)).child(r.median_ms.to_string()))
                    .child(div().w(px(46.0)).child(r.p90_ms.to_string()))
                    .child(div().w(px(46.0)).child(r.p95_ms.to_string()))
                    .child(div().w(px(46.0)).child(r.p99_ms.to_string()))
                    .child(div().w(px(44.0)).child(r.min_ms.to_string()))
                    .child(div().w(px(46.0)).child(r.max_ms.to_string()))
                    .child(div().w(px(48.0)).child(format!("{:.1}%", r.error_percent)))
                    .child(div().w(px(52.0)).child(format!("{:.1}", r.rps)))
                    .child(div().w(px(56.0)).child(format!("{:.1}", r.kb_per_sec)))
            }))
            .into_any_element()
    }

    pub(super) fn render_raw_stream(
        &self,
        records: &[aura_engine::RunnerExecutionRecord],
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        cx: &Context<Self>,
    ) -> AnyElement {
        let recent: Vec<_> = records.iter().rev().take(35).cloned().collect();

        v_flex()
            .id("load-live-feed")
            .h(px(145.0))
            .overflow_y_scroll()
            .gap_1()
            .p_1p5()
            .rounded(radius)
            .bg(cx.theme().background)
            .border_1()
            .border_color(border)
            .when(recent.is_empty(), |box_el| {
                box_el.child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("No raw samples captured yet."),
                )
            })
            .children(recent.into_iter().map(|rec| {
                let status_tag = match rec.status {
                    200..=299 => Tag::success(),
                    300..=399 => Tag::info(),
                    400..=499 => Tag::warning(),
                    _ => Tag::danger(),
                };
                h_flex()
                    .justify_between()
                    .gap_2()
                    .text_xs()
                    .px_1p5()
                    .py_0p5()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .flex_1()
                            .overflow_hidden()
                            .child(status_tag.xsmall().child(rec.status.to_string()))
                            .child(Tag::secondary().xsmall().child(rec.method))
                            .child(div().text_color(fg).truncate().child(rec.request_name)),
                    )
                    .child(div().text_color(muted).child(format!(
                        "{} ms • {} B • {} VUs • @{:.2}s",
                        rec.latency_ms,
                        rec.size_bytes,
                        rec.active_vus,
                        rec.elapsed_ms as f64 / 1000.0
                    )))
            }))
            .into_any_element()
    }
}
