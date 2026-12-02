use super::format_num;
use crate::services::response_bi_service::PivotTable;
use crate::views::response_pane_view::ResponsePaneView;
use gpui::*;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _};

impl ResponsePaneView {
    pub(super) fn render_pivot_table(
        pivot: &PivotTable,
        border: Hsla,
        muted: Hsla,
        cx: &App,
    ) -> Div {
        if pivot.rows.is_empty() || pivot.col_headers.is_empty() {
            return div().text_xs().text_color(muted).child("No data to pivot.");
        }

        let head_bg = cx.theme().list_head;
        let list_bg = cx.theme().background;
        let even_bg = cx.theme().list_even;
        let fg = cx.theme().foreground;
        let primary = cx.theme().primary;
        let total_color = cx.theme().warning;
        let grand_total_color = cx.theme().success;

        v_flex()
            .gap_1()
            .overflow_x_hidden()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(format!(
                        "PIVOT: {} × {} ({} rows × {} cols)",
                        pivot.row_field,
                        pivot.col_field,
                        pivot.rows.len(),
                        pivot.col_headers.len()
                    )),
            )
            .child(
                h_flex()
                    .bg(head_bg)
                    .border_1()
                    .border_color(border)
                    .rounded_t_sm()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        div()
                            .w(px(130.0))
                            .flex_shrink_0()
                            .px_2()
                            .py_1()
                            .text_color(primary)
                            .child(format!("{} \\ {}", pivot.row_field, pivot.col_field)),
                    )
                    .children(pivot.col_headers.iter().map(|ch| {
                        div()
                            .flex_1()
                            .min_w(px(72.0))
                            .px_2()
                            .py_1()
                            .text_color(fg)
                            .truncate()
                            .child(ch.clone())
                    }))
                    .child(
                        div()
                            .w(px(80.0))
                            .flex_shrink_0()
                            .px_2()
                            .py_1()
                            .text_color(total_color)
                            .child("Total"),
                    ),
            )
            .children(
                pivot
                    .rows
                    .iter()
                    .enumerate()
                    .map(|(r_idx, (r_label, vals, r_tot))| {
                        let row_bg = if r_idx % 2 == 0 { list_bg } else { even_bg };
                        h_flex()
                            .bg(row_bg)
                            .border_x_1()
                            .border_b_1()
                            .border_color(border)
                            .text_xs()
                            .child(
                                div()
                                    .w(px(130.0))
                                    .flex_shrink_0()
                                    .px_2()
                                    .py_1()
                                    .text_color(fg)
                                    .truncate()
                                    .child(r_label.clone()),
                            )
                            .children(vals.iter().map(|cell| {
                                div()
                                    .flex_1()
                                    .min_w(px(72.0))
                                    .px_2()
                                    .py_1()
                                    .font_family("monospace")
                                    .text_color(if cell.is_some() { fg } else { muted })
                                    .child(cell.map(format_num).unwrap_or_else(|| "—".to_string()))
                            }))
                            .child(
                                div()
                                    .w(px(80.0))
                                    .flex_shrink_0()
                                    .px_2()
                                    .py_1()
                                    .font_family("monospace")
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(total_color)
                                    .child(format_num(*r_tot)),
                            )
                    }),
            )
            .child(
                h_flex()
                    .bg(head_bg)
                    .border_x_1()
                    .border_b_1()
                    .border_color(border)
                    .rounded_b_sm()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(
                        div()
                            .w(px(130.0))
                            .flex_shrink_0()
                            .px_2()
                            .py_1()
                            .text_color(total_color)
                            .child("Total"),
                    )
                    .children(pivot.col_totals.iter().map(|ct| {
                        div()
                            .flex_1()
                            .min_w(px(72.0))
                            .px_2()
                            .py_1()
                            .font_family("monospace")
                            .text_color(total_color)
                            .child(format_num(*ct))
                    }))
                    .child(
                        div()
                            .w(px(80.0))
                            .flex_shrink_0()
                            .px_2()
                            .py_1()
                            .font_family("monospace")
                            .text_color(grand_total_color)
                            .child(format_num(pivot.grand_total)),
                    ),
            )
    }
}
