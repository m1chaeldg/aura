use super::super::AuraWorkspaceView;
use crate::input_registry::{InputKey, InputRegistry};
use gpui::*;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{ActiveTheme as _, Sizable};

pub(super) struct DialogField<'a> {
    pub(super) label: &'static str,
    pub(super) input_idx: usize,
    pub(super) value: &'a str,
    pub(super) is_focused: bool,
    pub(super) placeholder: &'static str,
}

impl AuraWorkspaceView {
    pub(super) fn render_field_list(
        inputs: &InputRegistry,
        fields: &[DialogField<'_>],
        roomy: bool,
        cx: &App,
    ) -> Div {
        let mut container = if roomy {
            div().flex().flex_col().gap_3()
        } else {
            div().flex().flex_col().gap_2()
        };
        for f in fields {
            container = container.child(Self::render_dialog_input_row(
                f.label,
                inputs.get_input(&InputKey::EditorDialogField(f.input_idx)),
                f.value,
                f.is_focused,
                f.placeholder,
                cx,
            ));
        }
        container
    }

    pub(super) fn render_api_key_placement(in_header: bool, cx: &App) -> Div {
        let primary = cx.theme().primary;
        let primary_fg = cx.theme().primary_foreground;
        let secondary = cx.theme().secondary;
        let secondary_fg = cx.theme().secondary_foreground;
        let muted = cx.theme().muted_foreground;
        let radius = cx.theme().radius;

        let chip = |label: &'static str, active: bool| {
            div()
                .px_2()
                .py_0p5()
                .rounded(radius)
                .bg(if active { primary } else { secondary })
                .text_xs()
                .text_color(if active { primary_fg } else { secondary_fg })
                .child(label)
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(div().text_xs().text_color(muted).child("Placement:"))
            .child(chip("In Header", in_header))
            .child(chip("In Query Params", !in_header))
    }

    fn render_dialog_input_row(
        label: &'static str,
        input: Option<&Entity<InputState>>,
        val: &str,
        is_focused: bool,
        placeholder: &'static str,
        cx: &App,
    ) -> Div {
        let field_el = if let Some(state) = input {
            Input::new(state)
                .small()
                .w_full()
                .token(crate::templating_ui::render_template_token)
                .into_any_element()
        } else {
            div()
                .px_2()
                .py_1()
                .bg(cx.theme().background)
                .border_1()
                .border_color(cx.theme().border)
                .rounded(cx.theme().radius)
                .text_xs()
                .text_color(if val.is_empty() {
                    cx.theme().muted_foreground
                } else {
                    cx.theme().foreground
                })
                .child(if val.is_empty() {
                    placeholder.to_string()
                } else {
                    val.to_string()
                })
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if is_focused {
                        cx.theme().primary
                    } else {
                        cx.theme().muted_foreground
                    })
                    .child(label),
            )
            .child(field_el)
    }
}
