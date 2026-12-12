use crate::services::WorkspaceService;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;
use std::future::Future;

impl AuraWorkspaceView {
    /// Renders a subtle dimmed input-blocking backdrop while a native OS file/folder dialog is open.
    pub(in crate::views::workspace_view) fn render_file_dialog_backdrop() -> Stateful<Div> {
        div()
            .id("file-dialog-modal-backdrop")
            .absolute()
            .inset_0()
            .bg(hsla(0.0, 0.0, 0.0, 0.35))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .on_scroll(|_, _, cx| cx.stop_propagation())
    }

    /// Runs a native `rfd::AsyncFileDialog` as a single-instance modal parented to the Aura window.
    ///
    /// If another file/folder dialog is already open, this is a no-op.
    pub(in crate::views::workspace_view) fn spawn_modal_file_dialog<F, Fut, T, C>(
        &mut self,
        dialog: rfd::AsyncFileDialog,
        cx: &mut Context<Self>,
        run_dialog: F,
        on_result: C,
    ) where
        F: FnOnce(rfd::AsyncFileDialog) -> Fut + Send + 'static,
        Fut: Future<Output = T> + Send + 'static,
        T: Send + 'static,
        C: FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    {
        if !self.state.try_acquire_file_dialog() {
            return;
        }

        let mut dialog_slot = Some(dialog);
        if let Some(wh) = self.window_handle.or_else(|| cx.active_window()) {
            let _ = cx.update_window(wh, |_, window, _| {
                if let Some(d) = dialog_slot.take() {
                    dialog_slot = Some(d.set_parent(window));
                }
            });
        }
        let dialog = dialog_slot.expect("file dialog must be present");

        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let result = run_dialog(dialog).await;
                let _ = this.update(&mut cx, |this, cx| {
                    this.state.release_file_dialog();
                    on_result(this, result, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn spawn_open_workspace_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.spawn_modal_file_dialog(
            WorkspaceService::folder_dialog(),
            cx,
            |d| async move { d.pick_folder().await.map(|h| h.path().to_path_buf()) },
            |this, folder, cx| {
                let Some(folder) = folder else {
                    return;
                };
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
            },
        );
    }

    pub(in crate::views::workspace_view) fn spawn_open_workspace_manifest_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.spawn_modal_file_dialog(
            WorkspaceService::workspace_file_dialog(),
            cx,
            |d| async move { d.pick_file().await.map(|h| h.path().to_path_buf()) },
            |this, file, cx| {
                let Some(file) = file else {
                    return;
                };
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
            },
        );
    }

    pub(in crate::views::workspace_view) fn spawn_save_workspace_as_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let default_name = if self.state.workspace_store.workspace_name.trim().is_empty() {
            "Workspace".to_string()
        } else {
            self.state.workspace_store.workspace_name.clone()
        };
        self.spawn_modal_file_dialog(
            WorkspaceService::save_workspace_file_dialog(&default_name),
            cx,
            |d| async move { d.save_file().await.map(|h| h.path().to_path_buf()) },
            |this, file, _cx| {
                let Some(file) = file else {
                    return;
                };
                this.state.workspace_store.workspace_manifest_path = Some(file.clone());
                this.state.save_current_workspace_manifest();
                this.save_preferences_sync();
                this.state.status_message = Some(format!("Saved workspace to: {}", file.display()));
            },
        );
    }

    pub(in crate::views::workspace_view) fn spawn_add_collection_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.spawn_modal_file_dialog(
            WorkspaceService::folder_dialog(),
            cx,
            |d| async move { d.pick_folder().await.map(|h| h.path().to_path_buf()) },
            |this, folder, cx| {
                let Some(folder) = folder else {
                    return;
                };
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
            },
        );
    }

    pub(in crate::views::workspace_view) fn spawn_create_collection_picker(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.spawn_modal_file_dialog(
            WorkspaceService::folder_dialog(),
            cx,
            |d| async move { d.pick_folder().await.map(|h| h.path().to_path_buf()) },
            |this, folder, cx| {
                let Some(folder) = folder else {
                    return;
                };
                let col_name = folder
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "New Collection".to_string());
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
            },
        );
    }
}
