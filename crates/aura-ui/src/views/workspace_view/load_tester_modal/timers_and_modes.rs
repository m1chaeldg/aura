use super::super::AuraWorkspaceView;
use crate::app_state::LoadThinkMode;
use crate::input_registry::InputKey;
use aura_engine::LoadProfileMode;
use aura_sync::LoadTargetScope;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_load_target_and_modes(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        running: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let mode = self.state.load_profile_mode;
        let scope = &self.state.load_target_scope;
        let folders = self.state.workspace_folder_options();
        let has_ws = self.state.workspace_store.workspace_root.is_some();
        let env_label = self
            .state
            .load_env_override
            .clone()
            .unwrap_or_else(|| "Active Workspace Env".to_string());

        v_flex()
            .gap_2()
            .p_2()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .flex_wrap()
                            .child(div().text_xs().text_color(muted).child("Target Scope:"))
                            .child({
                                let b = Button::new("load-scope-active")
                                    .label("Active Request")
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .disabled(running)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.load_target_scope =
                                            LoadTargetScope::ActiveRequest;
                                        this.state.load_use_collection = false;
                                        this.state.load_scope_dropdown_open = false;
                                        cx.notify();
                                    }));
                                if matches!(scope, LoadTargetScope::ActiveRequest) {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            })
                            .child({
                                let b = Button::new("load-scope-workspace")
                                    .label("Entire Workspace")
                                    .xsmall()
                                    .rounded(ButtonRounded::Small)
                                    .disabled(running || !has_ws)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.load_target_scope = LoadTargetScope::Workspace;
                                        this.state.load_use_collection = true;
                                        this.state.load_scope_dropdown_open = false;
                                        this.spawn_refresh_load_workspace_data(cx);
                                    }));
                                if matches!(scope, LoadTargetScope::Workspace) {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            })
                            .when(!folders.is_empty(), |el| {
                                let folder_btn_label = match scope {
                                    LoadTargetScope::Folder { relative_path } => {
                                        format!("Folder: {relative_path}")
                                    }
                                    _ => "Pick Folder...".to_string(),
                                };
                                let is_folder = matches!(scope, LoadTargetScope::Folder { .. });
                                el.child({
                                    let b = Button::new("load-scope-folder-btn")
                                        .label(folder_btn_label)
                                        .xsmall()
                                        .rounded(ButtonRounded::Small)
                                        .disabled(running)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.load_scope_dropdown_open =
                                                !this.state.load_scope_dropdown_open;
                                            cx.notify();
                                        }));
                                    if is_folder {
                                        b.primary()
                                    } else {
                                        b.outline()
                                    }
                                })
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(div().text_xs().text_color(muted).child("Env:"))
                            .child(
                                Button::new("load-env-pick-btn")
                                    .label(env_label)
                                    .xsmall()
                                    .outline()
                                    .disabled(running)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.load_env_dropdown_open =
                                            !this.state.load_env_dropdown_open;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .when(
                self.state.load_scope_dropdown_open && !folders.is_empty(),
                |el| {
                    el.child(
                        h_flex()
                            .gap_1()
                            .flex_wrap()
                            .p_1p5()
                            .rounded(radius)
                            .bg(cx.theme().background)
                            .border_1()
                            .border_color(border)
                            .children(folders.iter().enumerate().map(|(i, (rel, label))| {
                                let rel_clone = rel.clone();
                                Button::new(ElementId::NamedInteger(
                                    "load-folder-opt".into(),
                                    i as u64,
                                ))
                                .label(label.clone())
                                .xsmall()
                                .outline()
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.load_target_scope = LoadTargetScope::Folder {
                                            relative_path: rel_clone.clone(),
                                        };
                                        this.state.load_use_collection = true;
                                        this.state.load_scope_dropdown_open = false;
                                        this.spawn_refresh_load_workspace_data(cx);
                                    },
                                ))
                            })),
                    )
                },
            )
            .when(self.state.load_env_dropdown_open, |el| {
                el.child(
                    h_flex()
                        .gap_1()
                        .flex_wrap()
                        .p_1p5()
                        .rounded(radius)
                        .bg(cx.theme().background)
                        .border_1()
                        .border_color(border)
                        .child(
                            Button::new("load-env-active-opt")
                                .label("Active Workspace Env")
                                .xsmall()
                                .outline()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.load_env_override = None;
                                    this.state.load_env_dropdown_open = false;
                                    cx.notify();
                                })),
                        )
                        .children(self.state.environments.iter().enumerate().map(|(i, env)| {
                            let name = env.1.name.clone();
                            Button::new(ElementId::NamedInteger("load-env-opt".into(), i as u64))
                                .label(name.clone())
                                .xsmall()
                                .outline()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.load_env_override = Some(name.clone());
                                    this.state.load_env_dropdown_open = false;
                                    cx.notify();
                                }))
                        })),
                )
            })
            .child(
                h_flex()
                    .gap_1p5()
                    .flex_wrap()
                    .items_center()
                    .child(div().text_xs().text_color(fg).child("Thread Group:"))
                    .children(LoadProfileMode::ALL.into_iter().map(|m| {
                        let active = mode == m;
                        let b =
                            Button::new(ElementId::Name(format!("load-mode-{}", m.label()).into()))
                                .label(m.label())
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .disabled(running)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.load_profile_mode = m;
                                    cx.notify();
                                }));
                        if active {
                            b.primary()
                        } else {
                            b.outline()
                        }
                    })),
            )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_load_timers_and_controllers(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        running: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let think_mode = self.state.load_think_mode;
        let barrier_on = self.state.load_barrier_enabled;
        let weighted_on = self.state.load_weighted_routing;

        let view_barrier = cx.entity().clone();
        let view_weighted = cx.entity().clone();

        v_flex()
            .gap_2()
            .p_2()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(div().text_xs().text_color(fg).child("Think-Time:"))
                            .children(LoadThinkMode::ALL.into_iter().map(|tm| {
                                let active = think_mode == tm;
                                let b = Button::new(ElementId::Name(
                                    format!("think-{}", tm.label()).into(),
                                ))
                                .label(tm.label())
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .disabled(running)
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.load_think_mode = tm;
                                        cx.notify();
                                    },
                                ));
                                if active {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            }))
                            .when(think_mode != LoadThinkMode::None, |el| {
                                el.child(div().w(px(72.0)).when_some(
                                    self.inputs.get_input(&InputKey::LoadThinkA),
                                    |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                ))
                                .child(div().text_xs().text_color(muted).child(
                                    if think_mode == LoadThinkMode::Uniform {
                                        ".."
                                    } else {
                                        "±"
                                    },
                                ))
                                .child(div().w(px(72.0)).when_some(
                                    self.inputs.get_input(&InputKey::LoadThinkB),
                                    |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                ))
                                .child(div().text_xs().text_color(muted).child("ms"))
                            }),
                    )
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(
                                Switch::new("load-barrier-sw")
                                    .checked(barrier_on)
                                    .small()
                                    .on_change(move |_, _, app| {
                                        view_barrier.update(app, |this, cx| {
                                            this.state.load_barrier_enabled =
                                                !this.state.load_barrier_enabled;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(div().text_xs().text_color(fg).child("Sync Barrier VUs:"))
                            .child(div().w(px(62.0)).when_some(
                                self.inputs.get_input(&InputKey::LoadBarrierGroupSize),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(div().text_xs().text_color(muted).child("Timeout ms:"))
                            .child(div().w(px(72.0)).when_some(
                                self.inputs.get_input(&InputKey::LoadBarrierTimeoutMs),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            )),
                    ),
            )
            .child(
                h_flex().justify_between().gap_2().child(
                    h_flex()
                        .gap_1p5()
                        .items_center()
                        .child(
                            Switch::new("load-weighted-sw")
                                .checked(weighted_on)
                                .small()
                                .on_change(move |_, _, app| {
                                    view_weighted.update(app, |this, cx| {
                                        this.state.load_weighted_routing =
                                            !this.state.load_weighted_routing;
                                        cx.notify();
                                    });
                                }),
                        )
                        .child(div().text_xs().text_color(fg).child(
                            "Weighted Distribution (uses Wt% per request in Requests & Flow tab)",
                        )),
                ),
            )
    }
}
