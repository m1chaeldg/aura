mod env_dropdown;
mod workspace_pickers;

use super::AuraWorkspaceView;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::sidebar::SidebarToggleButton;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::toolbar::ToolbarGroup;
use gpui_kit::component::{h_flex, ActiveTheme as _, Side, Sizable, TitleBar};

impl AuraWorkspaceView {
    pub(super) fn render_top_toolbar(
        &self,
        is_horizontal: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view_entity = cx.entity().clone();
        let is_collapsed = self.state.is_sidebar_collapsed;

        TitleBar::new()
            .bg(cx.theme().title_bar)
            .border_color(cx.theme().title_bar_border)
            .child(
                // Prevent Windows WM_NCLBUTTONDOWN (HTCAPTION) from entering the OS window-move
                // loop when clicking menu/toolbar controls inside TitleBar's drag region.
                h_flex()
                    .gap_2()
                    .items_center()
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .child(
                        SidebarToggleButton::new()
                            .side(Side::Left)
                            .collapsed(is_collapsed)
                            .accessibility_label("Toggle Sidebar")
                            .on_click(move |_, _window, app| {
                                view_entity.update(app, |this, cx| {
                                    this.state.toggle_sidebar();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        img(crate::theme::app_icon())
                            .size_5()
                            .rounded_xs(),
                    )
                    .child(Tag::primary().small().child("Aura"))
                    .child(self.render_top_menu_bar(cx))
                    .when_some(self.state.update_available.as_ref(), |el, info| {
                        el.child(
                            Button::new("toolbar-update-available-btn")
                                .label(format!("Update {}", info.tag_name))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Small)
                                .tooltip("A new version of Aura is available on GitHub Releases")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.is_update_modal_open = true;
                                    cx.notify();
                                })),
                        )
                    }),
            )
            .child(
                div()
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .child(
                        ToolbarGroup::new("workspace-toolbar-actions")
                            .small()
                            .pr_2()
                    .child({
                        let preset = self.state.keybinding_preset;
                        let palette_shortcut = if preset
                            == crate::keybindings::KeybindingPreset::VsCode
                        {
                            "Ctrl+K / Ctrl+P".to_string()
                        } else {
                            preset
                                .primary_shortcut(crate::keybindings::Action::OpenCommandPalette)
                                .to_string()
                        };
                        Button::new("cmd-palette-btn")
                            .icon(icon(IconName::Search))
                            .label("Search")
                            .small()
                            .ghost()
                            .rounded(ButtonRounded::Medium)
                            .tooltip(format!(
                                "Command Palette — search requests & commands ({palette_shortcut})"
                            ))
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this.state.is_command_palette_open {
                                    this.state.close_command_palette();
                                } else {
                                    this.open_command_palette_and_focus(window, cx);
                                }
                                cx.notify();
                            }))
                    })
                    .child(
                        Button::new("toggle-layout-btn")
                            .icon(icon(if is_horizontal {
                                IconName::Columns2
                            } else {
                                IconName::Rows2
                            }))
                            .label(if is_horizontal {
                                "Side-by-Side"
                            } else {
                                "Stacked"
                            })
                            .small()
                            .ghost()
                            .rounded(ButtonRounded::Medium)
                            .tooltip(format!(
                                "Toggle split orientation ({})",
                                self.state
                                    .keybinding_preset
                                    .primary_shortcut(crate::keybindings::Action::ToggleLayout)
                            ))
                            .on_click(cx.listener(|this, _, _window, cx| {
                                this.state.toggle_orientation();
                                this.save_preferences_sync();
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("open-workspace-btn")
                            .icon(icon(IconName::FolderOpen))
                            .label("Workspace")
                            .small()
                            .ghost()
                            .rounded(ButtonRounded::Medium)
                            .tooltip("Open workspace folder")
                            .on_click(cx.listener(|_this, _, _window, cx| {
                                Self::spawn_open_workspace_picker(cx);
                            })),
                    )
                    .child(self.render_git_toolbar_button(cx))
                    .when(
                        (self.state.global_proxy.mode == aura_core::model::ProxyMode::Custom
                            && self.state.global_proxy.enabled)
                            || self.state.global_proxy.mode == aura_core::model::ProxyMode::NoProxy,
                        |el| {
                            let label = if self.state.global_proxy.mode
                                == aura_core::model::ProxyMode::NoProxy
                            {
                                "Proxy: Off"
                            } else {
                                "Proxy: Custom"
                            };
                            el.child(
                                Button::new("active-proxy-pill")
                                    .label(label)
                                    .xsmall()
                                    .primary()
                                    .rounded(ButtonRounded::Medium)
                                    .tooltip("Global proxy mode — click to configure in Settings")
                                    .on_click(cx.listener(|this, _, _window, cx| {
                                        this.state.settings_category =
                                            crate::app_state::SettingsCategory::Proxy;
                                        this.state.settings_search_query.clear();
                                        this.state.refresh_detected_system_proxy();
                                        this.state.is_settings_modal_open = true;
                                        cx.notify();
                                    })),
                            )
                        },
                    )
                    .when(self.state.capture_proxy_handle.is_some(), |el| {
                        let cap_count = self.state.interceptor_manager.list_captures().len();
                        el.child(
                            Button::new("active-capture-pill")
                                .label(format!("Capture LIVE ({cap_count})"))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Medium)
                                .tooltip("MITM Capture Proxy is running — click to inspect")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.is_interceptor_modal_open = true;
                                    cx.notify();
                                })),
                        )
                    })
                    .when(self.state.mock.server_handle.is_some(), |el| {
                        let hits = self
                            .state
                            .mock
                            .server_handle
                            .as_ref()
                            .map(|h| h.hit_logs().len())
                            .unwrap_or(0);
                        el.child(
                            Button::new("active-mock-pill")
                                .label(format!("Mock LIVE ({hits})"))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Medium)
                                .tooltip("Local Mock Server is running — click to configure")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.open_mock_workspace();
                                    cx.notify();
                                })),
                        )
                    })
                    .when(self.state.load_is_running, |el| {
                        el.child(
                            Button::new("active-load-pill")
                                .icon(icon(IconName::Zap))
                                .label("Load Test LIVE")
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Medium)
                                .tooltip("Load test in progress — click to view")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.open_load_tester_modal(cx);
                                })),
                        )
                    })
                    .content(self.render_env_selector_dropdown(cx)),
                    ),
            )
    }

    fn render_git_toolbar_button(&self, cx: &mut Context<Self>) -> Button {
        let git_label = match &self.state.git.snapshot {
            Some(s) if s.is_repo => {
                let count = s.total_changes();
                if count > 0 {
                    format!("Git: {} ({count})", s.branch)
                } else {
                    format!("Git: {}", s.branch)
                }
            }
            _ => "Git".to_string(),
        };
        let has_changes = self
            .state
            .git
            .snapshot
            .as_ref()
            .map(|s| s.is_repo && s.total_changes() > 0)
            .unwrap_or(false);
        let btn = Button::new("open-git-btn")
            .icon(icon(IconName::RefreshCw))
            .label(git_label)
            .small()
            .rounded(ButtonRounded::Medium)
            .tooltip("Open built-in Git status, diff viewer, commit, branch & push/pull")
            .on_click(cx.listener(|this, _, _window, cx| {
                this.state.git.is_open = true;
                this.spawn_git_refresh(cx);
            }));
        if has_changes {
            btn.outline()
        } else {
            btn.ghost()
        }
    }
}
