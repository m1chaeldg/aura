use super::layout_and_palette::build_tree_from_metadata;
use super::AuraAppState;
use crate::stores::{TabKind, WorkspaceTab};
use aura_core::model::{AuraRequest, Collection, Folder, HttpMethod, ParentScopeConfig};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

type ReconciledManifestCollections = (
    Vec<crate::stores::WorkspaceCollectionState>,
    Vec<crate::stores::WorkspaceTreeNode>,
    HashMap<PathBuf, ParentScopeConfig>,
);

impl AuraAppState {
    /// Toggles folder expanded/collapsed state in the workspace store.
    pub fn toggle_folder(&mut self, path: &Path) {
        self.workspace_store.toggle_folder_expanded(path);
    }

    /// Collapses all folders in the sidebar workspace tree.
    pub fn collapse_all_folders(&mut self) {
        self.workspace_store.set_all_folders_expanded(false);
    }

    /// Expands all folders in the sidebar workspace tree.
    pub fn expand_all_folders(&mut self) {
        self.workspace_store.set_all_folders_expanded(true);
    }

    /// Opens a workspace directory or manifest file, saving it to preferences and initializing the store tree.
    pub fn open_workspace_sync(&mut self, root: &Path) -> anyhow::Result<()> {
        if aura_sync::is_workspace_manifest_path(root) {
            return self.open_workspace_manifest_sync(root);
        }

        let mut prefs = crate::preferences::AuraPreferences::load();
        prefs.last_workspace_path = Some(root.to_path_buf());
        prefs.last_workspace_manifest_path = None;
        let _ = prefs.save();

        let existing =
            aura_sync::workspace_meta::WorkspaceMetadata::load_collection_from_disk(root).ok();
        let metadata =
            aura_sync::workspace_meta::WorkspaceMetadata::reconcile_with_disk(root, existing)?;
        let _ = metadata.save_to_disk(root);
        let tree = build_tree_from_metadata(root, &metadata.order)?;
        let scope_configs = aura_sync::workspace_meta::load_all_scope_configs(root);

        let col_state = crate::stores::WorkspaceCollectionState {
            id: uuid::Uuid::new_v4().to_string(),
            name: metadata.name.clone(),
            root_path: root.to_path_buf(),
            metadata: metadata.clone(),
            active_environment_id: None,
            settings: scope_configs
                .get(root)
                .map(|c| c.settings.clone())
                .filter(|s| !s.is_empty()),
        };
        self.workspace_store.workspace_id = uuid::Uuid::new_v4().to_string();
        self.workspace_store.workspace_name = metadata.name.clone();
        self.workspace_store.workspace_manifest_path = None;
        self.workspace_store.linked_collections = vec![col_state.clone()];
        self.workspace_store.active_collection_id = Some(col_state.id);
        self.workspace_store.scope_configs = scope_configs;
        self.workspace_store
            .set_workspace(root.to_path_buf(), metadata, tree);
        self.reload_environments_from_workspace();
        Ok(())
    }

    /// Opens a multi-collection workspace from a `.aura-workspace.json` manifest file.
    pub fn open_workspace_manifest_sync(&mut self, manifest_path: &Path) -> anyhow::Result<()> {
        let manifest = aura_sync::load_workspace_manifest(manifest_path)?;

        let mut prefs = crate::preferences::AuraPreferences::load();
        prefs.last_workspace_manifest_path = Some(manifest_path.to_path_buf());
        let _ = prefs.save();

        let (collections, tree, scope_configs) =
            Self::reconcile_manifest_collections(&manifest.collections)?;
        self.workspace_store.scope_configs = scope_configs;
        self.workspace_store.set_multi_collection_workspace(
            manifest.id,
            manifest.name,
            Some(manifest_path.to_path_buf()),
            collections,
            manifest.active_collection_id,
            tree,
        );
        self.reload_environments_from_workspace();
        Ok(())
    }

