use super::AuraWorkspaceView;
use crate::app_state::{MockDropdownKind, MockEditorMode};
use crate::input_registry::InputKey;
use crate::services::WorkspaceService;
use crate::theme::{icon, subtle_surface};
use aura_core::mock::{
    ConditionCombinator, ConditionTarget, MatchOperator, MockConditionNode, MockPathMatcher,
    MockResponseMode,
};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Editor, Input};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable, ThemeStyled as _};

impl AuraWorkspaceView {
    pub(super) fn render_mock_rule_editor(&self, cx: &mut Context<Self>) -> Div {
        let mode = self.state.mock.editor_mode;
        let border = cx.theme().border;

        h_flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .when(mode != MockEditorMode::Code, |el| {
                el.child(self.render_mock_visual_editor(cx))
            })
            .when(mode == MockEditorMode::Split, |el| {
                el.child(div().w(px(1.0)).h_full().bg(border))
            })
            .when(mode != MockEditorMode::Visual, |el| {
                el.child(self.render_mock_toml_editor(cx))
            })
    }

    fn render_mock_visual_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;

        let Some(idx) = self.state.mock.selected_rule_idx else {
            return v_flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(muted)
                .child("Select a rule on the left or click '+ New Rule' to start.")
                .into_any_element();
        };
        let Some(rule) = self.state.mock.config.routes.get(idx) else {
            return v_flex().flex_1().into_any_element();
        };

        let path_type_label = match &rule.rule.path {
            MockPathMatcher::Exact(_) => "Exact",
            MockPathMatcher::Pattern(_) => "Pattern",
            MockPathMatcher::Regex(_) => "Regex",
        };
        let methods_label = if rule.rule.methods.is_empty()
            || rule.rule.methods.iter().any(|m| m == "*")
        {
            "ANY (*)".to_string()
        } else {
            rule.rule.methods.join(", ")
        };
        let selected_methods: Vec<String> = rule
            .rule
            .methods
            .iter()
            .map(|m| m.to_uppercase())
            .collect();
        let when_group = rule.rule.when.as_ref();
        let combinator = when_group
            .map(|w| w.combinator)
            .unwrap_or(ConditionCombinator::All);
        let negate = when_group.map(|w| w.negate).unwrap_or(false);
        let conditions = when_group
            .map(|w| w.conditions.as_slice())
            .unwrap_or(&[]);
        let resp_mode = rule.response.mode;
        let resp_mode_label = resp_mode.label();
        let open_dropdown = self.state.mock.open_dropdown;
        let stop_processing = rule.stop_processing;
        let mut resp_headers: Vec<(String, String)> = rule
            .response
            .headers
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        resp_headers.sort_by(|a, b| a.0.cmp(&b.0));

