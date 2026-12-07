use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::ActiveInputTarget;
use crate::input_registry::{InputKey, InputRegistry};
use crate::theme::icon;
use aura_core::model::{AuraRequest, ParamItem};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

struct ParamRowSpec {
    id_prefix: &'static str,
    key_input: InputKey,
    val_input: InputKey,
    is_key_focused: bool,
    is_val_focused: bool,
    toggle_action: RequestEditorAction,
    remove_action: RequestEditorAction,
    remove_tooltip: &'static str,
}

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_params_panel<V: 'static>(
        request: Option<&AuraRequest>,
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let path_params = request.map(|r| r.path_params.as_slice()).unwrap_or(&[]);
        let params = request.map(|r| r.params.as_slice()).unwrap_or(&[]);

        v_flex()
            .gap_4()
            .child(
                v_flex()
                    .gap_2()
                    .child(
                        h_flex()
                            .justify_between()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(muted)
                                            .child("PATH PARAMETERS"),
                                    )
                                    .child(
                                        Tag::secondary()
                                            .xsmall()
                                            .child(format!("{}", path_params.len())),
                                    ),
                            ),
                    )
                    .when(path_params.is_empty(), |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .px_3()
                                .py_2()
                                .rounded(cx.theme().radius)
                                .border_1()
                                .border_color(border)
                                .child("Add :name in URL path (e.g. /api/download/:id) to configure path parameters."),
                        )
                    })
                    .children(path_params.iter().enumerate().map(|(idx, param)| {
                        let spec = ParamRowSpec {
                            id_prefix: "path-param",
                            key_input: InputKey::PathParamKey(idx),
                            val_input: InputKey::PathParamValue(idx),
                            is_key_focused: matches!(
                                active_input,
                                Some(ActiveInputTarget::PathParamKey(i)) if *i == idx
                            ),
                            is_val_focused: matches!(
                                active_input,
                                Some(ActiveInputTarget::PathParamValue(i)) if *i == idx
                            ),
                            toggle_action: RequestEditorAction::TogglePathParam(idx),
                            remove_action: RequestEditorAction::RemovePathParam(idx),
                            remove_tooltip: "Remove path parameter from URL",
                        };
                        Self::render_param_row(
                            idx,
                            param,
                            spec,
                            inputs,
                            border,
                            muted,
                            normal,
                            cx,
                            on_action,
                        )
                    })),
            )
            .child(
                v_flex()
                    .gap_3()
                    .child(
                        h_flex()
                            .justify_between()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(muted)
                                            .child("QUERY PARAMETERS"),
                                    )
                                    .child(
                                        Tag::secondary().xsmall().child(format!("{}", params.len())),
                                    ),
                            )
                            .child(
                                Button::new("add-param-btn")
                                    .icon(icon(IconName::Plus))
                                    .label("Add Parameter")
                                    .primary()
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::AddParamDirect,
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    )
                    .when(params.is_empty(), |el| {
                        el.child(
                            Empty::new()
                                .header(EmptyHeader::new().description(
                                    EmptyDescription::new()
                                        .child("No query parameters attached to URL."),
                                ))
                                .child(
                                    Button::new("btn-add-first-param")
                                        .icon(icon(IconName::Plus))
                                        .label("Add First Parameter")
                                        .secondary()
                                        .small()
                                        .rounded(ButtonRounded::Medium)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            on_action(
                                                this,
                                                RequestEditorAction::AddParamDirect,
                                                window,
                                                cx,
                                            );
                                        })),
                                ),
                        )
                    })
                    .children(params.iter().enumerate().map(|(idx, param)| {
                        let spec = ParamRowSpec {
                            id_prefix: "param",
                            key_input: InputKey::ParamKey(idx),
                            val_input: InputKey::ParamValue(idx),
                            is_key_focused: matches!(
                                active_input,
                                Some(ActiveInputTarget::ParamKey(i)) if *i == idx
                            ),
                            is_val_focused: matches!(
                                active_input,
                                Some(ActiveInputTarget::ParamValue(i)) if *i == idx
                            ),
                            toggle_action: RequestEditorAction::ToggleParam(idx),
                            remove_action: RequestEditorAction::RemoveParam(idx),
                            remove_tooltip: "Remove parameter",
                        };
                        Self::render_param_row(
                            idx,
                            param,
                            spec,
                            inputs,
                            border,
                            muted,
                            normal,
                            cx,
                            on_action,
                        )
                    })),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_param_row<V: 'static>(
        idx: usize,
        param: &ParamItem,
        spec: ParamRowSpec,
        inputs: &InputRegistry,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Stateful<Div> {
        let enabled = param.enabled;
        let key = param.key.clone();
        let val = param.value.clone();
        let row_active_bg = cx.theme().secondary.opacity(0.35);
        let row_disabled_bg = cx.theme().muted.opacity(0.2);
        let focus_border = cx.theme().primary;
        let field_bg = cx.theme().background;
        let radius = cx.theme().radius;
        let view_entity = cx.entity().clone();
        let toggle_action = spec.toggle_action;
        let remove_action = spec.remove_action;

        h_flex()
            .id(ElementId::NamedInteger(
                format!("{}-row", spec.id_prefix).into(),
                idx as u64,
            ))
            .gap_2()
            .px_3()
            .py_1p5()
            .rounded(radius)
            .bg(if enabled {
                row_active_bg
            } else {
                row_disabled_bg
            })
            .border_1()
            .border_color(if spec.is_key_focused || spec.is_val_focused {
                focus_border
            } else {
                border
            })
            .child(
                Checkbox::new(ElementId::NamedInteger(
                    format!("toggle-{}", spec.id_prefix).into(),
                    idx as u64,
                ))
                .checked(enabled)
                .small()
                .on_click(move |_, window, app| {
                    view_entity.update(app, |this, cx| {
                        on_action(this, toggle_action.clone(), window, cx);
                    });
                }),
            )
            .child(Self::render_inline_input(
                ElementId::NamedInteger(
                    format!("edit-{}-key", spec.id_prefix).into(),
                    idx as u64,
                ),
                inputs.get_input(&spec.key_input),
                &key,
                spec.is_key_focused,
                false,
                field_bg,
                border,
                if enabled { normal } else { muted },
            ))
            .child(div().text_xs().text_color(muted).child("="))
            .child(Self::render_inline_input(
                ElementId::NamedInteger(
                    format!("edit-{}-val", spec.id_prefix).into(),
                    idx as u64,
                ),
                inputs.get_input(&spec.val_input),
                &val,
                spec.is_val_focused,
                false,
                field_bg,
                border,
                if enabled { normal } else { muted },
            ))
            .child(
                Button::new(ElementId::NamedInteger(
                    format!("del-{}-btn", spec.id_prefix).into(),
                    idx as u64,
                ))
                .icon(icon(IconName::X))
                .xsmall()
                .ghost()
                .tooltip(spec.remove_tooltip)
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_action(this, remove_action.clone(), window, cx);
                })),
            )
    }
}
