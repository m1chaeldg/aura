use crate::input_registry::InputKey;
use crate::keybindings::Action;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn dispatch_global_shortcut(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            Action::SendRequest => {
                self.dispatch_send_request(cx);
            }
            Action::SaveRequest => {
                self.dispatch_save_active_tab(false, cx);
            }
            Action::NewRequest => {
                self.spawn_create_new_request(cx);
            }
            Action::CloseActiveTab => {
                self.state.close_active_tab();
                if self.state.tabs.is_empty() {
                    self.state.blur_active_input();
                }
                self.restore_workspace_focus(window, cx);
            }
            Action::OpenCommandPalette => {
                self.open_command_palette_and_focus(window, cx);
            }
            Action::CloseCommandPalette => {
                if self.state.is_command_palette_open {
                    self.state.close_command_palette();
                    self.restore_workspace_focus(window, cx);
                }
            }
            Action::ToggleLogViewer => {
                self.state.toggle_log_viewer();
            }
            Action::ToggleLayout => {
                self.state.toggle_orientation();
                self.save_preferences_sync();
            }
            Action::ResetDivider => {
                self.state.reset_divider();
                self.save_preferences_sync();
            }
            Action::NextTab => {
                self.state.next_tab();
            }
            Action::PrevTab => {
                self.state.prev_tab();
            }
            _ => {}
        }
    }

    pub(super) fn dispatch_sidebar_shortcut(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match action {
            Action::TreeUp => {
                self.state.workspace_store.select_prev_node();
                self.sync_sidebar_tree_selection(cx);
                true
            }
            Action::TreeDown => {
                self.state.workspace_store.select_next_node();
                self.sync_sidebar_tree_selection(cx);
                true
            }
            Action::TreeExpand => {
                self.state.workspace_store.expand_selected();
                true
            }
            Action::TreeCollapse => {
                self.state.workspace_store.collapse_selected();
                true
            }
            Action::TreeOpen => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                if selected.is_file() {
                    self.spawn_open_file_in_tab(selected, cx);
                    true
                } else if selected.is_dir() {
                    self.state.toggle_folder(&selected);
                    self.state.open_scope_tab(&selected);
                    true
                } else {
                    false
                }
            }
            Action::DuplicateItem => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                let Some(root) = self
                    .state
                    .workspace_store
                    .collection_root_for_path(&selected)
                else {
                    return false;
                };
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if let Ok(p) = srv.duplicate_item(&root, &selected).await {
                            let _ = this.update(&mut cx, |this, cx| {
                                if p.is_file() {
                                    this.spawn_open_file_in_tab(p.clone(), cx);
                                }
                                let _ = this.state.reconcile_workspace_sync();
                                this.state.workspace_store.select_node(p);
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
                true
            }
            Action::CopyItem => {
                if self.state.workspace_store.selected_path.is_some() {
                    self.state.workspace_store.copy_selected();
                    true
                } else {
                    false
                }
            }
            Action::PasteItem => {
                let Some(payload) = self.state.workspace_store.clipboard_item.clone() else {
                    return false;
                };
                let Some(target) = self
                    .state
                    .workspace_store
                    .selected_path
                    .clone()
                    .or_else(|| self.state.workspace_store.workspace_root.clone())
                else {
                    return false;
                };
                let target_dir = if target.is_dir() {
                    target
                } else {
                    target.parent().unwrap_or(&target).to_path_buf()
                };
                let Some(root) = self
                    .state
                    .workspace_store
                    .collection_root_for_path(&target_dir)
                else {
                    return false;
                };
                let srv = self.state.workspace_service.clone();
                cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                    let mut cx = cx.clone();
                    async move {
                        if srv.paste_item(&root, &payload, &target_dir).await.is_ok() {
                            let _ = this.update(&mut cx, |this, cx| {
                                let _ = this.state.reconcile_workspace_sync();
                                cx.notify();
                            });
                        }
                    }
                })
                .detach();
                true
            }
            Action::DeleteItem => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                self.state.request_delete(selected);
                true
            }
            Action::RenameItem => {
                let Some(selected) = self.state.workspace_store.selected_path.clone() else {
                    return false;
                };
                let is_folder = selected.is_dir();
                self.state.request_rename(selected, is_folder);
                self.inputs.focus_input(&InputKey::RenameDialog, window, cx);
                true
            }
            _ => false,
        }
    }
}
