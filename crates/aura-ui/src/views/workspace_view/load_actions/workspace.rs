use crate::app_state::LoadRequestEntry;
use crate::views::workspace_view::AuraWorkspaceView;
use aura_sync::{
    collect_ordered_request_paths, delete_load_profile, list_load_profiles, save_load_profile,
    to_workspace_relative_string, LoadTargetScope,
};
use gpui::*;
use std::collections::HashMap;
use std::path::PathBuf;

impl AuraWorkspaceView {
    pub(in crate::views::workspace_view) fn open_load_tester_modal(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        self.state.is_load_tester_modal_open = true;
        self.state.load_scope_dropdown_open = false;
        self.state.load_env_dropdown_open = false;
        self.state.load_profile_dropdown_open = false;
        cx.notify();
        self.spawn_refresh_load_workspace_data(cx);
    }

    pub(in crate::views::workspace_view) fn spawn_refresh_load_workspace_data(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.state.workspace_store.workspace_root.clone() else {
            self.state.load_discovered_requests.clear();
            self.state.load_saved_profiles.clear();
            cx.notify();
            return;
        };

        let scope_folder: Option<PathBuf> = match &self.state.load_target_scope {
            LoadTargetScope::Folder { relative_path } => Some(PathBuf::from(relative_path)),
            _ => None,
        };

        // Prefer unsaved in-memory edits from open dirty tabs over disk files.
        let dirty_tabs: HashMap<PathBuf, aura_core::model::AuraRequest> = self
            .state
            .tabs
            .iter()
            .filter(|t| t.is_dirty)
            .filter_map(|t| t.file_path.as_ref().map(|p| (p.clone(), t.request.clone())))
            .collect();

        let bg_task = cx.background_executor().spawn(async move {
            let paths =
                collect_ordered_request_paths(&root, scope_folder.as_deref()).unwrap_or_default();
            let mut entries = Vec::with_capacity(paths.len());
            for abs_path in paths {
                let (req_opt, is_dirty_tab) = if let Some(dirty_req) = dirty_tabs.get(&abs_path) {
                    (Some(dirty_req.clone()), true)
                } else if let Ok(content) = std::fs::read_to_string(&abs_path) {
                    let parsed = aura_parser::parse_request(&content)
                        .ok()
                        .or_else(|| aura_sync::toml_to_request(&content, None).ok());
                    (parsed, false)
                } else {
                    (None, false)
                };

                if let Some(req) = req_opt {
                    let rel = to_workspace_relative_string(&root, &abs_path);
                    entries.push(LoadRequestEntry {
                        relative_path: rel,
                        abs_path,
                        name: req.name.clone(),
                        method: req.method,
                        url: req.url.clone(),
                        included: true,
                        is_dirty_tab,
                        request: req,
                    });
                }
            }

            let profiles = list_load_profiles(&root).unwrap_or_default();
            (entries, profiles)
        });

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let (mut entries, profiles) = bg_task.await;
                let _ = this.update(&mut cx, |this, cx| {
                    for entry in &mut entries {
                        entry.request = this
                            .state
                            .resolved_request_for_execution(&entry.request, Some(&entry.abs_path));
                    }
                    this.state.load_discovered_requests = entries;
                    this.state.apply_overrides_to_discovered_requests();
                    this.state.load_saved_profiles = profiles;
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn spawn_save_load_profile(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.state.workspace_store.workspace_root.clone() else {
            self.state.load_error =
                Some("Open a workspace to save load test profiles.".to_string());
            cx.notify();
            return;
        };

        let profile = self.state.to_workspace_load_profile();
        let name = profile.name.clone();

        let bg_task = cx.background_executor().spawn(async move {
            save_load_profile(&root, &profile)?;
            list_load_profiles(&root)
        });

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res = bg_task.await;
                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok(profiles) => {
                            this.state.load_saved_profiles = profiles;
                            this.state.load_error = None;
                            this.state.status_message =
                                Some(format!("Saved load profile '{name}'"));
                        }
                        Err(e) => {
                            this.state.load_error = Some(format!("Failed to save profile: {e:#}"));
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn spawn_delete_load_profile(
        &mut self,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.state.workspace_store.workspace_root.clone() else {
            return;
        };
        let name_clone = name.clone();

        let bg_task = cx.background_executor().spawn(async move {
            delete_load_profile(&root, &name_clone)?;
            list_load_profiles(&root)
        });

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                if let Ok(profiles) = bg_task.await {
                    let _ = this.update(&mut cx, |this, cx| {
                        this.state.load_saved_profiles = profiles;
                        this.state.status_message = Some(format!("Deleted load profile '{name}'"));
                        cx.notify();
                    });
                }
            }
        })
        .detach();
    }
}
