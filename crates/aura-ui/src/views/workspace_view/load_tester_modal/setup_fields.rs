use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::icon;
use aura_engine::LoadProfileMode;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{h_flex, v_flex, Sizable};

impl AuraWorkspaceView {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_load_profile_fields(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        running: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let box_el = v_flex()
            .gap_2()
            .p_2p5()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border);

        match self.state.load_profile_mode {
            LoadProfileMode::FixedIterations => box_el.child(
                h_flex()
                    .gap_2()
                    .child(self.render_labeled_input(
                        "Total Iterations",
                        &InputKey::LoadIterations,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Virtual Users (VUs)",
                        &InputKey::LoadConcurrency,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Ramp-Up (secs)",
                        &InputKey::LoadRampUpSecs,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Delay / Req (ms)",
                        &InputKey::LoadDelayMs,
                        muted,
                        fg,
                    )),
            ),
            LoadProfileMode::Duration => box_el.child(
                h_flex()
                    .gap_2()
                    .child(self.render_labeled_input(
                        "Virtual Users (VUs)",
                        &InputKey::LoadConcurrency,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Duration (secs)",
                        &InputKey::LoadDurationSecs,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Delay / Req (ms)",
                        &InputKey::LoadDelayMs,
                        muted,
                        fg,
                    )),
            ),
            LoadProfileMode::RampUpDown => box_el.child(
                h_flex()
                    .gap_2()
                    .child(self.render_labeled_input(
                        "Target VUs",
                        &InputKey::LoadConcurrency,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Ramp-Up (secs)",
                        &InputKey::LoadRampUpSecs,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Total Duration (s)",
                        &InputKey::LoadDurationSecs,
                        muted,
                        fg,
                    ))
                    .child(self.render_labeled_input(
                        "Ramp-Down (secs)",
                        &InputKey::LoadRampDownSecs,
                        muted,
                        fg,
                    )),
            ),
            LoadProfileMode::SteppedStages => box_el
                .child(
                    h_flex()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child("Multi-Stage Spike Schedule (executed sequentially):"),
                        )
                        .child(
                            h_flex()
                                .gap_1p5()
                                .child(
                                    Button::new("load-spike-preset-btn")
                                        .label("Spike Preset (5 -> 25 -> 5)")
                                        .xsmall()
                                        .outline()
                                        .disabled(running)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.load_stages = vec![
                                                ("5".into(), "5".into()),
                                                ("25".into(), "10".into()),
                                                ("5".into(), "5".into()),
                                            ];
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    Button::new("load-add-stage-btn")
                                        .icon(icon(IconName::Plus))
                                        .label("Add Stage")
                                        .xsmall()
                                        .secondary()
                                        .disabled(running)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.load_stages.push(("10".into(), "10".into()));
                                            cx.notify();
                                        })),
                                ),
                        ),
                )
                .children(self.state.load_stages.iter().enumerate().map(|(idx, _)| {
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .w(px(64.0))
                                .text_xs()
                                .text_color(muted)
                                .child(format!("Stage {}:", idx + 1)),
                        )
                        .child(div().w(px(110.0)).when_some(
                            self.inputs.get_input(&InputKey::LoadStageVus(idx)),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ))
                        .child(div().text_xs().text_color(muted).child("VUs for"))
                        .child(div().w(px(110.0)).when_some(
                            self.inputs.get_input(&InputKey::LoadStageDurationSecs(idx)),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ))
                        .child(div().text_xs().text_color(muted).child("secs"))
                        .child(
                            Button::new(ElementId::NamedInteger(
                                "load-del-stage".into(),
                                idx as u64,
                            ))
                            .icon(icon(IconName::X))
                            .xsmall()
                            .ghost()
                            .disabled(running || self.state.load_stages.len() <= 1)
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if this.state.load_stages.len() > 1
                                        && idx < this.state.load_stages.len()
                                    {
                                        this.state.load_stages.remove(idx);
                                        cx.notify();
                                    }
                                },
                            )),
                        )
                })),
        }
    }

    fn render_labeled_input(
        &self,
        label: &'static str,
        key: &InputKey,
        muted: Hsla,
        _fg: Hsla,
    ) -> Div {
        v_flex()
            .flex_1()
            .gap_1()
            .child(div().text_xs().text_color(muted).child(label))
            .when_some(self.inputs.get_input(key), |d, inp| {
                d.child(Input::new(inp).xsmall().w_full())
            })
    }

    pub(super) fn render_load_throughput_bar(
        &self,
        border: Hsla,
        muted: Hsla,
        fg: Hsla,
        radius: Pixels,
        surface: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        let enabled = self.state.load_target_rps_enabled;
        let view = cx.entity().clone();

        h_flex()
            .justify_between()
            .gap_3()
            .p_2()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Switch::new("load-target-rps-sw")
                            .checked(enabled)
                            .small()
                            .on_change(move |_, _, app| {
                                view.update(app, |this, cx| {
                                    this.state.load_target_rps_enabled =
                                        !this.state.load_target_rps_enabled;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(fg)
                            .child("Target Throughput Shaping (Constant Throughput Timer)"),
                    ),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div().w(px(100.0)).when_some(
                            self.inputs.get_input(&InputKey::LoadTargetRps),
                            |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                        ),
                    )
                    .child(div().text_xs().text_color(muted).child("req / sec")),
            )
    }
}
