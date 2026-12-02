mod tests_tab;

use super::{ResponsePaneAction, ResponsePaneView};
use crate::theme::{icon, subtle_surface};
use aura_core::model::AuraResponse;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::SelectableText;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::input::EditorState;
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl ResponsePaneView {
    pub(super) fn render_phase_timing_bar(
        t: &aura_core::model::RequestTimingBreakdown,
        border: Hsla,
        surface: Hsla,
        muted: Hsla,
        cx: &App,
    ) -> Div {
        let total = t.total_ms.max(1) as f32;
        let colors = [
            cx.theme().info,
            cx.theme().primary,
            cx.theme().warning,
            cx.theme().success,
            cx.theme().cyan,
        ];
        let phases = t.phases();

        v_flex()
            .gap_1p5()
            .px_3()
            .py_1p5()
            .bg(surface.opacity(0.6))
            .border_b_1()
            .border_color(border)
            .child(
                h_flex()
                    .w_full()
                    .h(px(4.0))
                    .rounded_full()
                    .overflow_hidden()
                    .bg(cx.theme().secondary)
                    .children(
                        phases
                            .iter()
                            .zip(colors.iter())
                            .filter(|((_, ms), _)| *ms > 0)
                            .map(|((_, ms), color)| {
                                let frac = (*ms as f32 / total).clamp(0.03, 1.0);
                                div().h_full().flex_grow(frac).bg(*color)
                            }),
                    ),
            )
            .child(
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .children(phases.into_iter().zip(colors).map(|((name, ms), color)| {
                        h_flex()
                            .gap_1()
                            .items_center()
                            .child(div().size(px(6.0)).rounded_full().bg(color))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("{name}: {ms}ms")),
                            )
                    })),
            )
    }

    pub(super) fn render_script_errors_banner(
        errors: &[aura_core::model::ScriptError],
        cx: &App,
    ) -> Div {
        let danger = cx.theme().danger;
        let radius = cx.theme().radius;
        v_flex()
            .gap_1p5()
            .px_3()
            .py_2()
            .bg(danger.opacity(0.14))
            .border_b_1()
            .border_color(danger)
            .children(errors.iter().enumerate().map(|(idx, err)| {
                v_flex()
                    .gap_1()
                    .child(
                        Tag::new().with_variant(TagVariant::Danger).xsmall().child(
                            h_flex()
                                .gap_1()
                                .child(icon(IconName::TriangleAlert).xsmall())
                                .child(format!("{} Error", err.stage)),
                        ),
                    )
                    .child(
                        div()
                            .p_2()
                            .rounded(radius)
                            .bg(cx.theme().background)
                            .border_1()
                            .border_color(danger.opacity(0.6))
                            .font_family("monospace")
                            .text_xs()
                            .text_color(danger)
                            .child(SelectableText::new(
                                ElementId::NamedInteger("resp-script-err".into(), idx as u64),
                                err.message.clone(),
                            )),
                    )
            }))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_headers_tab(
        resp: &AuraResponse,
        border: Hsla,
        muted: Hsla,
        cx: &App,
    ) -> Div {
        let mut header_entries: Vec<_> = resp.headers.iter().collect();
        header_entries.sort_by_key(|(k, _)| (*k).clone());
        let row_bg = subtle_surface(cx);
        let key_color = cx.theme().blue;
        let fg_color = cx.theme().foreground;
        let radius = cx.theme().radius;

        v_flex()
            .gap_2()
            .min_w_0()
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(format!("RESPONSE HEADERS ({})", header_entries.len())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Case-insensitive RFC 7230 headers"),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .min_w_0()
                    .children(header_entries.into_iter().enumerate().map(|(idx, (k, v))| {
                        h_flex()
                            .items_start()
                            .justify_between()
                            .p_2()
                            .rounded(radius)
                            .bg(row_bg)
                            .border_1()
                            .border_color(border)
                            .text_xs()
                            .min_w_0()
                            .child(
                                div()
                                    .flex()
                                    .items_start()
                                    .gap_2()
                                    .min_w_0()
                                    .flex_1()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(key_color)
                                            .flex_shrink_0()
                                            .child(SelectableText::new(
                                                ElementId::NamedInteger(
                                                    "resp-hdr-k".into(),
                                                    idx as u64,
                                                ),
                                                format!("{}:", k),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .font_family("monospace")
                                            .text_color(fg_color)
                                            .min_w_0()
                                            .flex_1()
                                            .whitespace_normal()
                                            .child(SelectableText::new(
                                                ElementId::NamedInteger(
                                                    "resp-hdr-v".into(),
                                                    idx as u64,
                                                ),
                                                v.clone(),
                                            )),
                                    ),
                            )
                    })),
            )
    }

    pub(super) fn render_console_tab<V: 'static>(
        resp: &AuraResponse,
        console_editor: Option<&Entity<EditorState>>,
        border: Hsla,
        muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let total = resp.console_logs.len();
        let warn_count = resp
            .console_logs
            .iter()
            .filter(|l| l.level.eq_ignore_ascii_case("WARN"))
            .count();
        let err_count = resp
            .console_logs
            .iter()
            .filter(|l| l.level.eq_ignore_ascii_case("ERROR"))
            .count();
        let formatted_text = Self::format_console_text(resp);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .min_w_0()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child(format!("CONSOLE OUTPUT ({total})")),
                            )
                            .when(warn_count > 0, |el| {
                                el.child(
                                    Tag::new()
                                        .with_variant(TagVariant::Warning)
                                        .xsmall()
                                        .child(format!("{warn_count} Warn")),
                                )
                            })
                            .when(err_count > 0, |el| {
                                el.child(
                                    Tag::new()
                                        .with_variant(TagVariant::Danger)
                                        .xsmall()
                                        .child(format!("{err_count} Error")),
                                )
                            }),
                    )
                    .when(total > 0, |el| {
                        let copy_text = formatted_text.clone();
                        el.child(
                            Button::new("resp-copy-console-btn")
                                .label("Copy All")
                                .xsmall()
                                .secondary()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        ResponsePaneAction::CopyText {
                                            label: "Console Logs",
                                            text: copy_text.clone(),
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        )
                    }),
            )
            .child(if resp.console_logs.is_empty() {
                Empty::new()
                    .header(
                        EmptyHeader::new().description(
                            EmptyDescription::new().child("No console output recorded."),
                        ),
                    )
                    .into_any_element()
            } else if let Some(ed) = console_editor {
                Self::render_readonly_editor_box(ed, border)
            } else {
                div()
                    .p_2()
                    .font_family("monospace")
                    .text_xs()
                    .text_color(cx.theme().foreground)
                    .child(formatted_text)
                    .into_any_element()
            })
    }
}