        v_flex()
            .id("mock-visual-editor-scroll")
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .overflow_y_scroll()
            .p_3()
            .gap_3()
            // Rule identity + flow
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().flex_1().when_some(
                        self.inputs.get_input(&InputKey::MockRuleName),
                        |d, inp| d.child(Input::new(inp).small().w_full()),
                    ))
                    .child(
                        Button::new("mock-stop-proc-btn")
                            .label(if stop_processing {
                                "Stop More Rules: Yes"
                            } else {
                                "Stop More Rules: No (Fallthrough)"
                            })
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.toggle_mock_rule_stop_processing(idx);
                                cx.notify();
                            })),
                    ),
            )
            // WHEN section (Outlook-style)
            .child(
                v_flex()
                    .gap_2()
                    .p_2()
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(border)
                    .bg(subtle_surface(cx))
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("WHEN (Request Matches)"),
                            )
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .child(self.render_single_dropdown(
                                        "mock-when-comb",
                                        combinator.label(),
                                        MockDropdownKind::Combinator,
                                        open_dropdown == Some(MockDropdownKind::Combinator),
                                        px(130.0),
                                        ConditionCombinator::all()
                                            .iter()
                                            .map(|&c| (c.label(), c == combinator, c))
                                            .collect(),
                                        move |this, c, cx| {
                                            this.state.set_mock_when_combinator(idx, c);
                                            cx.notify();
                                        },
                                        cx,
                                    ))
                                    .child(
                                        Button::new("mock-when-neg-btn")
                                            .label(if negate { "NOT: On" } else { "NOT: Off" })
                                            .xsmall()
                                            .outline()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.state.toggle_mock_when_negate(idx);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("mock-when-add-btn")
                                            .label("+ Add Condition")
                                            .xsmall()
                                            .primary()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.state.add_mock_condition(idx);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(self.render_methods_dropdown(
                                idx,
                                &methods_label,
                                &selected_methods,
                                open_dropdown == Some(MockDropdownKind::Methods),
                                cx,
                            ))
                            .child(self.render_single_dropdown(
                                "mock-path-type",
                                path_type_label,
                                MockDropdownKind::PathType,
                                open_dropdown == Some(MockDropdownKind::PathType),
                                px(120.0),
                                vec![
                                    (
                                        "Exact",
                                        matches!(rule.rule.path, MockPathMatcher::Exact(_)),
                                        "exact",
                                    ),
                                    (
                                        "Pattern",
                                        matches!(rule.rule.path, MockPathMatcher::Pattern(_)),
                                        "pattern",
                                    ),
                                    (
                                        "Regex",
                                        matches!(rule.rule.path, MockPathMatcher::Regex(_)),
                                        "regex",
                                    ),
                                ],
                                move |this, kind, cx| {
                                    this.state.set_mock_rule_path_type(idx, kind);
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(div().flex_1().when_some(
                                self.inputs.get_input(&InputKey::MockRulePath),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            )),
                    )
                    .children(conditions.iter().enumerate().filter_map(|(c_idx, node)| {
                        let MockConditionNode::Leaf(cond) = node else {
                            return None;
                        };
                        let tgt_kind = MockDropdownKind::ConditionTarget(c_idx);
                        let op_kind = MockDropdownKind::ConditionOperator(c_idx);
                        Some(
                            h_flex()
                                .gap_1p5()
                                .items_center()
                                .child(self.render_single_dropdown(
                                    ElementId::NamedInteger("mock-cond-tgt".into(), c_idx as u64),
                                    cond.target.label(),
                                    tgt_kind,
                                    open_dropdown == Some(tgt_kind),
                                    px(150.0),
                                    ConditionTarget::all()
                                        .iter()
                                        .map(|&t| (t.label(), t == cond.target, t))
                                        .collect(),
                                    move |this, target, cx| {
                                        this.state.set_mock_condition_target(idx, c_idx, target);
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .when(cond.target.needs_property(), |el| {
                                    el.child(div().w(px(140.0)).when_some(
                                        self.inputs.get_input(&InputKey::MockCondProperty(c_idx)),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ))
                                })
                                .child(self.render_single_dropdown(
                                    ElementId::NamedInteger("mock-cond-op".into(), c_idx as u64),
                                    cond.operator.label(),
                                    op_kind,
                                    open_dropdown == Some(op_kind),
                                    px(150.0),
                                    MatchOperator::all()
                                        .iter()
                                        .map(|&op| (op.label(), op == cond.operator, op))
                                        .collect(),
                                    move |this, op, cx| {
                                        this.state.set_mock_condition_operator(idx, c_idx, op);
                                        cx.notify();
                                    },
                                    cx,
                                ))
                                .when(cond.operator.needs_value(), |el| {
                                    el.child(div().flex_1().when_some(
                                        self.inputs.get_input(&InputKey::MockCondValue(c_idx)),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ))
                                })
                                .child(
                                    Button::new(("mock-cond-del", c_idx))
                                        .label("×")
                                        .xsmall()
                                        .danger()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.state.remove_mock_condition(idx, c_idx);
                                            cx.notify();
                                        })),
                                ),
                        )
                    })),
            )
            // THEN section (Response Editor)
            .child(
                v_flex()
                    .flex_1()
                    .min_h(px(220.0))
                    .gap_2()
                    .p_2()
                    .rounded(px(6.0))
                    .border_1()
                    .border_color(border)
                    .bg(subtle_surface(cx))
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("THEN (Response)"),
                            )
                            .child(self.render_single_dropdown(
                                "mock-resp-mode",
                                resp_mode_label,
                                MockDropdownKind::ResponseMode,
                                open_dropdown == Some(MockDropdownKind::ResponseMode),
                                px(190.0),
                                MockResponseMode::all()
                                    .iter()
                                    .map(|&m| (m.label(), m == resp_mode, m))
                                    .collect(),
                                move |this, mode, cx| {
                                    this.state.set_mock_rule_response_mode(idx, mode);
                                    cx.notify();
                                },
                                cx,
                            ))
                            .child(div().w(px(68.0)).when_some(
                                self.inputs.get_input(&InputKey::MockRuleStatus),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(div().w(px(95.0)).when_some(
                                self.inputs.get_input(&InputKey::MockRuleDelay),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            )),
                    )
                    // Response Headers
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(div().w(px(140.0)).when_some(
                                self.inputs.get_input(&InputKey::MockRuleHeaderKey),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(div().flex_1().when_some(
                                self.inputs.get_input(&InputKey::MockRuleHeaderVal),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(
                                Button::new("mock-add-hdr-btn")
                                    .label("+ Header")
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.add_mock_rule_response_header(idx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .when(!resp_headers.is_empty(), |el| {
                        el.child(h_flex().gap_1().flex_wrap().children(
                            resp_headers.into_iter().enumerate().map(|(h_idx, (k, v))| {
                                let key_del = k.clone();
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .child(Tag::secondary().xsmall().child(format!("{k}: {v}")))
                                    .child(
                                        Button::new(("mock-del-hdr", h_idx))
                                            .label("×")
                                            .xsmall()
                                            .ghost()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.state
                                                    .remove_mock_rule_response_header(idx, &key_del);
                                                cx.notify();
                                            })),
                                    )
                            }),
                        ))
                    })
                    .child(if resp_mode == MockResponseMode::File {
                        self.render_mock_file_response_panel(idx, cx)
                            .into_any_element()
                    } else if resp_mode == MockResponseMode::Dataset {
                        self.render_mock_dataset_response_panel(idx, cx)
                            .into_any_element()
                    } else {
                        self.render_mock_code_body_panel(idx, resp_mode, cx)
                            .into_any_element()
                    }),
            )
            .into_any_element()
    }

    fn render_mock_toml_editor(&self, cx: &mut Context<Self>) -> Div {
        let muted = cx.theme().muted_foreground;
        let line_count = self.state.mock.toml_text.lines().count().max(1);
        let byte_len = self.state.mock.toml_text.len();

        v_flex()
            .flex_1()
            .h_full()
            .min_h_0()
            .min_w_0()
            .p_2()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child("Mock Config (.toml)"),
                            )
                            .child(
                                Tag::secondary()
                                    .xsmall()
                                    .child(format!("{line_count}L · {byte_len}B")),
                            )
                            .child(if let Some(err) = &self.state.mock.toml_error {
                                Tag::danger()
                                    .outline()
                                    .xsmall()
                                    .child(format!("Invalid: {err}"))
                            } else {
                                Tag::success().outline().xsmall().child("Synced")
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .child(
                                Button::new("mock-toml-fmt-btn")
                                    .icon(icon(IconName::Zap))
                                    .label("Format")
                                    .xsmall()
                                    .success()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.format_mock_toml();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("mock-toml-copy-btn")
                                    .icon(icon(IconName::Copy))
                                    .label("Copy")
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            this.state.mock.toml_text.clone(),
                                        ));
                                    })),
                            )
                            .child(
                                Button::new("mock-toml-revert-btn")
                                    .icon(icon(IconName::RotateCw))
                                    .label("Revert")
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.revert_mock_toml();
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .when_some(
                        self.inputs.get_editor(&InputKey::MockTomlCode),
                        |d, ed| d.child(Editor::new(ed).size_full().text_xs()),
                    ),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_single_dropdown<T: Copy + 'static>(
        &self,
        id: impl Into<ElementId>,
        label: &str,
        kind: MockDropdownKind,
        is_open: bool,
        menu_width: Pixels,
        options: Vec<(&'static str, bool, T)>,
        on_select: impl Fn(&mut Self, T, &mut Context<Self>) + 'static + Copy,
        cx: &mut Context<Self>,
    ) -> Div {
        let base_id = id.into();
        let primary_accent = cx.theme().primary;
        let popover_fg = cx.theme().popover_foreground;
        let normal = cx.theme().foreground;
        let radius = cx.theme().radius;

        div()
            .relative()
            .child(
                Button::new(base_id.clone())
                    .label(label.to_string())
                    .dropdown_caret(true)
                    .xsmall()
                    .outline()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.toggle_mock_dropdown(kind);
                        cx.notify();
                    })),
            )
            .when(is_open, |el| {
                let menu = div()
                    .id(ElementId::Name(format!("{base_id:?}-menu").into()))
                    .popover_style(cx)
                    .absolute()
                    .top_full()
                    .left_0()
                    .mt_1()
                    .w(menu_width)
                    .max_h(px(240.0))
                    .overflow_y_scroll()
                    .p_1()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.state.close_mock_dropdown();
                        cx.notify();
                    }))
                    .children(options.into_iter().enumerate().map(|(opt_idx, (opt_label, is_sel, val))| {
                        ListItem::new(ElementId::NamedInteger(
                            format!("{base_id:?}-opt").into(),
                            opt_idx as u64,
                        ))
                        .selected(is_sel)
                        .px_2()
                        .py_1()
                        .rounded(radius)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_select(this, val, cx);
                        }))
                        .child(
                            h_flex()
                                .justify_between()
                                .w_full()
                                .text_xs()
                                .child(
                                    div()
                                        .text_color(if is_sel { popover_fg } else { normal })
                                        .child(opt_label),
                                )
                                .when(is_sel, |d| {
                                    d.child(
                                        icon(IconName::Check).xsmall().text_color(primary_accent),
                                    )
                                }),
                        )
                    }));
                el.child(deferred(menu).with_priority(10))
            })
    }

    fn render_methods_dropdown(
        &self,
        rule_idx: usize,
        label: &str,
        selected_methods: &[String],
        is_open: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        const METHODS: [&str; 8] = ["*", "GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
        let is_any = selected_methods.is_empty() || selected_methods.iter().any(|m| m == "*");
        let normal = cx.theme().foreground;
        let radius = cx.theme().radius;

        div()
            .relative()
            .child(
                Button::new("mock-methods-dropdown-btn")
                    .label(label.to_string())
                    .dropdown_caret(true)
                    .xsmall()
                    .outline()
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.toggle_mock_dropdown(MockDropdownKind::Methods);
                        cx.notify();
                    })),
            )
            .when(is_open, |el| {
                let menu = div()
                    .id("mock-methods-dropdown-menu")
                    .popover_style(cx)
                    .absolute()
                    .top_full()
                    .left_0()
                    .mt_1()
                    .w(px(150.0))
                    .p_1()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                        this.state.close_mock_dropdown();
                        cx.notify();
                    }))
                    .children(METHODS.iter().enumerate().map(|(m_idx, &method)| {
                        let checked = if method == "*" {
                            is_any
                        } else {
                            !is_any && selected_methods.iter().any(|m| m == method)
                        };
                        let display = if method == "*" { "ANY (*)" } else { method };
                        ListItem::new(ElementId::NamedInteger(
                            "mock-method-opt".into(),
                            m_idx as u64,
                        ))
                        .selected(checked)
                        .px_2()
                        .py_1()
                        .rounded(radius)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.toggle_mock_rule_method(rule_idx, method);
                            cx.notify();
                        }))
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .w_full()
                                .text_xs()
                                .child(
                                    Checkbox::new(ElementId::NamedInteger(
                                        "mock-method-chk".into(),
                                        m_idx as u64,
                                    ))
                                    .checked(checked),
                                )
                                .child(div().text_color(normal).child(display)),
                        )
                    }));
                el.child(deferred(menu).with_priority(10))
            })
    }

    fn render_mock_code_body_panel(
        &self,
        rule_idx: usize,
        resp_mode: MockResponseMode,
        cx: &mut Context<Self>,
    ) -> Div {
        let muted = cx.theme().muted_foreground;
        let is_script = resp_mode == MockResponseMode::Script;
        let show_reference = self.state.mock.show_reference;
        let byte_len = self.state.mock.rule_body.len();
        let trimmed = self.state.mock.rule_body.trim_start();
        let looks_like_json = !is_script && (trimmed.starts_with('{') || trimmed.starts_with('['));
        let active_ds_name = self.state.mock.rule_dataset_name.trim().to_string();
        let dataset_names: Vec<String> = self
            .state
            .mock
            .config
            .datasets
            .iter()
            .map(|d| d.name.clone())
            .collect();

        v_flex()
            .flex_1()
            .min_h(px(180.0))
            .gap_1p5()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted)
                                    .child(if is_script {
                                        "Response Script (JavaScript)"
                                    } else {
                                        "Response Body"
                                    }),
                            )
                            .child(Tag::secondary().xsmall().child(format!("{byte_len} B"))),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .when(is_script, |el| {
                                el.child(
                                    Button::new("mock-script-starter-btn")
                                        .icon(icon(IconName::Code))
                                        .label("Starter Script")
                                        .xsmall()
                                        .outline()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.state.replace_mock_body(
                                                rule_idx,
                                                crate::editor_support::MOCK_SCRIPT_STARTER_SNIPPET
                                                    .to_string(),
                                            );
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(looks_like_json, |el| {
                                el.child(
                                    Button::new("mock-body-format-json-btn")
                                        .icon(icon(IconName::Zap))
                                        .label("Format JSON")
                                        .xsmall()
                                        .success()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if let Ok(parsed) =
                                                serde_json::from_str::<serde_json::Value>(
                                                    &this.state.mock.rule_body,
                                                )
                                            {
                                                if let Ok(pretty) =
                                                    serde_json::to_string_pretty(&parsed)
                                                {
                                                    this.state.mock.rule_body = pretty.clone();
                                                    if let Some(r) = this
                                                        .state
                                                        .mock
                                                        .config
                                                        .routes
                                                        .get_mut(rule_idx)
                                                    {
                                                        r.response.body = pretty;
                                                        this.state.sync_mock_ui_to_toml();
                                                    }
                                                    cx.notify();
                                                }
                                            }
                                        })),
                                )
                            })
                            .child(
                                Button::new("mock-body-reference-toggle-btn")
                                    .icon(icon(IconName::BookOpen))
                                    .label(if show_reference {
                                        "Hide Reference"
                                    } else {
                                        "Reference"
                                    })
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .when(show_reference, |b| b.primary())
                                    .when(!show_reference, |b| b.outline())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.mock.show_reference =
                                            !this.state.mock.show_reference;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .when(is_script && !dataset_names.is_empty(), |el| {
                el.child(
                    h_flex()
                        .flex_wrap()
                        .gap_1p5()
                        .items_center()
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Dataset (const dataset):"),
                        )
                        .child(
                            Button::new("mock-script-ds-none")
                                .label("None")
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .when(active_ds_name.is_empty(), |b| b.primary())
                                .when(!active_ds_name.is_empty(), |b| b.outline())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state
                                        .set_mock_rule_dataset_name(rule_idx, String::new());
                                    cx.notify();
                                })),
                        )
                        .children(dataset_names.into_iter().enumerate().map(|(i, name)| {
                            let is_active = name == active_ds_name;
                            let name_click = name.clone();
                            Button::new(ElementId::NamedInteger("mock-script-ds".into(), i as u64))
                                .label(name)
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .when(is_active, |b| b.primary())
                                .when(!is_active, |b| b.outline())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state
                                        .set_mock_rule_dataset_name(rule_idx, name_click.clone());
                                    cx.notify();
                                }))
                        })),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_h(px(150.0))
                    .w_full()
                    .overflow_hidden()
                    .when_some(
                        self.inputs.get_editor(&InputKey::MockRuleBody),
                        |d, ed| d.child(Editor::new(ed).size_full().text_xs()),
                    ),
            )
            .when(show_reference, |el| {
                el.child(self.render_mock_reference_panel(rule_idx, resp_mode, cx))
            })
    }

    fn render_mock_file_response_panel(&self, rule_idx: usize, cx: &mut Context<Self>) -> Div {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let radius = cx.theme().radius;
        let path_str = self.state.mock.rule_file_path.trim().to_string();

        let status_info = if path_str.is_empty() {
            "Select a binary or static file from disk to serve as the response.".to_string()
        } else {
            format!("Configured file: {path_str} (Content-Type auto-detected if not overridden)")
        };

        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(cx.theme().background)
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child("File / Binary Response"),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().flex_1().when_some(
                        self.inputs.get_input(&InputKey::MockRuleFilePath),
                        |d, inp| d.child(Input::new(inp).small().w_full()),
                    ))
                    .child(
                        Button::new("mock-resp-file-browse-btn")
                            .icon(icon(IconName::Folder))
                            .label("Browse...")
                            .small()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |_this, _, _, cx| {
                                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                                    let mut cx = cx.clone();
                                    async move {
                                        if let Some(path) = WorkspaceService::pick_any_file().await {
                                            let path_str = path.to_string_lossy().to_string();
                                            let _ = this.update(&mut cx, |this, cx| {
                                                this.state
                                                    .set_mock_rule_file_path(rule_idx, path_str);
                                                cx.notify();
                                            });
                                        }
                                    }
                                })
                                .detach();
                            })),
                    ),
            )
            .child(div().text_xs().text_color(muted).child(status_info))
    }

    fn render_mock_dataset_response_panel(&self, rule_idx: usize, cx: &mut Context<Self>) -> Div {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let radius = cx.theme().radius;

        let active_name = self.state.mock.rule_dataset_name.trim().to_string();
        let active_ds = self
            .state
            .mock
            .config
            .datasets
            .iter()
            .find(|d| d.name == active_name);

        let (stateful_crud, is_inline, inline_count) = match active_ds.map(|d| &d.source) {
            Some(aura_core::mock::MockDatasetSource::File { stateful_crud, .. }) => {
                (*stateful_crud, false, 0)
            }
            Some(aura_core::mock::MockDatasetSource::InlineJson {
                rows,
                stateful_crud,
                ..
            }) => (*stateful_crud, true, rows.len()),
            None => (true, false, 0),
        };

        let dataset_names: Vec<String> = self
            .state
            .mock
            .config
            .datasets
            .iter()
            .map(|d| d.name.clone())
            .collect();

        let status_info = if active_name.is_empty() {
            "Enter a dataset name and pick a JSON, CSV, or NDJSON file (or select an existing dataset)."
                .to_string()
        } else if is_inline {
            format!(
                "Using inline JSON dataset '{active_name}' ({inline_count} rows) from .toml. {}",
                if stateful_crud {
                    "Stateful CRUD enabled (GET/POST/PUT/PATCH/DELETE in memory)."
                } else {
                    "Read-only row cycling (uses optional template body below if non-empty)."
                }
            )
        } else if active_ds.is_none() {
            format!(
                "Dataset '{active_name}' is not defined yet—browse for a JSON/CSV/NDJSON file below to create it."
            )
        } else if stateful_crud {
            format!(
                "Dataset '{active_name}': Stateful CRUD enabled (GET list/:id, POST 201, PUT/PATCH, DELETE in memory)."
            )
        } else {
            format!(
                "Dataset '{active_name}': Read-only row cycling (returns row JSON or renders optional template body below)."
            )
        };

        v_flex()
            .flex_1()
            .min_h(px(180.0))
            .gap_2()
            .child(
                v_flex()
                    .gap_2()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .bg(cx.theme().background)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("User Dataset / CRUD"),
                            )
                            .when(!dataset_names.is_empty(), |el| {
                                el.child(h_flex().gap_1().flex_wrap().children(
                                    dataset_names.into_iter().enumerate().map(|(i, name)| {
                                        let is_sel = name == active_name;
                                        let name_click = name.clone();
                                        let btn = Button::new(("mock-ds-pick", i))
                                            .label(name)
                                            .xsmall()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.state
                                                    .set_mock_rule_dataset_name(rule_idx, name_click.clone());
                                                cx.notify();
                                            }));
                                        if is_sel {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        }
                                    }),
                                ))
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(div().flex_1().when_some(
                                self.inputs.get_input(&InputKey::MockRuleDatasetName),
                                |d, inp| d.child(Input::new(inp).small().w_full()),
                            ))
                            .child(div().w(px(90.0)).when_some(
                                self.inputs.get_input(&InputKey::MockRuleDatasetIdField),
                                |d, inp| d.child(Input::new(inp).small().w_full()),
                            ))
                            .child(
                                Button::new("mock-ds-crud-btn")
                                    .label(if stateful_crud {
                                        "Stateful CRUD: On"
                                    } else {
                                        "Stateful CRUD: Off"
                                    })
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.toggle_mock_dataset_stateful_crud(rule_idx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .when(!is_inline, |el| {
                        el.child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(div().flex_1().when_some(
                                    self.inputs.get_input(&InputKey::MockDraftDatasetPath),
                                    |d, inp| d.child(Input::new(inp).small().w_full()),
                                ))
                                .child(
                                    Button::new("mock-ds-file-browse-btn")
                                        .icon(icon(IconName::Folder))
                                        .label("Browse...")
                                        .small()
                                        .outline()
                                        .rounded(ButtonRounded::Small)
                                        .on_click(cx.listener(move |_this, _, _, cx| {
                                            cx.spawn(
                                                move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                                                    let mut cx = cx.clone();
                                                    async move {
                                                        if let Some(path) =
                                                            WorkspaceService::pick_any_file().await
                                                        {
                                                            let path_str =
                                                                path.to_string_lossy().to_string();
                                                            let _ = this.update(&mut cx, |this, cx| {
                                                                this.state
                                                                    .set_mock_rule_dataset_file_path(
                                                                        rule_idx,
                                                                        path_str,
                                                                    );
                                                                cx.notify();
                                                            });
                                                        }
                                                    }
                                                },
                                            )
                                            .detach();
                                        })),
                                ),
                        )
                    })
                    .child(div().text_xs().text_color(muted).child(status_info)),
            )
            .when(!stateful_crud, |el| {
                el.child(self.render_mock_code_body_panel(rule_idx, MockResponseMode::Dataset, cx))
            })
    }
}
