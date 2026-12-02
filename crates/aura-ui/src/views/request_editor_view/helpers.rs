use super::{RequestEditorAction, RequestEditorView};
use crate::input_registry::InputKey;
use crate::templating_ui::render_template_token;
use crate::theme::icon;
use aura_core::model::{AuraRequest, SettingSource};
use aura_core::templating::TemplateContext;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::{Editor, EditorState, Input, InputState};
use gpui_kit::component::resizable::{resizable_panel, v_resizable};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_inline_input(
        id: impl Into<ElementId>,
        input: Option<&Entity<InputState>>,
        fallback: &str,
        _is_focused: bool,
        mask_toggle: bool,
        bg: Hsla,
        border: Hsla,
        text_color: Hsla,
    ) -> AnyElement {
        if let Some(state) = input {
            let mut inp = Input::new(state)
                .id(id)
                .xsmall()
                .flex_1()
                .w_full()
                .token(render_template_token);
            if mask_toggle {
                inp = inp.mask_toggle();
            }
            div().flex_1().child(inp).into_any_element()
        } else {
            div()
                .id(id)
                .flex_1()
                .px_2()
                .py_0p5()
                .rounded_sm()
                .bg(bg)
                .border_1()
                .border_color(border)
                .text_xs()
                .text_color(text_color)
                .truncate()
                .child(fallback.to_string())
                .into_any_element()
        }
    }

    pub(super) fn render_inline_editor_flex(
        id: impl Into<ElementId>,
        editor: Option<&Entity<EditorState>>,
        fallback: &str,
        min_height: Pixels,
        _is_focused: bool,
        border: Hsla,
        text_color: Hsla,
    ) -> AnyElement {
        if let Some(state) = editor {
            div()
                .flex_1()
                .min_h(min_height)
                .w_full()
                .child(Editor::new(state).size_full().text_xs())
                .into_any_element()
        } else {
            div()
                .id(id)
                .flex_1()
                .p_2()
                .rounded_md()
                .border_1()
                .border_color(border)
                .min_h(min_height)
                .font_family("monospace")
                .text_xs()
                .text_color(text_color)
                .child(fallback.to_string())
                .into_any_element()
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_editor_with_reference_split<V: 'static>(
        split_id: &'static str,
        editor_id: &'static str,
        target_key: InputKey,
        editor: Option<&Entity<EditorState>>,
        fallback: &str,
        is_focused: bool,
        show_reference: bool,
        is_spec: bool,
        include_response: bool,
        request: Option<&AuraRequest>,
        variable_rows: &[(String, String, bool)],
        template_ctx: &TemplateContext,
        reference_category: Option<&str>,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> AnyElement {
        if !show_reference {
            return Self::render_inline_editor_flex(
                editor_id,
                editor,
                fallback,
                px(240.0),
                is_focused,
                border,
                normal,
            );
        }

        let editor_pane = v_flex()
            .size_full()
            .min_h_0()
            .child(Self::render_inline_editor_flex(
                editor_id,
                editor,
                fallback,
                px(120.0),
                is_focused,
                border,
                normal,
            ));

        let reference_pane = div()
            .id((split_id, 1usize))
            .size_full()
            .min_h_0()
            .overflow_y_scrollbar()
            .child(Self::render_reference_panel(
                target_key,
                is_spec,
                include_response,
                request,
                variable_rows,
                template_ctx,
                reference_category,
                border,
                muted,
                normal,
                cx,
                on_action,
            ));

        div()
            .flex_1()
            .min_h(px(340.0))
            .w_full()
            .child(
                v_resizable(split_id)
                    .child(
                        resizable_panel()
                            .size_range(px(140.)..Pixels::MAX)
                            .child(editor_pane),
                    )
                    .child(
                        resizable_panel()
                            .size_range(px(140.)..Pixels::MAX)
                            .child(reference_pane),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn render_editor_tools<V: 'static>(
        target_key: InputKey,
        show_reference: bool,
        _muted: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let search_key = target_key.clone();
        let complete_key = target_key;
        h_flex()
            .gap_1p5()
            .child(
                Button::new("editor-find-btn")
                    .icon(icon(IconName::Search))
                    .label("Find (Ctrl+F)")
                    .xsmall()
                    .outline()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_action(
                            this,
                            RequestEditorAction::SearchInEditor(search_key.clone()),
                            window,
                            cx,
                        );
                    })),
            )
            .child(
                Button::new("editor-complete-btn")
                    .icon(icon(IconName::Sparkles))
                    .label("Complete (Ctrl+Space)")
                    .xsmall()
                    .outline()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_action(
                            this,
                            RequestEditorAction::TriggerAutocomplete(complete_key.clone()),
                            window,
                            cx,
                        );
                    })),
            )
            .child({
                let btn = Button::new("editor-reference-btn")
                    .icon(icon(IconName::BookOpen))
                    .label("Reference & Vars")
                    .xsmall()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_action(this, RequestEditorAction::ToggleScriptReference, window, cx);
                    }));
                if show_reference {
                    btn.primary()
                } else {
                    btn.outline()
                }
            })
    }

    pub(super) fn render_scope_source_tag(source: &SettingSource) -> Tag {
        match source {
            SettingSource::Collection(name) => Tag::info().xsmall().child(format!("COL: {name}")),
            SettingSource::Folder(name) => Tag::warning().xsmall().child(format!("DIR: {name}")),
            SettingSource::Request => Tag::secondary().xsmall().child("Request"),
            SettingSource::Global => Tag::secondary().xsmall().child("Global"),
        }
    }

    pub(super) fn render_inherited_container(
        title: &str,
        count_label: String,
        rows: Vec<AnyElement>,
        border: Hsla,
        normal: Hsla,
        cx: &App,
    ) -> Div {
        let surface = crate::theme::subtle_surface(cx);
        let radius = cx.theme().radius;
        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(normal)
                            .child(title.to_string()),
                    )
                    .child(Tag::secondary().xsmall().child(count_label)),
            )
            .child(v_flex().gap_1().children(rows))
    }
}
