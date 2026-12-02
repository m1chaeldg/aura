use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::keybindings::KeybindingPreset;
use crate::preferences::UpdateCheckFrequency;
use crate::services::{CURRENT_VERSION, GITHUB_REPO};
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::input::Input;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_settings_modal(&self, el: Div, cx: &mut Context<Self>) -> Div {
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let border = cx.theme().border;
        let radius = cx.theme().radius;

        el.when(self.state.is_settings_modal_open, |el| {
            let view_close = cx.entity().clone();
            let view_auto_save = cx.entity().clone();
            let freq = self.state.update_check_frequency;
            let last_check = self
                .state
                .last_update_check_epoch
                .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0))
                .map(|dt| dt.format("%Y-%m-%d %H:%M UTC").to_string())
                .unwrap_or_else(|| "Never".to_string());

            el.child(
                Dialog::new(cx)
                    .w(px(480.0))
                    .title("Settings & Auto-Update")
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.is_settings_modal_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        v_flex()
                            .gap_3()
                            .child(
                                h_flex()
                                    .gap_1p5()
                                    .child({
                                        let btn = Button::new("settings-tab-general")
                                            .label("General & Updates")
                                            .xsmall()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(|this, _, _window, cx| {
                                                this.state.settings_tab_ai = false;
                                                cx.notify();
                                            }));
                                        if !self.state.settings_tab_ai {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        }
                                    })
                                    .child({
                                        let btn = Button::new("settings-tab-ai")
                                            .label("AI & Agents")
                                            .xsmall()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(|this, _, _window, cx| {
                                                this.state.settings_tab_ai = true;
                                                cx.notify();
                                            }));
                                        if self.state.settings_tab_ai {
                                            btn.primary()
                                        } else {
                                            btn.outline()
                                        }
                                    }),
                            )
                            .when(self.state.settings_tab_ai, |el| {
                                self.render_ai_settings_section(el, fg, muted, border, radius, cx)
                            })
                            .when(!self.state.settings_tab_ai, |el| {
                                el.child(
                                v_flex()
                                    .gap_1p5()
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
                                                    this.state.auto_save_enabled =
                                                        !this.state.auto_save_enabled;
                                                    this.save_preferences_sync();
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .pt_1()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child("Keymap Preset"),
                                            )
                                            .child({
                                                let active_preset = self.state.keybinding_preset;
                                                let mut row = h_flex().flex_wrap().gap_1p5();
                                                for (idx, preset) in
                                                    KeybindingPreset::ALL.iter().copied().enumerate()
                                                {
                                                    let is_sel = active_preset == preset;
                                                    let btn = Button::new(ElementId::NamedInteger(
                                                        "keymap-preset-btn".into(),
                                                        idx as u64,
                                                    ))
                                                    .label(preset.name())
                                                    .xsmall()
                                                    .rounded(ButtonRounded::Small)
                                                    .on_click(cx.listener(
                                                        move |this, _, _window, cx| {
                                                            this.state.set_keybinding_preset(preset);
                                                            this.save_preferences_sync();
                                                            cx.notify();
                                                        },
                                                    ));
                                                    row = row.child(if is_sel {
                                                        btn.primary()
                                                    } else {
                                                        btn.outline()
                                                    });
                                                }
                                                row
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
                                    .child({
                                        let mut row = h_flex().flex_wrap().gap_1p5();
                                        for (idx, option) in
                                            UpdateCheckFrequency::ALL.iter().copied().enumerate()
                                        {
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
                                            row = row.child(if is_sel {
                                                btn.primary()
                                            } else {
                                                btn.outline()
                                            });
                                        }
                                        row
                                    })
                                    .when_some(
                                        self.state.update_status_message.clone(),
                                        |el, msg| {
                                            el.child(div().text_xs().text_color(muted).child(msg))
                                        },
                                    ),
                            )
                            .child({
                                let g = &self.state.global_request_settings;
                                let danger = cx.theme().danger;
                                let timeout_err = self.state.global_timeout_error.clone();
                                let redirects_err = self.state.global_max_redirects_error.clone();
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
                                    })
                            })
                            }),
                    )
                    .footer(
                        DialogFooter::new()
                            .child(
                                Button::new("settings-check-updates-now")
                                    .icon(icon(IconName::RefreshCw))
                                    .label(if self.state.update_checking {
                                        "Checking..."
                                    } else {
                                        "Check for Updates Now"
                                    })
                                    .small()
                                    .outline()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.spawn_check_for_updates(true, cx);
                                    })),
                            )
                            .child(
                                Button::new("settings-close-btn")
                                    .label("Done")
                                    .small()
                                    .primary()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.state.is_settings_modal_open = false;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
        })
    }
}
