use super::AuraWorkspaceView;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::separator::Separator;
use gpui_kit::component::sidebar::SidebarToggleButton;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::toolbar::{Toolbar, ToolbarGroup};
use gpui_kit::component::{h_flex, ActiveTheme as _, Side, Sizable, ThemeStyled as _};

impl AuraWorkspaceView {
    pub(super) fn render_top_toolbar(
        &self,
        is_horizontal: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let view_entity = cx.entity().clone();
        let is_collapsed = self.state.is_sidebar_collapsed;

        Toolbar::new("workspace-top-toolbar")
            .small()
            .w_full()
            .px_3()
            .py_1()
            .bg(cx.theme().title_bar)
            .border_b_1()
            .border_color(cx.theme().title_bar_border)
            .justify_between()
            .content(
                h_flex()
                    .gap_2()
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
            .content(
                ToolbarGroup::new("workspace-toolbar-actions")
                    .small()
                    .child({
                        let preset = self.state.keybinding_preset;
                        let palette_shortcut = if preset == crate::keybindings::KeybindingPreset::VsCode {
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
                    .when(self.state.global_proxy.enabled, |el| {
                        el.child(
                            Button::new("active-proxy-pill")
                                .label(format!(
                                    "Proxy: {}",
                                    self.state.global_proxy.protocol.as_str()
                                ))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Medium)
                                .tooltip("Global proxy is active â€” click to configure")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.is_proxy_modal_open = true;
                                    cx.notify();
                                })),
                        )
                    })
                    .when(self.state.capture_proxy_handle.is_some(), |el| {
                        let cap_count = self.state.interceptor_manager.list_captures().len();
                        el.child(
                            Button::new("active-capture-pill")
                                .label(format!("Capture LIVE ({cap_count})"))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Medium)
                                .tooltip("MITM Capture Proxy is running â€” click to inspect")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.is_interceptor_modal_open = true;
                                    cx.notify();
                                })),
                        )
                    })
                    .when(self.state.mock.server_handle.is_some(), |el| {
                        let hits = self
                            .state
                            .mock.server_handle
                            .as_ref()
                            .map(|h| h.hit_logs().len())
                            .unwrap_or(0);
                        el.child(
                            Button::new("active-mock-pill")
                                .label(format!("Mock LIVE ({hits})"))
                                .xsmall()
                                .primary()
                                .rounded(ButtonRounded::Medium)
                                .tooltip("Local Mock Server is running â€” click to configure")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.state.mock.is_open = true;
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
                                .tooltip("Load test in progress â€” click to view")
                                .on_click(cx.listener(|this, _, _window, cx| {
                                    this.open_load_tester_modal(cx);
                                })),
                        )
                    })
                    .content(self.render_env_selector_dropdown(cx)),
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
            .git.snapshot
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

    fn render_env_selector_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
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

    pub(super) fn spawn_open_workspace_picker(cx: &mut Context<Self>) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let Some(folder) = crate::services::WorkspaceService::pick_folder().await else {
                    return;
                };
                let _ = this.update(&mut cx, |this, cx| {
                    match this.state.open_workspace_sync(&folder) {
                        Ok(()) => {
                            this.start_workspace_multi_watcher(cx);
                            this.save_preferences_sync();
                            this.spawn_git_refresh(cx);
                            this.state.status_message =
                                Some(format!("Opened workspace: {}", folder.display()));
                        }
                        Err(e) => {
                            this.state.status_message =
                                Some(format!("Failed to open workspace: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn spawn_open_workspace_manifest_picker(cx: &mut Context<Self>) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let Some(file) = crate::services::WorkspaceService::pick_workspace_file().await
                else {
                    return;
                };
                let _ = this.update(&mut cx, |this, cx| {
                    match this.state.open_workspace_manifest_sync(&file) {
                        Ok(()) => {
                            this.start_workspace_multi_watcher(cx);
                            this.save_preferences_sync();
                            this.spawn_git_refresh(cx);
                            this.state.status_message =
                                Some(format!("Opened workspace: {}", file.display()));
                        }
                        Err(e) => {
                            this.state.status_message =
                                Some(format!("Failed to open workspace manifest: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn spawn_save_workspace_as_picker(cx: &mut Context<Self>) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            let default_name = this
                .read_with(&cx, |this, _| {
                    if this.state.workspace_store.workspace_name.trim().is_empty() {
                        "Workspace".to_string()
                    } else {
                        this.state.workspace_store.workspace_name.clone()
                    }
                })
                .unwrap_or_else(|_| "Workspace".to_string());
            async move {
                let Some(file) =
                    crate::services::WorkspaceService::pick_save_workspace_file(&default_name)
                        .await
                else {
                    return;
                };
                let _ = this.update(&mut cx, |this, cx| {
                    this.state.workspace_store.workspace_manifest_path = Some(file.clone());
                    this.state.save_current_workspace_manifest();
                    this.save_preferences_sync();
                    this.state.status_message =
                        Some(format!("Saved workspace to: {}", file.display()));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn spawn_add_collection_picker(cx: &mut Context<Self>) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let Some(folder) = crate::services::WorkspaceService::pick_folder().await else {
                    return;
                };
                let _ = this.update(&mut cx, |this, cx| {
                    match this.state.add_existing_collection_to_workspace(&folder) {
                        Ok(()) => {
                            this.start_workspace_multi_watcher(cx);
                            this.save_preferences_sync();
                            this.spawn_git_refresh(cx);
                            this.state.status_message =
                                Some(format!("Added collection: {}", folder.display()));
                        }
                        Err(e) => {
                            this.state.status_message =
                                Some(format!("Failed to add collection: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(super) fn spawn_create_collection_picker(cx: &mut Context<Self>) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let Some(folder) = crate::services::WorkspaceService::pick_folder().await else {
                    return;
                };
                let col_name = folder
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "New Collection".to_string());
                let _ = this.update(&mut cx, |this, cx| {
                    match this
                        .state
                        .create_new_collection_in_workspace(&folder, &col_name)
                    {
                        Ok(()) => {
                            this.start_workspace_multi_watcher(cx);
                            this.save_preferences_sync();
                            this.spawn_git_refresh(cx);
                            this.state.status_message =
                                Some(format!("Created collection '{}'", col_name));
                        }
                        Err(e) => {
                            this.state.status_message =
                                Some(format!("Failed to create collection: {e}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
