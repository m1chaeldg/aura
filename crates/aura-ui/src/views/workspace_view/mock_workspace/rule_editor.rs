use super::AuraWorkspaceView;
use crate::app_state::MockEditorMode;
use crate::input_registry::InputKey;
use crate::theme::{icon, subtle_surface};
use aura_core::mock::{ConditionCombinator, MockConditionNode, MockPathMatcher};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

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
        let when_group = rule.rule.when.as_ref();
        let combinator = when_group
            .map(|w| w.combinator)
            .unwrap_or(ConditionCombinator::All);
        let negate = when_group.map(|w| w.negate).unwrap_or(false);
        let conditions = when_group
            .map(|w| w.conditions.as_slice())
            .unwrap_or(&[]);
        let resp_mode_label = rule.response.mode.label();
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
                                    .child(
                                        Button::new("mock-when-comb-btn")
                                            .label(combinator.label())
                                            .xsmall()
                                            .outline()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.state.toggle_mock_when_combinator(idx);
                                                cx.notify();
                                            })),
                                    )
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
                            .child(div().w(px(95.0)).when_some(
                                self.inputs.get_input(&InputKey::MockRuleMethods),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(
                                Button::new("mock-path-type-btn")
                                    .label(path_type_label)
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.cycle_mock_rule_path_type(idx);
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1().when_some(
                                self.inputs.get_input(&InputKey::MockRulePath),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            )),
                    )
                    .children(conditions.iter().enumerate().filter_map(|(c_idx, node)| {
                        let MockConditionNode::Leaf(cond) = node else {
                            return None;
                        };
                        Some(
                            h_flex()
                                .gap_1p5()
                                .items_center()
                                .child(
                                    Button::new(("mock-cond-tgt", c_idx))
                                        .label(cond.target.label())
                                        .xsmall()
                                        .outline()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.state.cycle_mock_condition_target(idx, c_idx);
                                            cx.notify();
                                        })),
                                )
                                .when(cond.target.needs_property(), |el| {
                                    el.child(div().w(px(140.0)).when_some(
                                        self.inputs.get_input(&InputKey::MockCondProperty(c_idx)),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ))
                                })
                                .child(
                                    Button::new(("mock-cond-op", c_idx))
                                        .label(cond.operator.label())
                                        .xsmall()
                                        .outline()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.state.cycle_mock_condition_operator(idx, c_idx);
                                            cx.notify();
                                        })),
                                )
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
                            .child(
                                Button::new("mock-resp-mode-btn")
                                    .label(resp_mode_label)
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.cycle_mock_rule_response_mode(idx);
                                        cx.notify();
                                    })),
                            )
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
                    .child(div().flex_1().min_h(px(140.0)).when_some(
                        self.inputs.get_input(&InputKey::MockRuleBody),
                        |d, inp| d.child(Input::new(inp).small().h_full().w_full()),
                    )),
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
            .child(div().flex_1().min_h_0().when_some(
                self.inputs.get_input(&InputKey::MockTomlCode),
                |d, inp| d.child(Input::new(inp).small().h_full().w_full()),
            ))
    }
}
