use super::AuraWorkspaceView;
use crate::views::SidebarMenuAction;
use aura_core::model::HttpMethod;
use gpui::*;

impl AuraWorkspaceView {
    /// Confirms pending item deletion off the main thread and syncs workspace.
    pub fn confirm_delete_action(&mut self, cx: &mut Context<Self>) {
        let mut state_clone = self.state.clone();
        self.state.pending_delete_path = None;
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                if let Err(e) = state_clone.confirm_delete().await {
                    tracing::error!(target: "aura_ui::workspace", "Failed to confirm delete: {e}");
                }
                let _ = this.update(&mut cx, |this, cx| {
                    if let Err(e) = this.state.reconcile_workspace_sync() {
                        tracing::error!(target: "aura_ui::workspace", "Failed to reconcile workspace: {e}");
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// Confirms pending item renaming off the main thread and syncs workspace.
    pub fn confirm_rename_action(&mut self, cx: &mut Context<Self>) {
        let mut state_clone = self.state.clone();
        self.state.rename_dialog = None;
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                match state_clone.confirm_rename().await {
                    Ok(Some(new_path)) => {
                        let _ = this.update(&mut cx, |this, cx| {
                            if let Err(e) = this.state.reconcile_workspace_sync() {
                                tracing::error!(target: "aura_ui::workspace", "Failed to reconcile workspace: {e}");
                            }
                            this.state.workspace_store.select_node(new_path);
                            cx.notify();
                        });
                    }
                    Ok(None) => {}
                    Err(e) => {
                        tracing::error!(target: "aura_ui::workspace", "Failed to confirm rename: {e}");
                    }
                }
            }
        })
        .detach();
    }

    /// Confirms pending Move To dialog action and relocates item.
    pub fn confirm_move_to_action(&mut self, cx: &mut Context<Self>) {
        if let Some(dialog) = self.state.move_to_dialog.take() {
            if let Some(dest) = dialog.selected_destination() {
                let source = dialog.source_path.clone();
                let target_parent = dest.path.clone();
                self.handle_drop_item(
                    source,
                    target_parent,
                    crate::stores::workspace_store::DragPlacement::Inside,
                    cx,
                );
            }
        }
    }

    /// Handles actions dispatched from the sidebar context menu.
    pub fn handle_sidebar_menu_action(
        &mut self,
        action: SidebarMenuAction,
        cx: &mut Context<Self>,
    ) {
        let menu = match self.state.workspace_store.active_context_menu.take() {
            Some(m) => m,
            None => return,
        };
        let target = menu.target_path;
        let is_folder = menu.is_folder;

        match action {
            SidebarMenuAction::NewRequest => {
                let parent = if is_folder {
                    target
                } else {
                    target.parent().unwrap_or(&target).to_path_buf()
                };
                let root = self.state.workspace_store.collection_root_for_path(&parent);
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Some(r) = root {
                            if let Ok(p) = srv
                                .create_request(&r, &parent, "New Request", HttpMethod::GET)
                                .await
                            {
                                let _ = this.update(&mut cx, |this, cx| {
                                    this.spawn_open_file_in_tab(p, cx);
                                    let _ = this.state.reconcile_workspace_sync();
                                    cx.notify();
                                });
                            }
                        }
                    }
                })
                .detach();
            }
            SidebarMenuAction::NewFolder => {
                let parent = if is_folder {
                    target
                } else {
                    target.parent().unwrap_or(&target).to_path_buf()
                };
                let root = self.state.workspace_store.collection_root_for_path(&parent);
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Some(r) = root {
                            let _ = srv.create_folder(&r, &parent, "New Folder").await;
                            let _ = this.update(&mut cx, |this, cx| {
                                let _ = this.state.reconcile_workspace_sync();
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
            }
            SidebarMenuAction::Duplicate => {
                let root = self.state.workspace_store.collection_root_for_path(&target);
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Some(r) = root {
                            if let Ok(p) = srv.duplicate_item(&r, &target).await {
                                let _ = this.update(&mut cx, |this, cx| {
                                    if p.is_file() {
                                        this.spawn_open_file_in_tab(p, cx);
                                    }
                                    let _ = this.state.reconcile_workspace_sync();
                                    cx.notify();
                                });
                            }
                        }
                    }
                })
                .detach();
            }
            SidebarMenuAction::Copy => {
                self.state.workspace_store.select_node(target);
                self.state.workspace_store.copy_selected();
                cx.notify();
            }
            SidebarMenuAction::Paste => {
                if let Some(payload) = self.state.workspace_store.clipboard_item.clone() {
                    let target_parent = if is_folder {
                        target
                    } else {
                        target.parent().unwrap_or(&target).to_path_buf()
                    };
                    let root = self
                        .state
                        .workspace_store
                        .collection_root_for_path(&target_parent);
                    let srv = self.state.workspace_service.clone();
                    cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                        let mut cx = cx.clone();
                        async move {
                            if let Some(r) = root {
                                let _ = srv.paste_item(&r, &payload, &target_parent).await;
                                let _ = this.update(&mut cx, |this, cx| {
                                    let _ = this.state.reconcile_workspace_sync();
                                    cx.notify();
                                });
                            }
                        }
                    })
                    .detach();
                }
            }
            SidebarMenuAction::RevealInExplorer => {
                let bg = cx.background_executor().clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        let result = bg
                            .spawn(async move { reveal_in_os_explorer(&target, is_folder) })
                            .await;
                        if let Err(err) = result {
                            let _ = this.update(&mut cx, |this, cx| {
                                this.state.status_message = Some(err);
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
            }
            SidebarMenuAction::CopyRelativePath => {
                let rel = self.state.workspace_store.relative_path_for(&target);
                cx.write_to_clipboard(ClipboardItem::new_string(rel.clone()));
                self.state.status_message = Some(format!("Copied: {rel}"));
                cx.notify();
            }
            SidebarMenuAction::Rename => {
                let name = target
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                self.state.request_rename(target.clone(), is_folder);
                self.state.start_inline_rename(target, name);
                cx.notify();
            }

            SidebarMenuAction::ManageEnvironments => {
                self.state.sync_active_collection_for_path(&target);
                if let Some((_, first_env)) = self.state.environments.first().cloned() {
                    self.state.open_environment_editor(&first_env.id);
                } else {
                    self.state.open_new_environment_editor();
                }
                cx.notify();
            }

            SidebarMenuAction::ParentSettings => {
                self.state.open_scope_tab(&target);
                cx.notify();
            }

            SidebarMenuAction::MoveTo => {
                self.state.open_move_to_dialog(target);
                cx.notify();
            }

            SidebarMenuAction::RemoveCollection => {
                if let Err(e) = self.state.remove_collection_from_workspace(&target) {
                    self.state.status_message = Some(format!("Failed to remove collection: {e}"));
                } else {
                    self.start_workspace_multi_watcher(cx);
                    self.save_preferences_sync();
                }
                cx.notify();
            }

            SidebarMenuAction::Delete => {
                self.state.request_delete(target);
                cx.notify();
            }

            SidebarMenuAction::ExpandAll => {
                self.state.expand_all_folders();
                cx.notify();
            }

            SidebarMenuAction::CollapseAll => {
                self.state.collapse_all_folders();
                cx.notify();
            }
        }
    }

    pub fn handle_drop_item(
        &mut self,
        dragging: std::path::PathBuf,
        target: std::path::PathBuf,
        placement: crate::stores::workspace_store::DragPlacement,
        cx: &mut Context<Self>,
    ) {
        if let (Some(source_root), Some(target_root)) = (
            self.state
                .workspace_store
                .collection_root_for_path(&dragging),
            self.state.workspace_store.collection_root_for_path(&target),
        ) {
            let srv = self.state.workspace_service.clone();
            let target_parent = match placement {
                crate::stores::workspace_store::DragPlacement::Inside => target,
                _ => target.parent().unwrap_or(&target_root).to_path_buf(),
            };
            self.state.workspace_store.set_drag_state(None);
            cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let mut cx = cx.clone();
                async move {
                    if let Ok(new_path) = srv
                        .move_item_across_collections(
                            &source_root,
                            &target_root,
                            &dragging,
                            &target_parent,
                            0,
                        )
                        .await
                    {
                        let _ = this.update(&mut cx, |this, cx| {
                            let new_name = new_path
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or("")
                                .to_string();
                            this.state
                                .handle_item_renamed(&dragging, &new_path, &new_name);
                            let _ = this.state.reconcile_workspace_sync();
                            cx.notify();
                        });
                    }
                }
            })
            .detach();
        }
    }

    /// Opens a request file in a tab, offloading disk read/parse to the background when not already open.
    pub(super) fn spawn_open_file_in_tab(
        &mut self,
        path: std::path::PathBuf,
        cx: &mut Context<Self>,
    ) {
        if let Some(pos) = self
            .state
            .tabs
            .iter()
            .position(|t| t.file_path.as_deref() == Some(path.as_path()))
        {
            self.state.select_tab(pos);
            cx.notify();
            return;
        }
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                if let Ok(req) = crate::services::WorkspaceService::read_request_file(&path).await {
                    let _ = this.update(&mut cx, |this, cx| {
                        this.state.open_parsed_request_in_tab(path, req);
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
}

/// Opens the OS file manager at `target` (selecting the file when `is_folder` is false).
fn reveal_in_os_explorer(target: &std::path::Path, is_folder: bool) -> Result<(), String> {
    let abs_target = if target.is_relative() {
        std::env::current_dir()
            .map(|cwd| cwd.join(target))
            .unwrap_or_else(|_| target.to_path_buf())
    } else {
        target.to_path_buf()
    };

    #[cfg(target_os = "windows")]
    {
        let mut cmd = std::process::Command::new("explorer");
        if is_folder {
            cmd.arg(&abs_target);
        } else {
            let mut select_arg = std::ffi::OsString::from("/select,");
            select_arg.push(&abs_target);
            cmd.arg(select_arg);
        }
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open File Explorer: {e}"))
    }

    #[cfg(target_os = "macos")]
    {
        let mut cmd = std::process::Command::new("open");
        if !is_folder {
            cmd.arg("-R");
        }
        cmd.arg(&abs_target);
        cmd.spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open Finder: {e}"))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let dir = if is_folder {
            abs_target.as_path()
        } else {
            abs_target.parent().unwrap_or(abs_target.as_path())
        };
        std::process::Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to open containing folder: {e}"))
    }
}

impl AuraWorkspaceView {
    pub(super) fn handle_tab_menu_action(
        &mut self,
        action: crate::views::TabMenuAction,
        cx: &mut Context<Self>,
    ) {
        let Some(menu) = self.state.active_tab_context_menu.take() else {
            return;
        };
        self.execute_tab_menu_action(&menu.tab_id, action, cx);
    }

    pub(super) fn execute_tab_menu_action(
        &mut self,
        tab_id: &str,
        action: crate::views::TabMenuAction,
        cx: &mut Context<Self>,
    ) {
        use crate::views::TabMenuAction;

        match action {
            TabMenuAction::Close => {
                self.state.close_tab(tab_id);
                cx.notify();
            }
            TabMenuAction::CloseOther => {
                self.state.close_other_tabs(tab_id);
                cx.notify();
            }
            TabMenuAction::CloseAll => {
                self.state.close_all_tabs();
                cx.notify();
            }
            TabMenuAction::TogglePin => {
                if let Some(pinned) = self.state.toggle_pin_tab(tab_id) {
                    self.state.status_message = Some(if pinned {
                        "Tab pinned".to_string()
                    } else {
                        "Tab unpinned".to_string()
                    });
                }
                cx.notify();
            }
            TabMenuAction::CopyPath => {
                if let Some(path) = self
                    .state
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id)
                    .and_then(|t| t.resolved_disk_path())
                {
                    let abs = if path.is_relative() {
                        std::env::current_dir()
                            .map(|cwd| cwd.join(&path))
                            .unwrap_or(path)
                    } else {
                        path
                    };
                    let text = abs.to_string_lossy().to_string();
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                    self.state.status_message = Some(format!("Copied: {text}"));
                    cx.notify();
                }
            }
            TabMenuAction::CopyRelativePath => {
                if let Some(path) = self
                    .state
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id)
                    .and_then(|t| t.resolved_disk_path())
                {
                    let rel = self.state.workspace_store.relative_path_for(&path);
                    cx.write_to_clipboard(ClipboardItem::new_string(rel.clone()));
                    self.state.status_message = Some(format!("Copied: {rel}"));
                    cx.notify();
                }
            }
            TabMenuAction::RevealInExplorer => {
                let target_info = self
                    .state
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id)
                    .and_then(|t| t.resolved_disk_path().map(|p| (p, t.is_scope_tab())));
                if let Some((target, is_folder)) = target_info {
                    let bg = cx.background_executor().clone();
                    cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                        let mut cx = cx.clone();
                        async move {
                            let result = bg
                                .spawn(async move { reveal_in_os_explorer(&target, is_folder) })
                                .await;
                            if let Err(err) = result {
                                let _ = this.update(&mut cx, |this, cx| {
                                    this.state.status_message = Some(err);
                                    cx.notify();
                                });
                            }
                        }
                    })
                    .detach();
                }
            }
        }
    }
}
