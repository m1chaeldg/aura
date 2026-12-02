use crate::app_state::AuraAppState;
use aura_engine::LogLevel;
use gpui::*;
use gpui_kit::base::SelectableText;
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::separator::Separator;
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::Sizable;

pub(super) fn render_text_body(
    state: &AuraAppState,
    filtered_logs: &[aura_engine::LogEntry],
    log_textarea: Option<&Entity<TextareaState>>,
    surface_tile_3: Hsla,
    text_color: Hsla,
) -> AnyElement {
    if filtered_logs.is_empty() {
        return div()
            .flex()
            .flex_col()
            .flex_1()
            .bg(surface_tile_3)
            .child(Empty::new().header(
                EmptyHeader::new().description(
                    EmptyDescription::new().child("No log entries matching criteria."),
                ),
            ))
            .into_any_element();
    }

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .p_3()
        .bg(surface_tile_3)
        .child(if let Some(ta) = log_textarea {
            Textarea::new(ta)
                .readonly(true)
                .size_full()
                .font_family("monospace")
                .text_xs()
                .into_any_element()
        } else {
            div()
                .p_2()
                .font_family("monospace")
                .text_xs()
                .text_color(text_color)
                .child(state.format_filtered_logs_text())
                .into_any_element()
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_table_body(
    filtered_logs: &[aura_engine::LogEntry],
    surface_tile_2: Hsla,
    surface_tile_3: Hsla,
    accent_blue: Hsla,
    text_color: Hsla,
    text_muted: Hsla,
    border_color: Hsla,
    row_hover: Hsla,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .min_w_0()
        // Log Entries Table Header
        .child(
            div()
                .flex()
                .items_center()
                .gap_3()
                .w_full()
                .flex_shrink_0()
                .px_3()
                .py_1()
                .bg(surface_tile_2)
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_muted)
                .child(div().w(px(76.0)).flex_shrink_0().child("Timestamp"))
                .child(div().w(px(54.0)).flex_shrink_0().child("Level"))
                .child(div().w(px(88.0)).flex_shrink_0().child("Subsystem"))
                .child(div().flex_1().min_w_0().child("Message")),
        )
        .child(Separator::horizontal())
        // Log Entries List
        .child(
            div()
                .id("log-entries-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scroll()
                .bg(surface_tile_3)
                .children(if filtered_logs.is_empty() {
                    vec![Empty::new()
                        .header(EmptyHeader::new().description(
                            EmptyDescription::new().child("No log entries matching criteria."),
                        ))
                        .into_any_element()]
                } else {
                    filtered_logs
                        .iter()
                        .rev()
                        .take(200)
                        .enumerate()
                        .map(|(idx, entry)| {
                            let tag_variant = match entry.level {
                                LogLevel::TRACE => TagVariant::Secondary,
                                LogLevel::DEBUG => TagVariant::Secondary,
                                LogLevel::INFO => TagVariant::Primary,
                                LogLevel::WARN => TagVariant::Warning,
                                LogLevel::ERROR => TagVariant::Danger,
                            };
                            let time_str = entry.timestamp.format("%H:%M:%S%.3f").to_string();
                            let msg = entry.message.trim_end().to_string();

                            div()
                                .flex()
                                .items_start()
                                .gap_3()
                                .w_full()
                                .flex_shrink_0()
                                .px_3()
                                .py_1()
                                .border_b_1()
                                .border_color(border_color)
                                .hover(move |s| s.bg(row_hover))
                                .text_xs()
                                .child(
                                    div()
                                        .w(px(76.0))
                                        .flex_shrink_0()
                                        .font_family("monospace")
                                        .text_color(text_muted)
                                        .child(time_str),
                                )
                                .child(
                                    div()
                                        .w(px(54.0))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .child(
                                            Tag::new()
                                                .with_variant(tag_variant)
                                                .xsmall()
                                                .child(entry.level.as_str()),
                                        ),
                                )
                                .child(
                                    div()
                                        .w(px(88.0))
                                        .flex_shrink_0()
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .text_color(accent_blue)
                                        .child(entry.subsystem.clone()),
                                )
                                .child(div().flex_1().min_w_0().text_color(text_color).child(
                                    SelectableText::new(
                                        ElementId::NamedInteger("log-entry-msg".into(), idx as u64),
                                        msg,
                                    ),
                                ))
                                .into_any_element()
                        })
                        .collect()
                }),
        )
        .into_any_element()
}
