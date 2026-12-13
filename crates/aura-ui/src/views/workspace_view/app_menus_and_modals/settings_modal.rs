use super::super::AuraWorkspaceView;
use crate::app_state::SettingsCategory;
use crate::input_registry::InputKey;
use crate::theme::{icon, subtle_surface};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::input::Input;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    fn render_settings_category_body(
        &self,
        category: SettingsCategory,
        el: Div,
        fg: Hsla,
        muted: Hsla,
        border: Hsla,
        radius: Pixels,
        surface: Hsla,
        cx: &mut Context<Self>,
    ) -> Div {
        match category {
            SettingsCategory::General => {
                self.render_general_settings_section(el, fg, muted, border, radius, cx)
            }
            SettingsCategory::Keybindings => {
                self.render_keybindings_settings_section(el, fg, muted, border, radius, cx)
            }
            SettingsCategory::Proxy => {
                self.render_proxy_settings_section(el, fg, muted, border, radius, cx)
            }
            SettingsCategory::Security => el
                .child(self.render_keychain_section(border, muted, fg, radius, surface, cx))
                .child(self.render_vault_profiles_section(border, muted, fg, radius, surface, cx))
                .child(self.render_mtls_certs_section(border, muted, fg, radius, surface, cx)),
            SettingsCategory::Ai => {
                self.render_ai_settings_section(el, fg, muted, border, radius, cx)
            }
            SettingsCategory::Updates => {
                self.render_updates_settings_section(el, fg, muted, border, radius, cx)
            }
        }
    }

    pub(super) fn render_settings_modal(&self, el: Div, cx: &mut Context<Self>) -> Div {
        if !self.state.is_settings_modal_open {
            return el;
        }

        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let border = cx.theme().border;
        let radius = cx.theme().radius;
        let surface = subtle_surface(cx);
        let primary = cx.theme().primary;
        let view_close = cx.entity().clone();
        let query = self.state.settings_search_query.trim().to_ascii_lowercase();
        let is_searching = !query.is_empty();

        let matches_cat = |cat: SettingsCategory| -> bool {
            if query.is_empty() {
                return true;
            }
            cat.label().to_ascii_lowercase().contains(&query)
                || cat.search_keywords().contains(&query)
        };

        let matching_categories: Vec<SettingsCategory> = SettingsCategory::ALL
            .into_iter()
            .filter(|c| matches_cat(*c))
            .collect();

        el.child(
            Dialog::new(cx)
                .w(px(900.0))
                .title("Application Settings")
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
                                .gap_2()
                                .items_center()
                                .child(
                                    div().flex_1().when_some(
                                        self.inputs.get_input(&InputKey::SettingsSearch),
                                        |d, inp| d.child(Input::new(inp).xsmall().w_full()),
                                    ),
                                )
                                .when(is_searching, |h| {
                                    h.child(
                                        Button::new("settings-search-clear-btn")
                                            .icon(icon(IconName::Close))
                                            .label("Clear")
                                            .xsmall()
                                            .ghost()
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.state.settings_search_query.clear();
                                                if let Some(inp) =
                                                    this.inputs.get_input(&InputKey::SettingsSearch)
                                                {
                                                    inp.update(cx, |state, cx| {
                                                        state.set_value("", window, cx);
                                                    });
                                                }
                                                cx.notify();
                                            })),
                                    )
                                }),
                        )
                        .child(
                            h_flex()
                                .w_full()
                                .gap_3()
                                .h(px(500.0))
                                .items_start()
                                .child(
                                    v_flex()
                                        .w(px(190.0))
                                        .flex_shrink_0()
                                        .h_full()
                                        .gap_1()
                                        .p_2()
                                        .rounded(radius)
                                        .bg(surface)
                                        .border_1()
                                        .border_color(border)
                                        .children(SettingsCategory::ALL.into_iter().map(|cat| {
                                            let active =
                                                !is_searching && self.state.settings_category == cat;
                                            let matched = matches_cat(cat);
                                            let label_color = if active {
                                                fg
                                            } else if matched {
                                                muted
                                            } else {
                                                muted.opacity(0.4)
                                            };
                                            div()
                                                .id(ElementId::Name(
                                                    format!("settings-nav-{cat:?}").into(),
                                                ))
                                                .px_2p5()
                                                .py_1p5()
                                                .rounded(radius)
                                                .cursor_pointer()
                                                .bg(if active {
                                                    primary.opacity(0.16)
                                                } else {
                                                    gpui::transparent_black()
                                                })
                                                .border_1()
                                                .border_color(if active {
                                                    primary
                                                } else {
                                                    gpui::transparent_black()
                                                })
                                                .on_click(cx.listener(move |this, _, _window, cx| {
                                                    this.state.settings_category = cat;
                                                    this.state.settings_search_query.clear();
                                                    if cat == SettingsCategory::Proxy {
                                                        this.state.refresh_detected_system_proxy();
                                                    }
                                                    cx.notify();
                                                }))
                                                .child(
                                                    h_flex()
                                                        .justify_between()
                                                        .items_center()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(if active {
                                                                    FontWeight::SEMIBOLD
                                                                } else {
                                                                    FontWeight::MEDIUM
                                                                })
                                                                .text_color(label_color)
                                                                .child(cat.label()),
                                                        )
                                                        .when(is_searching && matched, |h| {
                                                            h.child(Tag::info().xsmall().child("Match"))
                                                        }),
                                                )
                                        })),
                                )
                                .child({
                                    let mut pane = v_flex()
                                        .id("settings-content-scroll")
                                        .flex_1()
                                        .min_w_0()
                                        .w_full()
                                        .h_full()
                                        .gap_3()
                                        .pr_3()
                                        .overflow_y_scroll();

                                    if is_searching {
                                        if matching_categories.is_empty() {
                                            pane = pane.child(
                                                v_flex()
                                                    .p_6()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(muted)
                                                            .child(format!(
                                                                "No settings match \"{}\"",
                                                                self.state.settings_search_query.trim()
                                                            )),
                                                    ),
                                            );
                                        } else {
                                            for cat in matching_categories {
                                                let mut group = v_flex().w_full().min_w_0().gap_2().child(
                                                    h_flex()
                                                        .gap_2()
                                                        .items_center()
                                                        .child(Tag::secondary().xsmall().child(cat.label())),
                                                );
                                                group = self.render_settings_category_body(
                                                    cat, group, fg, muted, border, radius, surface, cx,
                                                );
                                                pane = pane.child(group);
                                            }
                                        }
                                    } else {
                                        let body = self.render_settings_category_body(
                                            self.state.settings_category,
                                            v_flex().w_full().min_w_0().gap_3(),
                                            fg,
                                            muted,
                                            border,
                                            radius,
                                            surface,
                                            cx,
                                        );
                                        pane = pane.child(body);
                                    }
                                    pane
                                }),
                        ),
                )
                .footer(
                    DialogFooter::new().child(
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
    }
}
