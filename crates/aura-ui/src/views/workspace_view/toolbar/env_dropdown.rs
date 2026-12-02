use crate::theme::icon;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable, ThemeStyled as _};

impl AuraWorkspaceView {
    pub(super) fn render_env_selector_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let active_env_label = self
            .state
            .active_environment()
            .map(|e| e.name.as_str())
            .unwrap_or("No Env");
        let is_env_open = self.state.is_env_dropdown_open;
        let active_env_id = self.state.active_environment_id.clone();
        let env_list: Vec<(String, String)> = self
            .state
            .environments
            .iter()
            .map(|(_, e)| (e.id.clone(), e.name.clone()))
            .collect();

        div()
            .relative()
            .child(
                Button::new("env-selector-dropdown-btn")
                    .icon(icon(IconName::Globe))
                    .label(active_env_label.to_string())
                    .dropdown_caret(true)
                    .small()
                    .outline()
                    .rounded(ButtonRounded::Medium)
                    .tooltip("Select active environment profile")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.state.toggle_env_dropdown();
                        cx.notify();
                    })),
            )
            .when(is_env_open, |el| {
                let menu =
                    div()
                        .id("env-selector-dropdown-menu")
                        .popover_style(cx)
                        .absolute()
                        .top_full()
                        .right_0()
                        .mt_1()
                        .w(px(220.0))
                        .p_1()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .on_mouse_down_out(cx.listener(|this, _, _window, cx| {
                            this.state.close_env_dropdown();
                            cx.notify();
                        }))
                        .child({
                            let is_none = active_env_id.is_none();
                            ListItem::new("env-opt-none")
                                .selected(is_none)
                                .px_2()
                                .py_1()
                                .rounded(cx.theme().radius)
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.set_active_environment(None);
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .w_full()
                                        .text_xs()
                                        .child(
                                            div()
                                                .text_color(cx.theme().muted_foreground)
                                                .child("No Environment"),
                                        )
                                        .when(is_none, |el| {
                                            el.child(
                                                icon(IconName::Check)
                                                    .xsmall()
                                                    .text_color(cx.theme().primary),
                                            )
                                        }),
                                )
                        })
                        .children(env_list.into_iter().enumerate().map(|(idx, (eid, ename))| {
                            let is_sel = active_env_id.as_deref() == Some(eid.as_str());
                            let eid_click = eid.clone();
                            let eid_edit = eid.clone();
                            ListItem::new(ElementId::NamedInteger("env-opt".into(), idx as u64))
                                .selected(is_sel)
                                .px_2()
                                .py_1()
                                .rounded(cx.theme().radius)
                                .on_click(cx.listener(move |this, _, _window, cx| {
                                    this.state.set_active_environment(Some(eid_click.clone()));
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .w_full()
                                        .gap_1()
                                        .text_xs()
                                        .child(
                                            h_flex()
                                                .flex_1()
                                                .min_w_0()
                                                .gap_1p5()
                                                .when(is_sel, |el| {
                                                    el.child(
                                                        icon(IconName::Check)
                                                            .xsmall()
                                                            .text_color(cx.theme().primary),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .text_color(if is_sel {
                                                            cx.theme().foreground
                                                        } else {
                                                            cx.theme().muted_foreground
                                                        })
                                                        .truncate()
                                                        .child(ename),
                                                ),
                                        )
                                        .child(
                                            Button::new(ElementId::NamedInteger(
                                                "env-opt-edit".into(),
                                                idx as u64,
                                            ))
                                            .icon(icon(IconName::SlidersHorizontal))
                                            .xsmall()
                                            .ghost()
                                            .tooltip("Edit environment")
                                            .on_click(cx.listener(move |this, _, _window, cx| {
                                                cx.stop_propagation();
                                                this.state.open_environment_editor(&eid_edit);
                                                cx.notify();
                                            })),
                                        ),
                                )
                        }))
                        .child(Separator::horizontal().my_1())
                        .child(
                            ListItem::new("env-opt-manage")
                                .px_2()
                                .py_1()
                                .rounded(cx.theme().radius)
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.open_environment_manager(None);
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .gap_1p5()
                                        .text_xs()
                                        .text_color(cx.theme().foreground)
                                        .child(icon(IconName::SlidersHorizontal).xsmall())
                                        .child("Manage Environments..."),
                                ),
                        )
                        .child(
                            ListItem::new("env-opt-new")
                                .px_2()
                                .py_1()
                                .rounded(cx.theme().radius)
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.open_new_environment_editor();
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .gap_1p5()
                                        .text_xs()
                                        .text_color(cx.theme().primary)
                                        .child(icon(IconName::Plus).xsmall())
                                        .child("New Environment..."),
                                ),
                        );
                el.child(deferred(menu).with_priority(1))
            })
    }
}
