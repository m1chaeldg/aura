//! gRPC request panel: proto loading, server reflection, service/method picker, and payload editor.

use super::{RequestEditorAction, RequestEditorView};
use crate::input_registry::{InputKey, InputRegistry};
use crate::templating_ui::render_template_token;
use crate::theme::{icon, subtle_surface};
use aura_core::grpc::ProtoSchema;
use aura_core::model::AuraRequest;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::{Editor, Input};
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_grpc_panel<V: 'static>(
        request: Option<&AuraRequest>,
        schema: Option<&ProtoSchema>,
        inputs: &InputRegistry,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let grpc_cfg = request.and_then(|r| r.grpc.as_ref());
        let selected_svc = grpc_cfg.map(|g| g.service.as_str()).unwrap_or("");
        let selected_method = grpc_cfg.map(|g| g.method.as_str()).unwrap_or("");
        let proto_path = grpc_cfg.and_then(|g| g.proto_path.as_deref());

        let selected_cardinality = schema
            .and_then(|s| {
                s.services
                    .iter()
                    .find(|svc| svc.full_name == selected_svc || svc.name == selected_svc)
                    .and_then(|svc| svc.methods.iter().find(|m| m.name == selected_method))
            })
            .map(|m| m.cardinality().as_str())
            .unwrap_or("Unary");

        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .p_2()
                    .rounded(cx.theme().radius)
                    .bg(subtle_surface(cx))
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .gap_2()
                            .child(
                                Tag::new()
                                    .with_variant(TagVariant::Color(
                                        gpui_kit::component::ColorName::Purple,
                                    ))
                                    .xsmall()
                                    .child(selected_cardinality),
                            )
                            .when_some(proto_path, |el, p| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .truncate()
                                        .child(p.to_string()),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child(
                                Button::new("grpc-load-proto-btn")
                                    .icon(icon(IconName::FileText))
                                    .label("Load .proto")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::LoadProtoFile,
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                Button::new("grpc-reflect-btn")
                                    .icon(icon(IconName::RefreshCw))
                                    .label("Server Reflection")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::ReflectGrpcServices,
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                            .child(
                                Button::new("grpc-sample-btn")
                                    .icon(icon(IconName::Sparkles))
                                    .label("Sample JSON")
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .disabled(schema.is_none())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::GenerateGrpcSample,
                                            window,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_1()
                            .child(div().text_xs().text_color(muted).child("SERVICE"))
                            .when_some(inputs.get_input(&InputKey::GrpcService), |el, inp| {
                                el.child(Input::new(inp).xsmall().token(render_template_token))
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .gap_1()
                            .child(div().text_xs().text_color(muted).child("METHOD"))
                            .when_some(inputs.get_input(&InputKey::GrpcMethod), |el, inp| {
                                el.child(Input::new(inp).xsmall().token(render_template_token))
                            }),
                    ),
            )
            .when_some(schema, |el, sch| {
                let services = sch.services.clone();
                let current_methods = sch
                    .services
                    .iter()
                    .find(|s| s.full_name == selected_svc || s.name == selected_svc)
                    .or_else(|| sch.services.first())
                    .map(|s| s.methods.clone())
                    .unwrap_or_default();
                el.child(
                    v_flex()
                        .gap_1p5()
                        .when(!services.is_empty(), |el| {
                            el.child(h_flex().gap_1().flex_wrap().children(
                                services.into_iter().enumerate().map(|(idx, svc)| {
                                    let is_sel = svc.full_name == selected_svc;
                                    let full_n = svc.full_name.clone();
                                    let btn = Button::new(ElementId::NamedInteger(
                                        "grpc-svc-pick".into(),
                                        idx as u64,
                                    ))
                                    .label(svc.name)
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::SelectGrpcService(full_n.clone()),
                                            window,
                                            cx,
                                        );
                                    }));
                                    if is_sel {
                                        btn.primary()
                                    } else {
                                        btn.outline()
                                    }
                                }),
                            ))
                        })
                        .when(!current_methods.is_empty(), |el| {
                            el.child(h_flex().gap_1().flex_wrap().children(
                                current_methods.into_iter().enumerate().map(|(idx, m)| {
                                    let is_sel = m.name == selected_method;
                                    let m_name = m.name.clone();
                                    let label =
                                        format!("{} ({})", m.name, m.cardinality().as_str());
                                    let btn = Button::new(ElementId::NamedInteger(
                                        "grpc-mth-pick".into(),
                                        idx as u64,
                                    ))
                                    .label(label)
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::SelectGrpcMethod(m_name.clone()),
                                            window,
                                            cx,
                                        );
                                    }));
                                    if is_sel {
                                        btn.secondary()
                                    } else {
                                        btn.ghost()
                                    }
                                }),
                            ))
                        }),
                )
            })
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div().text_xs().text_color(muted).child(
                            "MESSAGE JSON (or JSON array / lines for client/bidi streaming)",
                        ),
                    )
                    .child(
                        if let Some(editor) = inputs.get_editor(&InputKey::GrpcPayload) {
                            div()
                                .h(px(210.0))
                                .w_full()
                                .rounded(cx.theme().radius)
                                .border_1()
                                .border_color(border)
                                .overflow_hidden()
                                .child(Editor::new(editor).h(px(210.0)).w_full())
                                .into_any_element()
                        } else {
                            div()
                                .text_xs()
                                .text_color(normal)
                                .child(grpc_cfg.map(|g| g.payload.clone()).unwrap_or_default())
                                .into_any_element()
                        },
                    ),
            )
    }
}
