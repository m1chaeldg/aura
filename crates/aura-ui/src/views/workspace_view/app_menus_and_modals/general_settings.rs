use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::keybindings::KeybindingPreset;
use crate::preferences::UpdateCheckFrequency;
use crate::services::{CURRENT_VERSION, GITHUB_REPO};
use crate::theme::{icon, subtle_surface};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_general_settings_section(
        &self,
        el: Div,
        fg: Hsla,
        muted: Hsla,
        border: Hsla,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let view_auto_save = cx.entity().clone();
        let g = &self.state.global_request_settings;
        let danger = cx.theme().danger;
        let timeout_err = self.state.global_timeout_error.clone();
        let redirects_err = self.state.global_max_redirects_error.clone();

        el.child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(border)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child("Workspace & Editor"),
                )
                .child(
                    Checkbox::new("settings-autosave-toggle")
                        .checked(self.state.auto_save_enabled)
                        .label("Auto-save modified requests to disk")
                        .small()
                        .on_click(move |_, _window, app| {
                            view_auto_save.update(app, |this, cx| {
                                this.state.auto_save_enabled = !this.state.auto_save_enabled;
                                this.save_preferences_sync();
                                cx.notify();
                            });
                        }),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(border)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child("Default Request Settings (Global)"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Fallback defaults when not set on a request or parent collection."),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(div().text_xs().text_color(fg).child("Verify SSL Certificates"))
                        .child(
                            Switch::new("global-verify-ssl-sw")
                                .checked(g.verify_ssl)
                                .small()
                                .on_change(cx.listener(|this, _, _window, cx| {
                                    this.state.global_request_settings.verify_ssl =
                                        !this.state.global_request_settings.verify_ssl;
                                    this.save_preferences_sync();
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(div().text_xs().text_color(fg).child("Follow Redirects"))
                        .child(
                            Switch::new("global-follow-redirects-sw")
                                .checked(g.follow_redirects)
                                .small()
                                .on_change(cx.listener(|this, _, _window, cx| {
                                    this.state.global_request_settings.follow_redirects =
                                        !this.state.global_request_settings.follow_redirects;
                                    this.save_preferences_sync();
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(div().text_xs().text_color(fg).child("Max Redirects (0 - 50)"))
                        .when_some(
                            self.inputs.get_input(&InputKey::GlobalSettingMaxRedirects),
                            |el, inp| el.child(div().w(px(120.0)).child(Input::new(inp).xsmall())),
                        ),
                )
                .when_some(redirects_err, |el, err| {
                    el.child(div().text_xs().text_color(danger).child(err))
                })
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap_2()
                        .child(div().text_xs().text_color(fg).child("Timeout ms (0 = unlimited)"))
                        .when_some(
                            self.inputs.get_input(&InputKey::GlobalSettingTimeout),
                            |el, inp| el.child(div().w(px(120.0)).child(Input::new(inp).xsmall())),
                        ),
                )
                .when_some(timeout_err, |el, err| {
                    el.child(div().text_xs().text_color(danger).child(err))
                }),
        )
    }

    pub(super) fn render_keybindings_settings_section(
        &self,
        el: Div,
        fg: Hsla,
        muted: Hsla,
        border: Hsla,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let active_preset = self.state.keybinding_preset;
        let surface = subtle_surface(cx);
        let mut row = h_flex().flex_wrap().gap_1p5();
        for (idx, preset) in KeybindingPreset::ALL.iter().copied().enumerate() {
            let is_sel = active_preset == preset;
            let btn = Button::new(ElementId::NamedInteger(
                "keymap-preset-btn".into(),
                idx as u64,
            ))
            .label(preset.name())
            .xsmall()
            .rounded(ButtonRounded::Small)
            .on_click(cx.listener(move |this, _, _window, cx| {
                this.state.set_keybinding_preset(preset);
                this.save_preferences_sync();
                cx.notify();
            }));
            row = row.child(if is_sel { btn.primary() } else { btn.outline() });
        }

        let categories = ["Request & Tabs", "Layout & Views", "Sidebar & Items"];
        let all_actions = active_preset.all_shortcuts();

        let mut container = el.child(
            v_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(border)
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child("Keymap Preset"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("Choose a keyboard shortcut preset matching your preferred editor or API client."),
                )
                .child(row),
        );

        for cat_name in categories {
            let cat_actions: Vec<_> = all_actions
                .iter()
                .filter(|(action, _)| action.category() == cat_name)
                .map(|(action, _)| *action)
                .collect();

            if cat_actions.is_empty() {
                continue;
            }

            container = container.child(
                v_flex()
                    .w_full()
                    .min_w_0()
                    .gap_2()
                    .p_3()
                    .rounded(radius)
                    .border_1()
                    .border_color(border)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(cat_name),
                    )
                    .children(cat_actions.into_iter().map(|action| {
                        let shortcut = active_preset.display_shortcut(action);
                        let keys: Vec<String> =
                            shortcut.split('+').map(|k| k.trim().to_string()).collect();

                        h_flex()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .gap_3()
                            .px_2p5()
                            .py_1p5()
                            .rounded(radius)
                            .bg(surface)
                            .border_1()
                            .border_color(border)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(fg)
                                            .child(action.title()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(action.description()),
                                    ),
                            )
                            .child(
                                h_flex().flex_shrink_0().gap_1().items_center().children(
                                    keys.into_iter().map(|k| {
                                        div()
                                            .px_1p5()
                                            .py_0p5()
                                            .rounded(px(4.0))
                                            .bg(cx.theme().background)
                                            .border_1()
                                            .border_color(border)
                                            .font_family("monospace")
                                            .text_xs()
                                            .text_color(fg)
                                            .child(k)
                                    }),
                                ),
                            )
                    })),
            );
        }

        container
    }

    pub(super) fn render_updates_settings_section(
        &self,
        el: Div,
        fg: Hsla,
        muted: Hsla,
        border: Hsla,
        radius: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let freq = self.state.update_check_frequency;
        let last_check = self
            .state
            .last_update_check_epoch
            .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
            .map(|dt| dt.format("%Y-%m-%d %H:%M UTC").to_string())
            .unwrap_or_else(|| "Never".to_string());

        let mut row = h_flex().flex_wrap().gap_1p5();
        for (idx, option) in UpdateCheckFrequency::ALL.iter().copied().enumerate() {
            let is_sel = freq == option;
            let btn = Button::new(ElementId::NamedInteger(
                "update-freq-btn".into(),
                idx as u64,
            ))
            .label(option.label())
            .xsmall()
            .rounded(ButtonRounded::Small)
            .on_click(cx.listener(move |this, _, _window, cx| {
                this.state.update_check_frequency = option;
                this.save_preferences_sync();
                cx.notify();
            }));
            row = row.child(if is_sel { btn.primary() } else { btn.outline() });
        }

        el.child(
            v_flex()
                .gap_2()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(border)
                .child(
                    h_flex()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("GitHub Release Auto-Update"),
                        )
                        .child(
                            Tag::secondary()
                                .xsmall()
                                .child(format!("v{CURRENT_VERSION}")),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(format!(
                            "Checks github.com/{GITHUB_REPO}/releases. Last checked: {last_check}"
                        )),
                )
                .child(row)
                .child(
                    h_flex()
                        .pt_1()
                        .gap_2()
                        .items_center()
                        .child(
                            Checkbox::new("settings-include-prereleases")
                                .checked(self.state.include_prereleases)
                                .label("Include pre-release builds (alpha, beta, rc)")
                                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                    this.state.include_prereleases = *checked;
                                    this.save_preferences_sync();
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    h_flex().pt_1().child(
                        Button::new("settings-check-updates-now")
                            .icon(icon(IconName::RefreshCw))
                            .label(if self.state.update_checking {
                                "Checking..."
                            } else {
                                "Check for Updates Now"
                            })
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _window, cx| {
                                this.spawn_check_for_updates(true, cx);
                            })),
                    ),
                )
                .when_some(
                    self.state.update_status_message.clone(),
                    |el, msg| el.child(div().text_xs().text_color(muted).child(msg)),
                ),
        )
    }
}
