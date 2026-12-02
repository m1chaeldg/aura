use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::templating_ui::render_template_token;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Editor, Input};
use gpui_kit::component::{ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_env_variables_body(&self, body: Div, cx: &mut Context<Self>) -> Div {
        let Some(env_ed) = self.state.environment_editor.as_ref() else {
            return body;
        };
        let Some(current_draft) = env_ed.current().cloned() else {
            return body;
        };
        let border = cx.theme().border;
        let _primary_color = cx.theme().primary;
        let _danger_color = cx.theme().danger;
        let _danger_bg = cx.theme().danger.opacity(0.14);
        let _warning_color = cx.theme().warning;
        let subtle_bg = cx.theme().secondary.opacity(0.35);
        let _active_bg = cx.theme().primary.opacity(0.14);
        let muted_bg = cx.theme().muted.opacity(0.25);
        let muted_fg = cx.theme().muted_foreground;
        let fg_color = cx.theme().foreground;
        let radius = cx.theme().radius;

        body.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted_fg)
                        .child("ENVIRONMENT NAME"),
                )
                .child(
                    if let Some(inp) = self.inputs.get_input(&InputKey::EnvName) {
                        Input::new(inp).small().w_full().into_any_element()
                    } else {
                        div()
                            .text_xs()
                            .text_color(fg_color)
                            .child(current_draft.profile.name.clone())
                            .into_any_element()
                    },
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(muted_fg)
                        .child(format!(
                            "VARIABLES ({} • disabled keys save with ~)",
                            current_draft.profile.variables.len()
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .when_some(self.inputs.get_input(&InputKey::EnvAwsProfile), |el, inp| {
                            el.child(div().w(px(170.0)).child(Input::new(inp).xsmall().w_full()))
                        })
                        .child(
                            Button::new("env-import-aws-btn")
                                .label("+ AWS Creds")
                                .xsmall()
                                .outline()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.populate_aws_profile_variables(None);
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("env-add-var-btn")
                                .label("+ Add Variable")
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(ref mut ed) = this.state.environment_editor {
                                        if let Some(draft) = ed.current_mut() {
                                            draft.profile.variables.push(
                                                aura_core::model::VariableItem {
                                                    key: String::new(),
                                                    value: String::new(),
                                                    enabled: true,
                                                    is_secret: false,
                                                },
                                            );
                                            draft.is_dirty = true;
                                            ed.last_saved_message = None;
                                        }
                                        cx.notify();
                                    }
                                })),
                        ),
                ),
        )
        .child(
            div()
                .id("env-vars-scroll-list")
                .flex_1()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1p5()
                .children(
                    current_draft
                        .profile
                        .variables
                        .iter()
                        .enumerate()
                        .map(|(idx, var)| {
                            let enabled = var.enabled;
                            let view_cb = cx.entity().clone();
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .p_1p5()
                                .rounded(radius)
                                .bg(if enabled { subtle_bg } else { muted_bg })
                                .border_1()
                                .border_color(border)
                                .child(
                                    Checkbox::new(ElementId::NamedInteger(
                                        "env-var-chk".into(),
                                        idx as u64,
                                    ))
                                    .checked(enabled)
                                    .on_click(
                                        move |checked, _, app| {
                                            view_cb.update(app, |this, cx| {
                                                if let Some(ref mut ed) =
                                                    this.state.environment_editor
                                                {
                                                    if let Some(draft) = ed.current_mut() {
                                                        if let Some(v) =
                                                            draft.profile.variables.get_mut(idx)
                                                        {
                                                            v.enabled = *checked;
                                                            draft.is_dirty = true;
                                                            ed.last_saved_message = None;
                                                        }
                                                    }
                                                }
                                                cx.notify();
                                            });
                                        },
                                    ),
                                )
                                .child(div().flex_1().child(
                                    if let Some(inp) =
                                        self.inputs.get_input(&InputKey::EnvVarKey(idx))
                                    {
                                        Input::new(inp)
                                            .xsmall()
                                            .token(render_template_token)
                                            .w_full()
                                            .into_any_element()
                                    } else {
                                        div().text_xs().child(var.key.clone()).into_any_element()
                                    },
                                ))
                                .child(div().flex_1().child(
                                    if let Some(inp) =
                                        self.inputs.get_input(&InputKey::EnvVarValue(idx))
                                    {
                                        Input::new(inp)
                                            .xsmall()
                                            .token(render_template_token)
                                            .w_full()
                                            .into_any_element()
                                    } else {
                                        div().text_xs().child(var.value.clone()).into_any_element()
                                    },
                                ))
                                .child(
                                    Button::new(ElementId::NamedInteger(
                                        "env-var-sec".into(),
                                        idx as u64,
                                    ))
                                    .label(if var.is_secret { "Secret" } else { "Plain" })
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.state.toggle_env_var_secret(idx);
                                            cx.notify();
                                        },
                                    )),
                                )
                                .when(var.is_secret, |row| {
                                    let revealed =
                                        self.state.revealed_env_secret_rows.contains(&idx);
                                    row.child(
                                        Button::new(ElementId::NamedInteger(
                                            "env-var-rev".into(),
                                            idx as u64,
                                        ))
                                        .label(if revealed { "Hide" } else { "Show" })
                                        .xsmall()
                                        .ghost()
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.state.toggle_env_var_reveal(idx);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                })
                                .child(
                                    Button::new(ElementId::NamedInteger(
                                        "env-var-kc".into(),
                                        idx as u64,
                                    ))
                                    .label("Keychain")
                                    .xsmall()
                                    .outline()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            match this.state.store_env_var_in_keychain(idx) {
                                                Ok(uri) => {
                                                    this.state.status_message = Some(format!(
                                                        "Stored env secret in OS Keychain as {uri}"
                                                    ));
                                                }
                                                Err(e) => {
                                                    this.state.status_message = Some(e);
                                                }
                                            }
                                            cx.notify();
                                        },
                                    )),
                                )
                                .child(
                                    Button::new(ElementId::NamedInteger(
                                        "env-var-del".into(),
                                        idx as u64,
                                    ))
                                    .icon(icon(IconName::X))
                                    .xsmall()
                                    .ghost()
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            if let Some(ref mut ed) = this.state.environment_editor
                                            {
                                                if let Some(draft) = ed.current_mut() {
                                                    if idx < draft.profile.variables.len() {
                                                        draft.profile.variables.remove(idx);
                                                        draft.is_dirty = true;
                                                        ed.last_saved_message = None;
                                                    }
                                                }
                                                cx.notify();
                                            }
                                        },
                                    )),
                                )
                        }),
                ),
        )
    }

    pub(super) fn render_env_code_body(&self, body: Div, cx: &mut Context<Self>) -> Div {
        let Some(env_ed) = self.state.environment_editor.as_ref() else {
            return body;
        };
        let Some(current_draft) = env_ed.current().cloned() else {
            return body;
        };
        let has_code_error = current_draft.code_error.is_some();
        let border = cx.theme().border;
        let danger_color = cx.theme().danger;
        let danger_bg = cx.theme().danger.opacity(0.14);
        let muted_bg = cx.theme().muted.opacity(0.25);
        let fg_color = cx.theme().foreground;
        let radius = cx.theme().radius;

        body.child(
            div()
                .flex_1()
                .rounded(radius)
                .border_1()
                .border_color(if has_code_error { danger_color } else { border })
                .overflow_hidden()
                .child(
                    if let Some(ed) = self.inputs.get_editor(&InputKey::EnvCode) {
                        Editor::new(ed)
                            .h(px(340.0))
                            .w_full()
                            .text_xs()
                            .into_any_element()
                    } else {
                        div()
                            .p_2()
                            .h(px(340.0))
                            .bg(muted_bg)
                            .font_family("monospace")
                            .text_xs()
                            .text_color(fg_color)
                            .child(current_draft.code_buffer.clone())
                            .into_any_element()
                    },
                ),
        )
        .when_some(current_draft.code_error.clone(), |b, err| {
            b.child(
                div()
                    .px_2p5()
                    .py_1p5()
                    .rounded(radius)
                    .bg(danger_bg)
                    .border_1()
                    .border_color(danger_color)
                    .text_xs()
                    .text_color(danger_color)
                    .child(err),
            )
        })
    }
}
