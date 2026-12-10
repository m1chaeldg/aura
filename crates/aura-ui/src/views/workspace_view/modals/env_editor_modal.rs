use super::super::AuraWorkspaceView;
use crate::app_state::EnvironmentEditorMode;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::Dialog;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_environment_editor_modal(&self, el: Div, cx: &mut Context<Self>) -> Div {
        el
        .when_some(self.state.environment_editor.clone(), |el, env_ed| {
            let Some(current_draft) = env_ed.current().cloned() else {
                return el;
            };
            let is_existing = current_draft.original_path.is_some();
            let env_id = current_draft.profile.id.clone();
            let is_active_env =
                self.state.active_environment_id.as_deref() == Some(env_id.as_str());
            let is_code_mode = current_draft.mode == EnvironmentEditorMode::Code;
            let has_code_error = current_draft.code_error.is_some();
            let _dirty_count = env_ed.dirty_count();
            let _confirm_close = env_ed.confirm_close;
            let last_saved_msg = env_ed.last_saved_message.clone();
            let active_env_id = self.state.active_environment_id.clone();
            let modal_title = self
                .state
                .workspace_store
                .active_collection()
                .map(|c| c.name.trim())
                .filter(|n| !n.is_empty())
                .map(|n| format!("Environment Manager — {n}"))
                .unwrap_or_else(|| "Environment Manager".to_string());
            let view_close = cx.entity().clone();
            let border = cx.theme().border;
            let primary_color = cx.theme().primary;
            let _danger_color = cx.theme().danger;
            let _danger_bg = cx.theme().danger.opacity(0.14);
            let warning_color = cx.theme().warning;
            let subtle_bg = cx.theme().secondary.opacity(0.35);
            let active_bg = cx.theme().primary.opacity(0.14);
            let _muted_bg = cx.theme().muted.opacity(0.25);
            let muted_fg = cx.theme().muted_foreground;
            let fg_color = cx.theme().foreground;
            let radius = cx.theme().radius;

            el.child(
                Dialog::new(cx)
                    .w(px(860.0))
                    .title(modal_title)
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.request_close_environment_editor();
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .flex()
                            .gap_3()
                            .h(px(430.0))
                            // Left pane: Profile list
                            .child(
                                div()
                                    .w(px(225.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .pr_3()
                                    .border_r_1()
                                    .border_color(border)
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
                                                        "PROFILES ({})",
                                                        env_ed.drafts.len()
                                                    )),
                                            )
                                            .child(
                                                Button::new("env-mgr-new-btn")
                                                    .icon(icon(IconName::Plus))
                                                    .label("New")
                                                    .xsmall()
                                                    .ghost()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.state.open_new_environment_editor();
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("env-mgr-profile-list")
                                            .flex_1()
                                            .overflow_y_scroll()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .children(env_ed.drafts.iter().enumerate().map(
                                                |(idx, draft)| {
                                                    let did = draft.profile.id.clone();
                                                    let did_click = did.clone();
                                                    let did_act = did.clone();
                                                    let is_selected = did == env_id;
                                                    let is_active =
                                                        active_env_id.as_deref() == Some(did.as_str());
                                                    let display_name = if draft.profile.name.trim().is_empty() {
                                                        "(Unnamed)".to_string()
                                                    } else {
                                                        draft.profile.name.clone()
                                                    };
                                                    let var_count = draft.profile.variables.len();

                                                    div()
                                                        .id(ElementId::NamedInteger(
                                                            "env-mgr-profile-row".into(),
                                                            idx as u64,
                                                        ))
                                                        .flex()
                                                        .items_center()
                                                        .justify_between()
                                                        .gap_1p5()
                                                        .px_2()
                                                        .py_1p5()
                                                        .rounded(radius)
                                                        .cursor_pointer()
                                                        .bg(if is_selected {
                                                            active_bg
                                                        } else {
                                                            subtle_bg
                                                        })
                                                        .border_1()
                                                        .border_color(if is_selected {
                                                            primary_color
                                                        } else {
                                                            border
                                                        })
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            this.state.select_environment_draft(&did_click);
                                                            cx.notify();
                                                        }))
                                                        .child(
                                                            div()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .flex()
                                                                .flex_col()
                                                                .gap_0p5()
                                                                .child(
                                                                    div()
                                                                        .flex()
                                                                        .items_center()
                                                                        .gap_1p5()
                                                                        .when(draft.is_dirty, |row| {
                                                                            row.child(
                                                                                div()
                                                                                    .w(px(6.0))
                                                                                    .h(px(6.0))
                                                                                    .rounded_full()
                                                                                    .bg(warning_color)
                                                                                    .flex_shrink_0(),
                                                                            )
                                                                        })
                                                                        .child(
                                                                            div()
                                                                                .text_xs()
                                                                                .font_weight(if is_selected {
                                                                                    FontWeight::SEMIBOLD
                                                                                } else {
                                                                                    FontWeight::NORMAL
                                                                                })
                                                                                .text_color(fg_color)
                                                                                .truncate()
                                                                                .child(display_name),
                                                                        ),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .text_color(muted_fg)
                                                                        .child(format!(
                                                                            "{} var{}",
                                                                            var_count,
                                                                            if var_count == 1 { "" } else { "s" }
                                                                        )),
                                                                ),
                                                        )
                                                        .when(draft.original_path.is_some(), |row| {
                                                            row.child(
                                                                Button::new(ElementId::NamedInteger(
                                                                    "env-mgr-set-active".into(),
                                                                    idx as u64,
                                                                ))
                                                                .icon(icon(IconName::Check))
                                                                .xsmall()
                                                                .tooltip(if is_active {
                                                                    "Active environment (click to deactivate)"
                                                                } else {
                                                                    "Set as active environment"
                                                                })
                                                                .map(|b| {
                                                                    if is_active {
                                                                        b.primary()
                                                                    } else {
                                                                        b.ghost()
                                                                    }
                                                                })
                                                                .on_click(cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        cx.stop_propagation();
                                                                        if this.state.active_environment_id.as_deref()
                                                                            == Some(did_act.as_str())
                                                                        {
                                                                            this.state.set_active_environment(None);
                                                                        } else {
                                                                            this.state.set_active_environment(Some(
                                                                                did_act.clone(),
                                                                            ));
                                                                        }
                                                                        cx.notify();
                                                                    },
                                                                )),
                                                            )
                                                        })
                                                },
                                            )),
                                    ),
                            )
                            // Right pane: Active profile editor
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    // Mode switcher bar (UI Edit vs Code Editor) + Active toggle + Saved badge
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(
                                                h_flex()
                                                    .gap_1()
                                                    .p_0p5()
                                                    .rounded(radius)
                                                    .bg(subtle_bg)
                                                    .border_1()
                                                    .border_color(border)
                                                    .child({
                                                        let btn = Button::new("env-mode-ui-btn")
                                                            .label("UI Editor")
                                                            .xsmall()
                                                            .rounded(ButtonRounded::Small)
                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                this.state.set_environment_editor_mode(
                                                                    EnvironmentEditorMode::Ui,
                                                                );
                                                                cx.notify();
                                                            }));
                                                        if !is_code_mode {
                                                            btn.primary()
                                                        } else {
                                                            btn.ghost()
                                                        }
                                                    })
                                                    .child({
                                                        let btn = Button::new("env-mode-code-btn")
                                                            .label("Code Editor (TOML)")
                                                            .xsmall()
                                                            .rounded(ButtonRounded::Small)
                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                this.state.set_environment_editor_mode(
                                                                    EnvironmentEditorMode::Code,
                                                                );
                                                                cx.notify();
                                                            }));
                                                        if is_code_mode {
                                                            btn.primary()
                                                        } else {
                                                            btn.ghost()
                                                        }
                                                    }),
                                            )
                                            .child(
                                                h_flex()
                                                    .gap_2()
                                                    .when_some(last_saved_msg, |bar, msg| {
                                                        bar.child(
                                                            Tag::success()
                                                                .outline()
                                                                .xsmall()
                                                                .child(msg),
                                                        )
                                                    })
                                                    .when(is_existing, |bar| {
                                                        let eid_act = env_id.clone();
                                                        bar.child(
                                                            Button::new("env-ed-active-btn")
                                                                .icon(icon(IconName::Check))
                                                                .label(if is_active_env {
                                                                    "Active"
                                                                } else {
                                                                    "Set Active"
                                                                })
                                                                .xsmall()
                                                                .map(|b| {
                                                                    if is_active_env {
                                                                        b.primary()
                                                                    } else {
                                                                        b.outline()
                                                                    }
                                                                })
                                                                .on_click(cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        if this.state.active_environment_id.as_deref()
                                                                            == Some(eid_act.as_str())
                                                                        {
                                                                            this.state.set_active_environment(None);
                                                                        } else {
                                                                            this.state.set_active_environment(Some(
                                                                                eid_act.clone(),
                                                                            ));
                                                                        }
                                                                        cx.notify();
                                                                    },
                                                                )),
                                                        )
                                                    })
                                                    .when(is_code_mode, |bar| {
                                                        bar.child(
                                                            h_flex()
                                                                .gap_2()
                                                                .child(if has_code_error {
                                                                    Tag::danger()
                                                                        .outline()
                                                                        .xsmall()
                                                                        .child("Invalid TOML")
                                                                } else {
                                                                    Tag::success()
                                                                        .outline()
                                                                        .xsmall()
                                                                        .child("Valid TOML")
                                                                })
                                                                .child(
                                                                    Button::new("env-code-format-btn")
                                                                        .label("Format")
                                                                        .xsmall()
                                                                        .secondary()
                                                                        .rounded(ButtonRounded::Small)
                                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                                            this.state
                                                                                .format_environment_code_buffer();
                                                                            cx.notify();
                                                                        })),
                                                                ),
                                                        )
                                                    }),
                                            ),
                                    )
                            .when(!is_code_mode, |body| self.render_env_variables_body(body, cx))
                            .when(is_code_mode, |body| self.render_env_code_body(body, cx)),
                            ),
                    )
                    .footer(self.render_env_editor_footer(cx)),
            )
        })
    }
}
