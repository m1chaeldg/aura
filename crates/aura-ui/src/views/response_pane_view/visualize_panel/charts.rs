use super::format_num;
use crate::services::ChartSeriesPoint;
use crate::views::response_pane_view::ResponsePaneView;
use gpui::*;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _};

fn chart_palette(cx: &App) -> [Hsla; 6] {
    [
        cx.theme().blue,
        cx.theme().green,
        cx.theme().yellow,
        cx.theme().magenta,
        cx.theme().cyan,
        cx.theme().red,
    ]
}

impl ResponsePaneView {
    pub(super) fn render_bar_chart(points: &[ChartSeriesPoint], muted: Hsla, cx: &App) -> Div {
        let max_val = points
            .iter()
            .map(|p| p.value.abs())
            .fold(0.0_f64, f64::max)
            .max(1e-9);
        let palette = chart_palette(cx);
        let fg = cx.theme().foreground;
        let track_bg = cx.theme().background;
        let radius = cx.theme().radius;

        v_flex()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child("BAR BREAKDOWN"),
            )
            .children(points.iter().take(20).enumerate().map(|(idx, pt)| {
                let ratio = (pt.value.abs() / max_val).clamp(0.02, 1.0) as f32;
                let color = palette[idx % palette.len()];
                h_flex()
                    .gap_2()
                    .text_xs()
                    .child(
                        div()
                            .w(px(110.0))
                            .text_color(fg)
                            .truncate()
                            .child(pt.label.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h(px(14.0))
                            .rounded(radius)
                            .bg(track_bg)
                            .overflow_hidden()
                            .child(div().h_full().w(relative(ratio)).bg(color).rounded(radius)),
                    )
                    .child(
                        div()
                            .w(px(95.0))
                            .font_family("monospace")
                            .text_color(fg)
                            .text_right()
                            .child(format!("{} ({:.1}%)", format_num(pt.value), pt.share_pct)),
                    )
            }))
    }

    pub(super) fn render_line_chart(
        points: &[ChartSeriesPoint],
        border: Hsla,
        muted: Hsla,
        cx: &App,
    ) -> Div {
        let max_val = points
            .iter()
            .map(|p| p.value)
            .fold(f64::NEG_INFINITY, f64::max);
        let min_val = points.iter().map(|p| p.value).fold(f64::INFINITY, f64::min);
        let span = (max_val - min_val).abs().max(1e-9);
        let chart_h = 150.0_f32;
        let dot_color = cx.theme().blue;
        let stem_color = cx.theme().primary;

        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .text_xs()
                    .text_color(muted)
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("SERIES TREND"),
                    )
                    .child(div().child(format!(
                        "Min: {}  ·  Max: {}",
                        format_num(min_val),
                        format_num(max_val)
                    ))),
            )
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_1p5()
                    .h(px(chart_h + 24.0))
                    .pt_2()
                    .border_b_1()
                    .border_color(border)
                    .children(points.iter().take(24).map(|pt| {
                        let norm = if (max_val - min_val).abs() < 1e-9 {
                            0.6_f32
                        } else {
                            ((pt.value - min_val) / span).clamp(0.08, 1.0) as f32
                        };
                        let col_h = norm * chart_h;
                        div()
                            .flex_1()
                            .min_w(px(16.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_end()
                            .gap_1()
                            .child(div().w(px(8.0)).h(px(8.0)).rounded_full().bg(dot_color))
                            .child(div().w(px(2.0)).h(px(col_h)).bg(stem_color))
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .children(points.iter().take(24).map(|pt| {
                        div()
                            .flex_1()
                            .min_w(px(16.0))
                            .text_xs()
                            .text_color(muted)
                            .truncate()
                            .child(pt.label.clone())
                    })),
            )
    }

    pub(super) fn render_donut_chart(points: &[ChartSeriesPoint], muted: Hsla, cx: &App) -> Div {
        let palette = chart_palette(cx);
        let fg = cx.theme().foreground;
        let track_bg = cx.theme().background;
        let radius = cx.theme().radius;

        v_flex()
            .gap_3()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child("PROPORTIONAL SHARE"),
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .h(px(22.0))
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(track_bg)
                    .children(points.iter().take(12).enumerate().map(|(idx, pt)| {
                        let ratio = (pt.share_pct / 100.0).clamp(0.01, 1.0) as f32;
                        let color = palette[idx % palette.len()];
                        div().h_full().w(relative(ratio)).bg(color)
                    })),
            )
            .child(
                v_flex()
                    .gap_1()
                    .children(points.iter().take(12).enumerate().map(|(idx, pt)| {
                        let color = palette[idx % palette.len()];
                        h_flex()
                            .justify_between()
                            .text_xs()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(div().w(px(10.0)).h(px(10.0)).rounded_sm().bg(color))
                                    .child(div().text_color(fg).child(pt.label.clone())),
                            )
                            .child(div().font_family("monospace").text_color(fg).child(format!(
                                "{} ({:.1}%)",
                                format_num(pt.value),
                                pt.share_pct
                            )))
                    })),
            )
    }
}
