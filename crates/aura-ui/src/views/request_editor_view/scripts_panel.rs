use super::{RequestEditorAction, RequestEditorView};
use crate::app_state::{ActiveInputTarget, ScriptSubTab};
use crate::input_registry::{InputKey, InputRegistry};
use aura_core::model::{AuraRequest, ParentScopeConfig, SettingSource};
use aura_core::templating::TemplateContext;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl RequestEditorView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_scripts_panel<V: 'static>(
        request: Option<&AuraRequest>,
        inherited_scopes: &[(SettingSource, &ParentScopeConfig)],
        variable_rows: &[(String, String, bool)],
        template_ctx: &TemplateContext,
        active_input: Option<&ActiveInputTarget>,
        inputs: &InputRegistry,
        sub_tab: ScriptSubTab,
        show_script_reference: bool,
        reference_category: Option<&str>,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> Div {
        let is_pre = sub_tab == ScriptSubTab::PreRequest;
        let target_key = if is_pre {
            InputKey::PreRequestScript
        } else {
            InputKey::PostResponseScript
        };
        let script_content = request
            .map(|r| {
                if is_pre {
                    r.scripts.pre_request.as_str()
                } else {
                    r.scripts.post_response.as_str()
                }
            })
            .unwrap_or("");
        let is_focused = if is_pre {
            matches!(active_input, Some(ActiveInputTarget::PreRequestScript))
        } else {
            matches!(active_input, Some(ActiveInputTarget::PostResponseScript))
        };

        v_flex()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .border_b_1()
                    .border_color(border)
                    .pb_2()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child({
                                let btn = Button::new("subtab-pre-request")
                                    .label("Pre-request Script")
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::SelectScriptSubTab(
                                                ScriptSubTab::PreRequest,
                                            ),
                                            window,
                                            cx,
                                        );
                                    }));
                                if is_pre {
                                    btn.primary()
                                } else {
                                    btn.ghost()
                                }
                            })
                            .child({
                                let btn = Button::new("subtab-post-response")
                                    .label("Post-response Script")
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            RequestEditorAction::SelectScriptSubTab(
                                                ScriptSubTab::PostResponse,
                                            ),
                                            window,
                                            cx,
                                        );
                                    }));
                                if !is_pre {
                                    btn.primary()
                                } else {
                                    btn.ghost()
                                }
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child({
                                let is_pre = sub_tab == ScriptSubTab::PreRequest;
                                let enabled = request
                                    .map(|r| {
                                        if is_pre {
                                            r.scripts.pre_request_enabled
                                        } else {
                                            r.scripts.post_response_enabled
                                        }
                                    })
                                    .unwrap_or(true);
                                let id = if is_pre {
                                    "toggle-pre-script-enabled"
                                } else {
                                    "toggle-post-script-enabled"
                                };
                                let view_entity = cx.entity().clone();
                                Checkbox::new(id)
                                    .checked(enabled)
                                    .label("Enabled")
                                    .small()
                                    .on_click(move |_, window, app| {
                                        view_entity.update(app, |this, cx| {
                                            let action = if is_pre {
                                                RequestEditorAction::TogglePreRequestEnabled
                                            } else {
                                                RequestEditorAction::TogglePostResponseEnabled
                                            };
                                            on_action(this, action, window, cx);
                                        });
                                    })
                            })
                            .child(Self::render_editor_tools(
                                target_key.clone(),
                                show_script_reference,
                                muted,
                                cx,
                                on_action,
                            )),
                    ),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .flex_wrap()
                    .child(div().text_xs().text_color(muted).child("Snippets:"))
                    .child(Self::render_snippet_chip(
                        "Set Var",
                        is_pre,
                        "aura.variables.set(\"key\", \"value\");\n",
                        cx,
                        on_action,
                    ))
                    .child(Self::render_snippet_chip(
                        "Get Var",
                        is_pre,
                        "const val = aura.variables.get(\"key\");\n",
                        cx,
                        on_action,
                    ))
                    .child(Self::render_snippet_chip(
                        "Timestamp",
                        is_pre,
                        "aura.variables.set(\"timestamp\", Date.now());\n",
                        cx,
                        on_action,
                    ))
                    .child(Self::render_snippet_chip(
                        "Faker Email",
                        is_pre,
                        "aura.variables.set(\"email\", faker.internet.email());\n",
                        cx,
                        on_action,
                    ))
                    .when(!is_pre, |el| {
                        el.child(Self::render_snippet_chip(
                            "Parse JSON",
                            is_pre,
                            "const data = response.json();\nconsole.log(\"Status:\", response.status, data);\n",
                            cx,
                            on_action,
                        ))
                        .child(Self::render_snippet_chip(
                            "Chain Next Req",
                            is_pre,
                            "if (response.status === 200) {\n    aura.setNextRequest(\"Next Request Name\");\n} else {\n    aura.setNextRequest(null);\n}\n",
                            cx,
                            on_action,
                        ))
                    })
                    .child(Self::render_snippet_chip(
                        "Async Fetch",
                        is_pre,
                        "const res = await fetch(\"https://postman-echo.com/get\");\nconst json = await res.json();\naura.variables.set(\"fetched\", JSON.stringify(json));\n",
                        cx,
                        on_action,
                    ))
                    .child(Self::render_snippet_chip(
                        "Send Request",
                        is_pre,
                        "const res = await aura.sendRequest({\n    url: \"https://postman-echo.com/post\",\n    method: \"POST\",\n    headers: { \"content-type\": \"application/json\" },\n    body: { hello: \"aura\" }\n});\nconsole.log(\"Sub-request status:\", res.status);\n",
                        cx,
                        on_action,
                    ))
                    .child(Self::render_snippet_chip(
                        "Run Request",
                        is_pre,
                        "const res = await aura.runRequest(\"Auth/Get Token\");\nconsole.log(\"Saved request status:\", res.status, res.data);\n",
                        cx,
                        on_action,
                    ))
                    .child(Self::render_snippet_chip(
                        "Log Info",
                        is_pre,
                        "console.log(\"Executing script at:\", new Date());\n",
                        cx,
                        on_action,
                    )),
            )
            .when_some(
                {
                    let radius = cx.theme().radius;
                    let field_bg = cx.theme().background;
                    let mut rows: Vec<AnyElement> = Vec::new();
                    for (src, scope) in inherited_scopes {
                        let (enabled, content) = match sub_tab {
                            ScriptSubTab::PreRequest => (
                                scope.scripts.pre_request_enabled,
                                scope.scripts.pre_request.as_str(),
                            ),
                            ScriptSubTab::PostResponse => (
                                scope.scripts.post_response_enabled,
                                scope.scripts.post_response.as_str(),
                            ),
                        };
                        if enabled && !content.trim().is_empty() {
                            let first_line = content
                                .lines()
                                .find(|l| !l.trim().is_empty())
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            let line_count = content.lines().count();
                            rows.push(
                                h_flex()
                                    .justify_between()
                                    .gap_2()
                                    .px_2()
                                    .py_1()
                                    .rounded(radius)
                                    .bg(field_bg)
                                    .border_1()
                                    .border_color(border)
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .min_w_0()
                                            .child(Self::render_scope_source_tag(src))
                                            .child(
                                                div()
                                                    .font_family("monospace")
                                                    .text_xs()
                                                    .text_color(normal)
                                                    .max_w(px(320.0))
                                                    .truncate()
                                                    .child(first_line),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(format!("{line_count} ln")),
                                    )
                                    .into_any_element(),
                            );
                        }
                    }
                    if rows.is_empty() {
                        None
                    } else {
                        let count = rows.len();
                        Some(Self::render_inherited_container(
                            "INHERITED FROM COLLECTION / FOLDER",
                            format!("{count} script{}", if count == 1 { "" } else { "s" }),
                            rows,
                            border,
                            normal,
                            cx,
                        ))
                    }
                },
                |el, section| el.child(section),
            )
            .child(Self::render_editor_with_reference_split(
                "scripts-reference-split",
                "direct-script-editor",
                target_key.clone(),
                inputs.get_editor(&target_key),
                script_content,
                is_focused,
                show_script_reference,
                false,
                !is_pre,
                request,
                variable_rows,
                template_ctx,
                reference_category,
                border,
                muted,
                normal,
                cx,
                on_action,
            ))
    }

    pub(super) fn render_snippet_chip<V: 'static>(
        label: &'static str,
        is_pre: bool,
        snippet: &'static str,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, RequestEditorAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        Button::new(label)
            .label(label)
            .xsmall()
            .outline()
            .rounded(ButtonRounded::Small)
            .on_click(cx.listener(move |this, _, window, cx| {
                on_action(
                    this,
                    RequestEditorAction::InsertScriptSnippet(is_pre, snippet),
                    window,
                    cx,
                );
            }))
    }
}