    /// Reconciles all linked collections in a manifest and builds a multi-root sidebar tree.
    fn reconcile_manifest_collections(
        metas: &[aura_core::model::CollectionMeta],
    ) -> anyhow::Result<ReconciledManifestCollections> {
        use crate::stores::{WorkspaceCollectionState, WorkspaceTreeNode};

        let mut states = Vec::with_capacity(metas.len());
        let mut root_nodes = Vec::with_capacity(metas.len());
        let mut all_scopes = HashMap::new();

        for col in metas {
            let existing =
                aura_sync::workspace_meta::WorkspaceMetadata::load_collection_from_disk(&col.path)
                    .ok();
            let mut metadata = aura_sync::workspace_meta::WorkspaceMetadata::reconcile_with_disk(
                &col.path, existing,
            )?;
            if metadata.name.trim().is_empty() {
                metadata.name = col.name.clone();
            }
            if col.path.exists() {
                let _ = metadata.save_collection_to_disk(&col.path);
            }
            let children = if col.path.exists() {
                all_scopes.extend(aura_sync::workspace_meta::load_all_scope_configs(&col.path));
                build_tree_from_metadata(&col.path, &metadata.order)?
            } else {
                Vec::new()
            };

            let display_name = if !col.name.trim().is_empty() {
                col.name.clone()
            } else {
                metadata.name.clone()
            };

            states.push(WorkspaceCollectionState {
                id: col.id.clone(),
                name: display_name.clone(),
                root_path: col.path.clone(),
                metadata,
                active_environment_id: col.active_environment_id.clone(),
                settings: all_scopes
                    .get(&col.path)
                    .map(|c| c.settings.clone())
                    .filter(|s| !s.is_empty()),
            });

            root_nodes.push(WorkspaceTreeNode::Folder {
                name: display_name,
                path: col.path.clone(),
                is_expanded: true,
                children,
            });
        }

        Ok((states, root_nodes, all_scopes))
    }

