//! Modular JMeter-style Load Testing & Collection Runner UI modal
//! organized into Setup & Scope, Requests & Flow, and Results & Charts tabs.

mod setup_fields;
mod timers_and_modes;

use super::AuraWorkspaceView;
use crate::app_state::LoadModalTab;
use crate::input_registry::InputKey;
use crate::theme::{icon, subtle_surface};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::input::Input;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_load_tester_modal(&self, el: Div, cx: &mut Context<Self>) -> Div {
        if !self.state.is_load_tester_modal_open {
            return el;
        }

        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let radius = cx.theme().radius;
        let surface = subtle_surface(cx);
        let running = self.state.load_is_running;
        let active_tab = self.state.load_modal_tab;

        el.child(
            Dialog::new(cx)
                .w(px(940.0))
                .title("Load Tester & Workspace Runner (JMeter Profiles)")
                .on_close({
                    let view = cx.entity().clone();
                    move |_, _, app| {
                        view.update(app, |this, cx| {
                            this.state.is_load_tester_modal_open = false;
                            cx.notify();
                        });
                    }
                })
                .child(
                    v_flex()
                        .gap_2()
                        .max_h(px(660.0))
                        .child(self.render_load_header_and_tabs(
                            border, muted, fg, radius, surface, running, cx,
                        ))
                        .when_some(self.state.load_error.clone(), |d, err| {
                            d.child(div().text_xs().text_color(cx.theme().red).child(err))
                        })
                        .child(match active_tab {
                            LoadModalTab::SetupAndScope => v_flex()
                                .id("load-setup-scroll")
                                .gap_2()
                                .max_h(px(540.0))
                                .overflow_y_scroll()
                                .child(self.render_load_target_and_modes(
                                    border, muted, fg, radius, surface, running, cx,
                                ))
                                .child(self.render_load_profile_fields(
                                    border, muted, fg, radius, surface, running, cx,
                                ))
                                .child(self.render_load_throughput_bar(
                                    border, muted, fg, radius, surface, cx,
                                ))
                                .child(self.render_load_timers_and_controllers(
                                    border, muted, fg, radius, surface, running, cx,
                                ))
                                .child(self.render_load_data_and_sla_bar(
                                    border, muted, fg, radius, surface, running, cx,
                                ))
                                .into_any_element(),
                            LoadModalTab::RequestsAndFlow => self
                                .render_load_requests_panel(border, muted, fg, radius, running, cx)
                                .into_any_element(),
                            LoadModalTab::ResultsAndCharts => self
                                .render_load_results_section(border, muted, fg, radius, cx)
                                .into_any_element(),
                        }),
                )
                .footer(
                    DialogFooter::new()
                        .child(if running {
                            Button::new("load-stop-btn")
                                .icon(icon(IconName::Square))
                                .label("Stop Load Test")
                                .danger()
                                .small()
                                .rounded(ButtonRounded::Medium)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.stop_load_test(cx);
                                }))
                        } else {
                            Button::new("load-start-btn")
                                .icon(icon(IconName::Play))
                                .label("Start Load Test")
                                .success()
                                .small()
                                .rounded(ButtonRounded::Medium)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.spawn_start_load_test(cx);
                                }))
                        })
                        .child(
                            Button::new("load-close-btn")
                                .label("Close")
                                .outline()
                                .small()
                                .rounded(ButtonRounded::Medium)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.is_load_tester_modal_open = false;
                                    cx.notify();
                                })),
                        ),
                ),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_load_header_and_tabs(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        running: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let active_tab = self.state.load_modal_tab;
        let has_ws = self.state.workspace_store.workspace_root.is_some();

        v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .child(
                        h_flex()
                            .gap_1p5()
                            .children(LoadModalTab::ALL.into_iter().map(|tab| {
                                let active = active_tab == tab;
                                let label = if tab == LoadModalTab::RequestsAndFlow {
                                    let inc = self
                                        .state
                                        .load_discovered_requests
                                        .iter()
                                        .filter(|r| r.included)
                                        .count();
                                    format!("{} ({inc})", tab.label())
                                } else {
                                    tab.label().to_string()
                                };
                                let b = Button::new(ElementId::Name(
                                    format!("load-mtab-{}", tab.label()).into(),
                                ))
                                .label(label)
                                .xsmall()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.state.load_modal_tab = tab;
                                        cx.notify();
                                    },
                                ));
                                if active {
                                    b.primary()
                                } else {
                                    b.outline()
                                }
                            })),
                    )
                    .child(Tag::secondary().small().child(if running {
                        format!(
                            "Running ({} samples)...",
                            self.state.load_live_records.len()
                        )
                    } else {
                        "Idle".to_string()
                    })),
            )
            // Workspace Load Profile bar
            .child(
                h_flex()
                    .justify_between()
                    .gap_2()
                    .p_2()
                    .rounded(radius)
                    .bg(surface)
                    .border_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .gap_1p5()
                            .items_center()
                            .child(div().text_xs().text_color(muted).child("Profile:"))
                            .child(div().w(px(180.0)).when_some(
                                self.inputs.get_input(&InputKey::LoadProfileName),
                                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                            ))
                            .child(
                                Button::new("load-profile-save-btn")
                                    .icon(icon(IconName::Save))
                                    .label("Save")
                                    .xsmall()
                                    .secondary()
                                    .disabled(running || !has_ws)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.spawn_save_load_profile(cx);
                                    })),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap_1()
                            .items_center()
                            .flex_wrap()
                            .child(div().text_xs().text_color(muted).child(
                                if self.state.load_saved_profiles.is_empty() {
                                    "No saved profiles".to_string()
                                } else {
                                    "Saved:".to_string()
                                },
                            ))
                            .children(
                                self.state
                                    .load_saved_profiles
                                    .iter()
                                    .take(5)
                                    .enumerate()
                                    .map(|(i, p)| {
                                        let prof = p.clone();
                                        let del_name = p.name.clone();
                                        let active = p.name.eq_ignore_ascii_case(
                                            self.state.load_profile_name_str.trim(),
                                        );
                                        h_flex()
                                            .gap_0p5()
                                            .items_center()
                                            .child({
                                                let b = Button::new(ElementId::NamedInteger(
                                                    "load-prof-pick".into(),
                                                    i as u64,
                                                ))
                                                .label(p.name.clone())
                                                .xsmall()
                                                .rounded(ButtonRounded::Small)
                                                .disabled(running)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.state.apply_workspace_load_profile(&prof);
                                                    this.spawn_refresh_load_workspace_data(cx);
                                                }));
                                                if active {
                                                    b.primary()
                                                } else {
                                                    b.outline()
                                                }
                                            })
                                            .child(
                                                Button::new(ElementId::NamedInteger(
                                                    "load-prof-del".into(),
                                                    i as u64,
                                                ))
                                                .icon(icon(IconName::X))
                                                .xsmall()
                                                .ghost()
                                                .disabled(running)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.spawn_delete_load_profile(
                                                        del_name.clone(),
                                                        cx,
                                                    );
                                                })),
                                            )
                                    }),
                            ),
                    )
                    .when(!has_ws, |el| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(fg)
                                .child("Open a workspace to save profiles"),
                        )
                    }),
            )
    }
}
