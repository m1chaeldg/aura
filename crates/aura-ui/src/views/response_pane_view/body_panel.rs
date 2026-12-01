use super::{ResponsePaneAction, ResponsePaneView};
use crate::services::{FormatService, ResponseLanguage};
use crate::stores::ResponseBodyMode;
use crate::theme::icon;
use aura_core::model::AuraResponse;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable, ThemeStyled as _};

impl ResponsePaneView {
    pub(super) fn render_readonly_editor_box(ed: &Entity<EditorState>, border: Hsla) -> AnyElement {
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .rounded_md()
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .child(Editor::new(ed).readonly(true).size_full())
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_body_tab<V: 'static>(
        resp: &AuraResponse,
        body_mode: ResponseBodyMode,
        language_override: Option<ResponseLanguage>,
        is_lang_dropdown_open: bool,
        soft_wrap: bool,
        body_editor: Option<&Entity<EditorState>>,
        border: Hsla,
        muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, ResponsePaneAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let content_type = resp
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            .map(|(_, v)| v.as_str());
        let detected_lang = FormatService::detect_language(&resp.body, content_type);
        let effective_lang = language_override.unwrap_or(detected_lang);
        let formatted = FormatService::format_response_body(&resp.body, effective_lang, body_mode);

        let mode_btn = |id: &'static str, label: &'static str, target: ResponseBodyMode| {
            let btn = Button::new(id)
                .label(label)
                .xsmall()
                .rounded(ButtonRounded::Small)
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_action(this, ResponsePaneAction::SetBodyMode(target), window, cx);
                }));
            if body_mode == target {
                btn.primary()
            } else {
                btn.secondary()
            }
        };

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
                    .flex_wrap()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(mode_btn(
                                "resp-mode-pretty",
                                "Pretty",
                                ResponseBodyMode::Pretty,
                            ))
                            .child(mode_btn(
                                "resp-mode-compress",
                                "Compress",
                                ResponseBodyMode::Compress,
                            ))
                            .child(mode_btn("resp-mode-raw", "Raw", ResponseBodyMode::Raw))
                            .child({
                                const ALL_LANGS: [ResponseLanguage; 4] = [
                                    ResponseLanguage::Json,
                                    ResponseLanguage::Xml,
                                    ResponseLanguage::Html,
                                    ResponseLanguage::Text,
                                ];
                                div()
                                    .relative()
                                    .child(
                                        Button::new("resp-lang-dropdown-btn")
                                            .label(format!("Lang: {}", effective_lang.label()))
                                            .dropdown_caret(true)
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                on_action(
                                                    this,
                                                    ResponsePaneAction::ToggleLanguageDropdown,
                                                    window,
                                                    cx,
                                                );
                                            })),
                                    )
                                    .when(is_lang_dropdown_open, |el| {
                                        let primary = cx.theme().primary;
                                        let popover_fg = cx.theme().popover_foreground;
                                        let radius = cx.theme().radius;
                                        let menu = div()
                                            .id("resp-lang-dropdown-menu")
                                            .popover_style(cx)
                                            .absolute()
                                            .top_full()
                                            .left_0()
                                            .mt_1()
                                            .w(px(126.0))
                                            .p_1()
                                            .flex()
                                            .flex_col()
                                            .gap_0p5()
                                            .on_mouse_down_out(cx.listener(
                                                move |this, _, window, cx| {
                                                    on_action(
                                                        this,
                                                        ResponsePaneAction::DismissLanguageDropdown,
                                                        window,
                                                        cx,
                                                    );
                                                },
                                            ))
                                            .children(ALL_LANGS.iter().enumerate().map(
                                                |(idx, &lang)| {
                                                    let is_selected = lang == effective_lang;
                                                    ListItem::new(ElementId::NamedInteger(
                                                        "resp-lang-opt".into(),
                                                        idx as u64,
                                                    ))
                                                    .selected(is_selected)
                                                    .px_2()
                                                    .py_1()
                                                    .rounded(radius)
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            on_action(
                                                                this,
                                                                ResponsePaneAction::SetLanguage(
                                                                    lang,
                                                                ),
                                                                window,
                                                                cx,
                                                            );
                                                        },
                                                    ))
                                                    .child(
                                                        h_flex()
                                                            .justify_between()
                                                            .w_full()
                                                            .text_xs()
                                                            .child(
                                                                div()
                                                                    .text_color(if is_selected {
                                                                        popover_fg
                                                                    } else {
                                                                        muted
                                                                    })
                                                                    .child(lang.label()),
                                                            )
                                                            .when(is_selected, |el| {
                                                                el.child(
                                                                    icon(IconName::Check)
                                                                        .xsmall()
                                                                        .text_color(primary),
                                                                )
                                                            }),
                                                    )
                                                },
                                            ));
                                        el.child(deferred(menu).with_priority(1))
                                    })
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("{} chars", formatted.len())),
                            )
                            .child({
                                let wrap_btn = Button::new("resp-soft-wrap-btn")
                                    .label(if soft_wrap { "Wrap: On" } else { "Wrap: Off" })
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            ResponsePaneAction::ToggleSoftWrap,
                                            window,
                                            cx,
                                        );
                                    }));
                                if soft_wrap {
                                    wrap_btn.primary()
                                } else {
                                    wrap_btn.secondary()
                                }
                            })
                            .child(
                                Button::new("resp-copy-body-btn")
                                    .label("Copy")
                                    .xsmall()
                                    .secondary()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(this, ResponsePaneAction::CopyBody, window, cx);
                                    })),
                            ),
                    ),
            )
            .child(if formatted.is_empty() {
                div()
                    .p_2()
                    .text_xs()
                    .text_color(muted)
                    .child("// Response body is empty")
                    .into_any_element()
            } else if let Some(ed) = body_editor {
                Self::render_readonly_editor_box(ed, border)
            } else {
                div()
                    .p_2()
                    .font_family("monospace")
                    .text_xs()
                    .text_color(cx.theme().foreground)
                    .child(formatted)
                    .into_any_element()
            })
    }

    pub(super) fn render_raw_tab(
        resp: &AuraResponse,
        raw_editor: Option<&Entity<EditorState>>,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
    ) -> Div {
        let mut raw_http = format!("HTTP/1.1 {} {}\n", resp.status, resp.status_text);
        let mut header_entries: Vec<_> = resp.headers.iter().collect();
        header_entries.sort_by_key(|(k, _)| (*k).clone());
        for (k, v) in header_entries {
            raw_http.push_str(&format!("{}: {}\n", k, v));
        }
        raw_http.push('\n');
        raw_http.push_str(&resp.body);

        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_2()
            .min_w_0()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child("FULL RAW HTTP PAYLOAD"),
            )
            .child(if let Some(ed) = raw_editor {
                Self::render_readonly_editor_box(ed, border)
            } else {
                div()
                    .p_2()
                    .font_family("monospace")
                    .text_xs()
                    .text_color(fg)
                    .child(raw_http)
                    .into_any_element()
            })
    }

}
