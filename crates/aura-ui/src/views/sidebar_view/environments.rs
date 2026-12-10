use super::SidebarEnvAction;
use crate::app_state::AuraAppState;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Sizable};

pub(super) fn render_environments_section<V: 'static>(
    state: &AuraAppState,
    cx: &mut Context<V>,
    on_env_action: impl Fn(&mut V, SidebarEnvAction, &mut Window, &mut Context<V>) + 'static + Copy,
) -> impl IntoElement {
    let sidebar_bg = cx.theme().sidebar;
    let sidebar_border = cx.theme().sidebar_border;
    let sidebar_fg = cx.theme().sidebar_foreground;
    let text_muted = cx.theme().muted_foreground;
    let green_color = cx.theme().success;
    let active_bg = cx.theme().list_active;
    let hover_bg = cx.theme().list_hover;
    let primary_color = cx.theme().primary;

    let has_clip = state.clipboard_environment.is_some();
    let active_env_id = state.active_environment_id.clone();
    let active_col_name = state
        .workspace_store
        .active_collection()
        .map(|c| c.name.trim())
        .filter(|n| !n.is_empty())
        .map(str::to_string);
    let envs: Vec<(String, String, usize)> = state
        .environments
        .iter()
        .map(|(_, e)| (e.id.clone(), e.name.clone(), e.variables.len()))
        .collect();
    let env_header_label = match active_col_name {
        Some(col_name) => format!("ENVIRONMENTS · {} ({})", col_name, envs.len()),
        None => format!("ENVIRONMENTS ({})", envs.len()),
    };

    div()
        .flex_shrink_0()
        .border_t_1()
        .border_color(sidebar_border)
        .px_2()
        .py_2()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_1()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(text_muted)
                        .truncate()
                        .child(env_header_label),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .when(has_clip, |el| {
                            el.child(
                                Button::new("sidebar-env-paste-btn")
                                    .label("Paste")
                                    .xsmall()
                                    .ghost()
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_env_action(this, SidebarEnvAction::Paste, window, cx);
                                    })),
                            )
                        })
                        .child(
                            Button::new("sidebar-env-new-btn")
                                .icon(icon(IconName::Plus))
                                .xsmall()
                                .ghost()
                                .tooltip("New Environment")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_env_action(this, SidebarEnvAction::New, window, cx);
                                })),
                        ),
                ),
        )
        .when(envs.is_empty(), |el| {
            el.child(
                div()
                    .px_1()
                    .text_xs()
                    .text_color(text_muted)
                    .child("No environments yet"),
            )
        })
        .child(
            div()
                .max_h(px(140.0))
                .id("sidebar-envs-scroll")
                .w_full()
                .min_w_0()
                .overflow_y_scrollbar()
                .flex()
                .flex_col()
                .gap_0p5()
                .children(
                    envs.into_iter()
                        .enumerate()
                        .map(|(idx, (eid, ename, var_count))| {
                            let is_active = active_env_id.as_deref() == Some(eid.as_str());
                            let eid_edit = eid.clone();
                            let eid_act = eid.clone();
                            let eid_dup = eid.clone();
                            let eid_copy = eid.clone();
                            let eid_del = eid.clone();

                            div()
                                .id(ElementId::NamedInteger(
                                    "sidebar-env-row".into(),
                                    idx as u64,
                                ))
                                .flex()
                                .items_center()
                                .justify_between()
                                .px_1p5()
                                .py_0p5()
                                .rounded(cx.theme().radius)
                                .bg(if is_active { active_bg } else { sidebar_bg })
                                .hover(move |s| s.bg(hover_bg))
                                .child(
                                    div()
                                        .id(ElementId::NamedInteger(
                                            "sidebar-env-edit".into(),
                                            idx as u64,
                                        ))
                                        .flex()
                                        .items_center()
                                        .gap_1p5()
                                        .flex_1()
                                        .min_w_0()
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            on_env_action(
                                                this,
                                                SidebarEnvAction::Edit(eid_edit.clone()),
                                                window,
                                                cx,
                                            );
                                        }))
                                        .child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(
                                            if is_active {
                                                green_color
                                            } else {
                                                text_muted.opacity(0.45)
                                            },
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if is_active {
                                                    primary_color
                                                } else {
                                                    sidebar_fg
                                                })
                                                .truncate()
                                                .child(format!("{ename} ({var_count})")),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_0p5()
                                        .child(
                                            Button::new(ElementId::NamedInteger(
                                                "sidebar-env-act".into(),
                                                idx as u64,
                                            ))
                                            .label(if is_active { "●" } else { "○" })
                                            .xsmall()
                                            .ghost()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                on_env_action(
                                                    this,
                                                    SidebarEnvAction::Activate(eid_act.clone()),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                        )
                                        .child(
                                            Button::new(ElementId::NamedInteger(
                                                "sidebar-env-dup".into(),
                                                idx as u64,
                                            ))
                                            .label("⧉")
                                            .xsmall()
                                            .ghost()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                on_env_action(
                                                    this,
                                                    SidebarEnvAction::Duplicate(eid_dup.clone()),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                        )
                                        .child(
                                            Button::new(ElementId::NamedInteger(
                                                "sidebar-env-copy".into(),
                                                idx as u64,
                                            ))
                                            .label("⎘")
                                            .xsmall()
                                            .ghost()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                on_env_action(
                                                    this,
                                                    SidebarEnvAction::Copy(eid_copy.clone()),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                        )
                                        .child(
                                            Button::new(ElementId::NamedInteger(
                                                "sidebar-env-del".into(),
                                                idx as u64,
                                            ))
                                            .label("×")
                                            .xsmall()
                                            .ghost()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                on_env_action(
                                                    this,
                                                    SidebarEnvAction::Delete(eid_del.clone()),
                                                    window,
                                                    cx,
                                                );
                                            })),
                                        ),
                                )
                        }),
                ),
        )
}
