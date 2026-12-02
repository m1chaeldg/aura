use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(in crate::views::workspace_view) fn spawn_open_workspace_picker(cx: &mut Context<Self>) {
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

    pub(in crate::views::workspace_view) fn spawn_open_workspace_manifest_picker(
        cx: &mut Context<Self>,
    ) {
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

    pub(in crate::views::workspace_view) fn spawn_save_workspace_as_picker(cx: &mut Context<Self>) {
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

    pub(in crate::views::workspace_view) fn spawn_add_collection_picker(cx: &mut Context<Self>) {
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

    pub(in crate::views::workspace_view) fn spawn_create_collection_picker(cx: &mut Context<Self>) {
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