    /// Persists the current workspace manifest if a manifest path is configured.
    pub fn save_current_workspace_manifest(&self) {
        if let Some(manifest_path) = &self.workspace_store.workspace_manifest_path {
            let open_tabs: Vec<String> = self
                .tabs
                .iter()
                .filter_map(|t| {
                    t.file_path
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string())
                })
                .collect();
            let active_tab = self
                .active_tab()
                .and_then(|t| t.file_path.as_ref())
                .map(|p| p.to_string_lossy().to_string());
            let manifest = self.workspace_store.to_manifest(open_tabs, active_tab);
            let _ = aura_sync::save_workspace_manifest(&manifest, manifest_path);
        }
    }

    /// Lists all managed workspaces in the user data folder.
    pub fn list_managed_workspaces(
        &self,
    ) -> Vec<(std::path::PathBuf, aura_core::model::WorkspaceManifest)> {
        let Some(dir) = crate::preferences::AuraPreferences::default_workspaces_dir() else {
            return Vec::new();
        };
        aura_sync::list_workspaces_in_dir(&dir)
    }

    /// Creates a new managed workspace in the user data folder and activates it.
    pub fn create_managed_workspace(&mut self, name: &str) -> anyhow::Result<std::path::PathBuf> {
        let trimmed = name.trim();
        let ws_name = if trimmed.is_empty() {
            "New Workspace"
        } else {
            trimmed
        };
        let dir = crate::preferences::AuraPreferences::default_workspaces_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine user data workspaces directory"))?;
        let filename = aura_sync::workspace_manifest_filename(ws_name);
        let manifest_path = dir.join(filename);
        let manifest = aura_core::model::WorkspaceManifest::new(ws_name);
        aura_sync::save_workspace_manifest(&manifest, &manifest_path)?;
        self.open_workspace_manifest_sync(&manifest_path)?;
        Ok(manifest_path)
    }

    /// Ensures the current workspace has a manifest path (promoting a legacy single-folder workspace if needed).
    fn ensure_workspace_manifest_path(&mut self) -> anyhow::Result<std::path::PathBuf> {
        if let Some(path) = &self.workspace_store.workspace_manifest_path {
            return Ok(path.clone());
        }
        let dir = crate::preferences::AuraPreferences::default_workspaces_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not determine user data workspaces directory"))?;
        if self.workspace_store.workspace_name.trim().is_empty() {
            self.workspace_store.workspace_name = "Default Workspace".to_string();
        }
        if self.workspace_store.workspace_id.trim().is_empty() {
            self.workspace_store.workspace_id = uuid::Uuid::new_v4().to_string();
        }
        let filename = aura_sync::workspace_manifest_filename(&self.workspace_store.workspace_name);
        let manifest_path = dir.join(filename);
        self.workspace_store.workspace_manifest_path = Some(manifest_path.clone());

        let mut prefs = crate::preferences::AuraPreferences::load();
        prefs.last_workspace_manifest_path = Some(manifest_path.clone());
        let _ = prefs.save();

        self.save_current_workspace_manifest();
        Ok(manifest_path)
    }

    /// Links an existing folder on disk as a collection in the current workspace.
    pub fn add_existing_collection_to_workspace(&mut self, col_path: &Path) -> anyhow::Result<()> {
        self.ensure_workspace_manifest_path()?;
        if self
            .workspace_store
            .linked_collections
            .iter()
            .any(|c| c.root_path == col_path)
        {
            return Ok(());
        }

        let col_meta = aura_sync::link_collection_dir(col_path)?;
        let existing =
            aura_sync::workspace_meta::WorkspaceMetadata::load_collection_from_disk(col_path).ok();
        let metadata =
            aura_sync::workspace_meta::WorkspaceMetadata::reconcile_with_disk(col_path, existing)?;
        let _ = metadata.save_collection_to_disk(col_path);

        let col_id = col_meta.id.clone();
        let loaded_settings = aura_sync::workspace_meta::load_collection_settings(col_path);
        self.workspace_store
            .linked_collections
            .push(crate::stores::WorkspaceCollectionState {
                id: col_id.clone(),
                name: col_meta.name,
                root_path: col_meta.path,
                metadata,
                active_environment_id: None,
                settings: loaded_settings,
            });
        self.workspace_store.set_active_collection(&col_id);
        self.save_current_workspace_manifest();
        self.reconcile_workspace_sync()?;
        Ok(())
    }

    /// Creates a new collection folder on disk and adds it to the current workspace.
    pub fn create_new_collection_in_workspace(
        &mut self,
        col_path: &Path,
        name: &str,
    ) -> anyhow::Result<()> {
        let col_meta = aura_sync::create_collection_dir(col_path, name)?;
        self.ensure_workspace_manifest_path()?;

        let col_id = col_meta.id.clone();
        let metadata = aura_sync::workspace_meta::WorkspaceMetadata::new(&col_meta.name);
        let loaded_settings = aura_sync::workspace_meta::load_collection_settings(col_path);
        self.workspace_store
            .linked_collections
            .push(crate::stores::WorkspaceCollectionState {
                id: col_id.clone(),
                name: col_meta.name,
                root_path: col_meta.path,
                metadata,
                active_environment_id: None,
                settings: loaded_settings,
            });
        self.workspace_store.set_active_collection(&col_id);
        self.save_current_workspace_manifest();
        self.reconcile_workspace_sync()?;
        Ok(())
    }

    /// Unlinks a collection from the current workspace without deleting its files on disk.
    pub fn remove_collection_from_workspace(&mut self, col_path: &Path) -> anyhow::Result<()> {
        self.workspace_store
            .linked_collections
            .retain(|c| c.root_path != col_path);
        if self
            .workspace_store
            .active_collection()
            .is_none_or(|c| c.root_path == col_path)
        {
            if let Some(first_id) = self
                .workspace_store
                .linked_collections
                .first()
                .map(|c| c.id.clone())
            {
                self.workspace_store.set_active_collection(&first_id);
            } else {
                self.workspace_store.active_collection_id = None;
                self.workspace_store.workspace_root = None;
                self.workspace_store.metadata = None;
            }
        }
        self.save_current_workspace_manifest();
        self.reconcile_workspace_sync()?;
        Ok(())
    }

    /// Switches the active collection if `path` belongs to a different linked collection.
    pub fn sync_active_collection_for_path(&mut self, path: &Path) {
        if let Some(col_id) = self
            .workspace_store
            .collection_for_path(path)
            .map(|c| c.id.clone())
        {
            if self.workspace_store.active_collection_id.as_deref() != Some(col_id.as_str()) {
                self.workspace_store.set_active_collection(&col_id);
                self.reload_environments_from_workspace();
                self.save_current_workspace_manifest();
            }
        }
    }

    /// Asynchronously opens a workspace directory.
    pub async fn open_workspace_directory(&mut self, root: &Path) -> anyhow::Result<()> {
        self.open_workspace_sync(root)
    }

    /// Opens a file in a tab, parsing request or replacing an unmodified untitled tab.
    /// Opens a pre-parsed request file in a tab (pure state update, no disk I/O).
    pub fn open_parsed_request_in_tab(&mut self, path: PathBuf, req: AuraRequest) {
        if let Some(pos) = self
            .tabs
            .iter()
            .position(|t| t.file_path.as_deref() == Some(path.as_path()))
        {
            self.select_tab(pos);
            return;
        }

        for tab in &mut self.tabs {
            tab.is_active = false;
        }

        let mut new_tab = WorkspaceTab::new(req);
        if let Some(fname) = path.file_name().and_then(|s| s.to_str()) {
            new_tab.title = fname.to_string();
        }
        new_tab.file_path = Some(path);

        if self.tabs.len() == 1
            && self.tabs[0].kind == TabKind::Request
            && self.tabs[0].file_path.is_none()
            && !self.tabs[0].is_dirty
            && self.tabs[0].title == "Untitled Request"
        {
            self.tabs[0] = new_tab;
            self.active_tab_index = 0;
        } else {
            self.tabs.push(new_tab);
            self.active_tab_index = self.tabs.len() - 1;
        }

        if let Some(fp) = self
            .tabs
            .get(self.active_tab_index)
            .and_then(|t| t.file_path.clone())
        {
            self.sync_active_collection_for_path(&fp);
        }
    }

    #[cfg(test)]
    pub fn open_file_in_tab(&mut self, path: &Path) -> anyhow::Result<()> {
        if let Some(pos) = self
            .tabs
            .iter()
            .position(|t| t.file_path.as_deref() == Some(path))
        {
            self.select_tab(pos);
            return Ok(());
        }

        let content = std::fs::read_to_string(path).unwrap_or_default();
        let file_stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");
        let req = if content.trim().is_empty() {
            AuraRequest::new(file_stem, HttpMethod::GET, "https://postman-echo.com/get")
        } else if let Ok(r) = aura_parser::parse_request(&content) {
            r
        } else {
            match aura_sync::toml_to_request(&content, None) {
                Ok(r) => r,
                Err(_) => {
                    AuraRequest::new(file_stem, HttpMethod::GET, "https://postman-echo.com/get")
                }
            }
        };

        self.open_parsed_request_in_tab(path.to_path_buf(), req);
        Ok(())
    }

    /// Opens (or focuses if already open) a Collection or Folder scope settings tab.
    pub fn open_scope_tab(&mut self, target_path: &Path) {
        let is_col_root = self.workspace_store.is_collection_root(target_path)
            || self.workspace_store.workspace_root.as_deref() == Some(target_path);
        let collection_root = if is_col_root {
            target_path.to_path_buf()
        } else {
            self.workspace_store
                .collection_root_for_path(target_path)
                .unwrap_or_else(|| target_path.to_path_buf())
        };

        let kind = if is_col_root {
            TabKind::CollectionScope {
                root_path: target_path.to_path_buf(),
            }
        } else {
            TabKind::FolderScope {
                path: target_path.to_path_buf(),
                collection_root,
            }
        };

        if let Some(pos) = self.tabs.iter().position(|t| t.kind == kind) {
            self.select_tab(pos);
            return;
        }

        let title = if is_col_root {
            self.workspace_store
                .collection_for_path(target_path)
                .map(|c| c.name.clone())
                .or_else(|| {
                    self.workspace_store
                        .metadata
                        .as_ref()
                        .map(|m| m.name.clone())
                })
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| {
                    target_path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Collection")
                        .to_string()
                })
        } else {
            target_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Folder")
                .to_string()
        };

        let config = self
            .workspace_store
            .scope_configs
            .get(target_path)
            .cloned()
            .or_else(|| aura_sync::workspace_meta::load_scope_config(target_path))
            .unwrap_or_default();

        for tab in &mut self.tabs {
            tab.is_active = false;
        }

        let new_tab = WorkspaceTab::from_scope_config(kind, title, &config);
        if self.tabs.len() == 1
            && self.tabs[0].kind == TabKind::Request
            && self.tabs[0].file_path.is_none()
            && !self.tabs[0].is_dirty
            && self.tabs[0].title == "Untitled Request"
        {
            self.tabs[0] = new_tab;
            self.active_tab_index = 0;
        } else {
            self.tabs.push(new_tab);
            self.active_tab_index = self.tabs.len() - 1;
        }

        self.clear_setting_drafts();
        self.sync_active_collection_for_path(target_path);
        self.ensure_valid_editor_tab_for_active();
    }

    fn ensure_valid_editor_tab_for_active(&mut self) {
        if self.active_tab().is_some_and(|t| t.is_scope_tab())
            && !matches!(
                self.active_editor_tab,
                crate::stores::EditorTab::Headers
                    | crate::stores::EditorTab::Auth
                    | crate::stores::EditorTab::Variables
                    | crate::stores::EditorTab::Scripts
                    | crate::stores::EditorTab::Tests
                    | crate::stores::EditorTab::Settings
            )
        {
            self.active_editor_tab = crate::stores::EditorTab::Headers;
        }
    }

    /// Synchronously reconciles workspace store with disk changes and prunes deleted open tabs.
    pub fn reconcile_workspace_sync(&mut self) -> anyhow::Result<()> {
        if self.workspace_store.workspace_manifest_path.is_some()
            || self.workspace_store.linked_collections.len() > 1
        {
            let metas: Vec<aura_core::model::CollectionMeta> = self
                .workspace_store
                .linked_collections
                .iter()
                .map(|c| aura_core::model::CollectionMeta {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    path: c.root_path.clone(),
                    active_environment_id: c.active_environment_id.clone(),
                })
                .collect();
            let (collections, tree, scope_configs) = Self::reconcile_manifest_collections(&metas)?;
            self.workspace_store.linked_collections = collections;
            self.workspace_store.scope_configs = scope_configs;
            if let Some(active) = self.workspace_store.active_collection().cloned() {
                self.workspace_store.workspace_root = Some(active.root_path);
                self.workspace_store.metadata = Some(active.metadata);
            }
            let dummy_meta =
                self.workspace_store.metadata.clone().unwrap_or_else(|| {
                    aura_sync::workspace_meta::WorkspaceMetadata::new("Workspace")
                });
            self.workspace_store.apply_external_sync(dummy_meta, tree);
        } else if let Some(root) = self.workspace_store.workspace_root.clone() {
            let existing =
                aura_sync::workspace_meta::WorkspaceMetadata::load_collection_from_disk(&root).ok();
            let metadata =
                aura_sync::workspace_meta::WorkspaceMetadata::reconcile_with_disk(&root, existing)?;
            let _ = metadata.save_to_disk(&root);
            let tree = build_tree_from_metadata(&root, &metadata.order)?;
            let scope_configs = aura_sync::workspace_meta::load_all_scope_configs(&root);
            if let Some(first) = self.workspace_store.linked_collections.first_mut() {
                first.metadata = metadata.clone();
                first.settings = scope_configs
                    .get(&root)
                    .map(|c| c.settings.clone())
                    .filter(|s| !s.is_empty());
            }
            self.workspace_store.scope_configs = scope_configs;
            self.workspace_store.apply_external_sync(metadata, tree);
        }

        let mut ids_to_close = Vec::new();
        for tab in &self.tabs {
            let missing_file = tab.file_path.as_ref().is_some_and(|fp| !fp.exists());
            let missing_scope = tab.scope_dir().is_some_and(|sd| !sd.exists());
            if missing_file || missing_scope {
                ids_to_close.push(tab.id.clone());
            }
        }
        for id in ids_to_close {
            self.close_tab(&id);
        }
        self.reload_environments_from_workspace();
        Ok(())
    }

    /// Reconciles workspace store with disk changes and prunes deleted open tabs off the UI thread.
    pub async fn reconcile_workspace_with_disk(&mut self) -> anyhow::Result<()> {
        let is_multi = self.workspace_store.workspace_manifest_path.is_some()
            || self.workspace_store.linked_collections.len() > 1;
        let metas: Vec<aura_core::model::CollectionMeta> = self
            .workspace_store
            .linked_collections
            .iter()
            .map(|c| aura_core::model::CollectionMeta {
                id: c.id.clone(),
                name: c.name.clone(),
                path: c.root_path.clone(),
                active_environment_id: c.active_environment_id.clone(),
            })
            .collect();
        let root_opt = self.workspace_store.workspace_root.clone();
        let tab_paths: Vec<(String, Option<PathBuf>, Option<PathBuf>)> = self
            .tabs
            .iter()
            .map(|t| (t.id.clone(), t.file_path.clone(), t.scope_dir().cloned()))
            .collect();

        enum ReconcileResult {
            Multi(
                Vec<crate::stores::WorkspaceCollectionState>,
                Vec<crate::stores::WorkspaceTreeNode>,
                HashMap<PathBuf, ParentScopeConfig>,
            ),
            Single(
                aura_sync::workspace_meta::WorkspaceMetadata,
                Vec<crate::stores::WorkspaceTreeNode>,
                HashMap<PathBuf, ParentScopeConfig>,
            ),
            None,
        }

        let (result, ids_to_close, envs) =
            tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
                let result =
                    if is_multi {
                        let (collections, tree, scope_configs) =
                            Self::reconcile_manifest_collections(&metas)?;
                        ReconcileResult::Multi(collections, tree, scope_configs)
                    } else if let Some(ref root) = root_opt {
                        let existing =
                    aura_sync::workspace_meta::WorkspaceMetadata::load_collection_from_disk(root)
                        .ok();
                        let metadata =
                            aura_sync::workspace_meta::WorkspaceMetadata::reconcile_with_disk(
                                root, existing,
                            )?;
                        let _ = metadata.save_to_disk(root);
                        let tree = build_tree_from_metadata(root, &metadata.order)?;
                        let scope_configs = aura_sync::workspace_meta::load_all_scope_configs(root);
                        ReconcileResult::Single(metadata, tree, scope_configs)
                    } else {
                        ReconcileResult::None
                    };

                let ids_to_close: Vec<String> = tab_paths
                    .into_iter()
                    .filter_map(|(id, fp, sd)| {
                        let missing_file = fp.is_some_and(|p| !p.exists());
                        let missing_scope = sd.is_some_and(|p| !p.exists());
                        (missing_file || missing_scope).then_some(id)
                    })
                    .collect();

                let envs = root_opt
                    .as_deref()
                    .map(aura_sync::load_environments_from_dir)
                    .unwrap_or_default();

                Ok((result, ids_to_close, envs))
            })
            .await??;

        match result {
            ReconcileResult::Multi(collections, tree, scope_configs) => {
                self.workspace_store.linked_collections = collections;
                self.workspace_store.scope_configs = scope_configs;
                if let Some(active) = self.workspace_store.active_collection().cloned() {
                    self.workspace_store.workspace_root = Some(active.root_path);
                    self.workspace_store.metadata = Some(active.metadata);
                }
                let dummy_meta = self.workspace_store.metadata.clone().unwrap_or_else(|| {
                    aura_sync::workspace_meta::WorkspaceMetadata::new("Workspace")
                });
                self.workspace_store.apply_external_sync(dummy_meta, tree);
            }
            ReconcileResult::Single(metadata, tree, scope_configs) => {
                if let Some(first) = self.workspace_store.linked_collections.first_mut() {
                    first.metadata = metadata.clone();
                    if let Some(ref root) = self.workspace_store.workspace_root {
                        first.settings = scope_configs
                            .get(root)
                            .map(|c| c.settings.clone())
                            .filter(|s| !s.is_empty());
                    }
                }
                self.workspace_store.scope_configs = scope_configs;
                self.workspace_store.apply_external_sync(metadata, tree);
            }
            ReconcileResult::None => {}
        }

        for id in ids_to_close {
            self.close_tab(&id);
        }
        self.apply_loaded_environments(envs);
        Ok(())
    }

    /// Applies collections discovered asynchronously off the UI thread.
    pub fn apply_loaded_collections(&mut self, collections: Vec<Collection>) -> usize {
        let mut loaded = 0;
        for col in collections {
            if !self.collections.iter().any(|c| c.id == col.id) {
                self.collections.push(col);
                loaded += 1;
            }
        }
        loaded
    }

    /// Discover and load collections from workspace directory (test helper).
    #[cfg(test)]
    pub fn load_workspace_collections(&mut self, dir: &Path) -> anyhow::Result<usize> {
        let mut loaded = 0;
        if !dir.exists() {
            return Ok(0);
        }
        let mut paths_to_check = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    paths_to_check.push(p);
                } else if p.is_dir() {
                    let dir_name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if aura_sync::workspace_meta::is_ignored_workspace_dir(dir_name) {
                        continue;
                    }
                    if let Ok(sub_entries) = std::fs::read_dir(&p) {
                        for sub in sub_entries.flatten() {
                            let sub_p = sub.path();
                            if sub_p.is_file() {
                                paths_to_check.push(sub_p);
                            }
                        }
                    }
                }
            }
        }

        for p in paths_to_check {
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if fname.ends_with(".collection.json")
                || fname.ends_with(".collection.toml")
                || fname.ends_with(".aura.json")
                || fname.ends_with(".aura.toml")
            {
                if let Ok(content) = std::fs::read_to_string(&p) {
                    if fname.ends_with(".json") {
                        if let Ok(col) = serde_json::from_str::<Collection>(&content) {
                            if !self.collections.iter().any(|c| c.id == col.id) {
                                self.collections.push(col);
                                loaded += 1;
                            }
                        }
                    } else if fname.ends_with(".toml") {
                        if let Ok(col) = toml::from_str::<Collection>(&content) {
                            if !self.collections.iter().any(|c| c.id == col.id) {
                                self.collections.push(col);
                                loaded += 1;
                            }
                        }
                    }
                }
            }
        }
        Ok(loaded)
    }

    /// Open request by collection and request IDs
    pub fn open_collection_request(&mut self, collection_id: &str, request_id: &str) -> bool {
        for col in &self.collections {
            if col.id == collection_id {
                if let Some(req) = col.requests.iter().find(|r| r.id == request_id) {
                    self.open_request(req.clone());
                    return true;
                }
                fn find_in_folders<'a>(
                    folders: &'a [Folder],
                    req_id: &str,
                ) -> Option<&'a AuraRequest> {
                    for f in folders {
                        if let Some(req) = f.requests.iter().find(|r| r.id == req_id) {
                            return Some(req);
                        }
                        if let Some(req) = find_in_folders(&f.subfolders, req_id) {
                            return Some(req);
                        }
                    }
                    None
                }
                if let Some(req) = find_in_folders(&col.folders, request_id) {
                    self.open_request(req.clone());
                    return true;
                }
            }
        }
        false
    }

    /// Open or focus a tab for a request
    pub fn open_request(&mut self, req: AuraRequest) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == req.id) {
            self.select_tab(pos);
        } else {
            for t in &mut self.tabs {
                t.is_active = false;
            }
            let new_tab = WorkspaceTab::new(req);
            self.tabs.push(new_tab);
            self.active_tab_index = self.tabs.len() - 1;
        }
    }

    /// Persistent `+` action: Append new untitled request
    pub fn new_request(&mut self) {
        let req = AuraRequest::new(
            "Untitled Request",
            HttpMethod::GET,
            "https://postman-echo.com/get",
        );
        self.open_request(req);
    }

    /// Opens the singleton Mock Server tab, or focuses it if already open.
    pub fn open_or_focus_mock_server_tab(&mut self) {
        if let Some(pos) = self.tabs.iter().position(|t| t.is_mock_server_tab()) {
            self.select_tab(pos);
            return;
        }
        for tab in &mut self.tabs {
            tab.is_active = false;
        }
        let new_tab = WorkspaceTab::new_mock_server();
        self.tabs.push(new_tab);
        self.active_tab_index = self.tabs.len() - 1;
        self.clear_setting_drafts();
    }

    /// Switch active tab by index
    pub fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            for t in &mut self.tabs {
                t.is_active = false;
            }
            self.tabs[index].is_active = true;
            self.active_tab_index = index;
            self.clear_setting_drafts();
            if let Some(col_target) = self.tabs[index]
                .scope_dir()
                .cloned()
                .or_else(|| self.tabs[index].file_path.clone())
            {
                self.sync_active_collection_for_path(&col_target);
            }
            self.ensure_valid_editor_tab_for_active();
            if self.tabs[index].is_mock_server_tab() {
                self.refresh_mock_profiles();
            }
        }
    }

    /// Navigate to the next tab in circular order
    pub fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            let next_idx = (self.active_tab_index + 1) % self.tabs.len();
            self.select_tab(next_idx);
        }
    }

    /// Navigate to the previous tab in circular order
    pub fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            let prev_idx = if self.active_tab_index == 0 {
                self.tabs.len() - 1
            } else {
                self.active_tab_index - 1
            };
            self.select_tab(prev_idx);
        }
    }

    /// Close tab by ID
    pub fn close_tab(&mut self, id: &str) {
        self.execution_service.cancel();
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            self.tabs.remove(pos);
            if self.tabs.is_empty() {
                self.active_tab_index = 0;
            } else if self.active_tab_index >= self.tabs.len() {
                self.active_tab_index = self.tabs.len() - 1;
                self.tabs[self.active_tab_index].is_active = true;
            } else {
                self.tabs[self.active_tab_index].is_active = true;
            }
        }
    }

    /// Close the active tab
    pub fn close_active_tab(&mut self) {
        if !self.tabs.is_empty() && self.active_tab_index < self.tabs.len() {
            let id = self.tabs[self.active_tab_index].id.clone();
            self.close_tab(&id);
        }
    }

    /// Close all unpinned tabs except `keep_tab_id`.
    pub fn close_other_tabs(&mut self, keep_tab_id: &str) {
        self.execution_service.cancel();
        crate::stores::session_store::close_other_tabs_in(
            &mut self.tabs,
            &mut self.active_tab_index,
            keep_tab_id,
        );
    }

    /// Close all unpinned tabs.
    pub fn close_all_tabs(&mut self) {
        self.execution_service.cancel();
        crate::stores::session_store::close_all_tabs_in(
            &mut self.tabs,
            &mut self.active_tab_index,
        );
    }

    /// Toggle pin state of `tab_id`, moving pinned tabs to the left of unpinned tabs.
    pub fn toggle_pin_tab(&mut self, tab_id: &str) -> Option<bool> {
        crate::stores::session_store::toggle_pin_tab_in(
            &mut self.tabs,
            &mut self.active_tab_index,
            tab_id,
        )
    }

    pub fn open_tab_context_menu(&mut self, tab_id: String, position: (f32, f32)) {
        self.workspace_store.close_context_menu();
        self.open_top_menu = None;
        self.active_tab_context_menu = Some(crate::app_state::TabContextMenuState {
            tab_id,
            position,
        });
    }

    pub fn dismiss_tab_context_menu(&mut self) {
        self.active_tab_context_menu = None;
    }

    /// Mark active tab as dirty or clean
    pub fn mark_active_tab_dirty(&mut self, is_dirty: bool) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.mark_dirty(is_dirty);
        }
    }

    /// Mark specific tab by ID as dirty or clean
    pub fn mark_tab_dirty(&mut self, id: &str, is_dirty: bool) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.mark_dirty(is_dirty);
        }
    }

    /// Checks if the active tab is currently marked dirty
    pub fn is_active_tab_dirty(&self) -> bool {
        self.tabs
            .get(self.active_tab_index)
            .map(|t| t.is_dirty)
            .unwrap_or(false)
    }

    /// Checks if a specific tab by ID is currently marked dirty
    pub fn is_tab_dirty(&self, id: &str) -> bool {
        self.tabs
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.is_dirty)
            .unwrap_or(false)
    }

    /// Updates in-memory scope store and dirty indicator for the active tab without disk I/O.
    /// Returns `Some((scope_dir, scope_config_opt))` if the active tab is a scope tab.
    pub fn save_active_tab_in_memory(&mut self) -> Option<(PathBuf, Option<ParentScopeConfig>)> {
        let mut scope_payload = None;
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.mark_dirty(false);
            if tab.is_scope_tab() {
                tab.sync_variables_from_rows();
                if let Some(dir) = tab.scope_dir().cloned() {
                    let cfg = tab.to_scope_config();
                    let opt = (!cfg.is_empty()).then_some(cfg);
                    self.workspace_store.set_scope_config(&dir, opt.clone());
                    scope_payload = Some((dir, opt));
                }
            }
            self.status_message = Some(format!("Saved: {}", tab.title));
        }
        scope_payload
    }

    /// Updates in-memory scope store and dirty indicator for auto-save of a specific tab by ID.
    /// Returns `(was_dirty, optional_scope_payload)` without performing disk I/O.
    pub fn auto_save_tab_in_memory(
        &mut self,
        id: &str,
    ) -> (bool, Option<(PathBuf, Option<ParentScopeConfig>)>) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            if tab.is_dirty {
                tab.mark_dirty(false);
                let mut scope_payload = None;
                if tab.is_scope_tab() {
                    tab.sync_variables_from_rows();
                    if let Some(dir) = tab.scope_dir().cloned() {
                        let cfg = tab.to_scope_config();
                        let opt = (!cfg.is_empty()).then_some(cfg);
                        self.workspace_store.set_scope_config(&dir, opt.clone());
                        scope_payload = Some((dir, opt));
                    }
                }
                self.status_message = Some(format!("Auto-saved: {}", tab.title));
                return (true, scope_payload);
            }
        }
        (false, None)
    }

    /// Save the active tab (persisting scope tabs to `<dir>/settings.toml`) and clear dirty indicator
    pub fn save_active_tab(&mut self) {
        if let Some((dir, opt)) = self.save_active_tab_in_memory() {
            let _ = aura_sync::workspace_meta::save_scope_config(&dir, opt.as_ref());
        }
    }

    /// Automatically saves the active tab if dirty, returning whether it was saved
    pub fn auto_save_active_tab(&mut self) -> bool {
        let Some(id) = self.tabs.get(self.active_tab_index).map(|t| t.id.clone()) else {
            return false;
        };
        self.auto_save_tab(&id)
    }

    /// Automatically saves a specific tab by ID if dirty, returning whether it was saved
    pub fn auto_save_tab(&mut self, id: &str) -> bool {
        let (saved, scope_payload) = self.auto_save_tab_in_memory(id);
        if let Some((dir, opt)) = scope_payload {
            let _ = aura_sync::workspace_meta::save_scope_config(&dir, opt.as_ref());
        }
        saved
    }

    /// Configures whether delayed auto-save is enabled
    pub fn set_auto_save_enabled(&mut self, enabled: bool) {
        self.auto_save_enabled = enabled;
    }

    /// Configures the auto-save debounce delay in milliseconds
    pub fn set_auto_save_delay_ms(&mut self, delay_ms: u64) {
        self.auto_save_delay_ms = delay_ms;
    }
}
