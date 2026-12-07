//! Workspace Domain Store: Manages collections, folders, and request files.

use anyhow::Result;
use aura_core::model::{AuraRequest, Collection, HttpMethod, ParentScopeConfig, SettingSource};
use aura_sync::toml_to_request;
use aura_sync::workspace_meta::WorkspaceMetadata;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Node in the hierarchical workspace sidebar tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceTreeNode {
    Folder {
        name: String,
        path: PathBuf,
        is_expanded: bool,
        children: Vec<WorkspaceTreeNode>,
    },
    Request {
        name: String,
        path: PathBuf,
        method: HttpMethod,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClipboardPayload {
    Request(PathBuf),
    Folder(PathBuf),
}

impl ClipboardPayload {
    pub fn path(&self) -> &Path {
        match self {
            ClipboardPayload::Request(p) => p.as_path(),
            ClipboardPayload::Folder(p) => p.as_path(),
        }
    }

    pub fn is_folder(&self) -> bool {
        matches!(self, ClipboardPayload::Folder(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DragPlacement {
    Above,
    Inside,
    Below,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarDragState {
    pub dragging_path: PathBuf,
    pub hover_target_path: PathBuf,
    pub placement: DragPlacement,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContextMenuState {
    pub target_path: PathBuf,
    pub is_folder: bool,
    pub position: (f32, f32),
}

impl WorkspaceTreeNode {
    pub fn name(&self) -> &str {
        match self {
            WorkspaceTreeNode::Folder { name, .. } => name.as_str(),
            WorkspaceTreeNode::Request { name, .. } => name.as_str(),
        }
    }

    pub fn path(&self) -> &Path {
        match self {
            WorkspaceTreeNode::Folder { path, .. } => path.as_path(),
            WorkspaceTreeNode::Request { path, .. } => path.as_path(),
        }
    }

    pub fn is_folder(&self) -> bool {
        matches!(self, WorkspaceTreeNode::Folder { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceCollectionState {
    pub id: String,
    pub name: String,
    pub root_path: PathBuf,
    pub metadata: WorkspaceMetadata,
    #[serde(default)]
    pub active_environment_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<aura_core::model::InheritableSettings>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspaceStore {
    pub collections: Vec<Collection>,
    pub workspace_id: String,
    pub workspace_name: String,
    pub workspace_manifest_path: Option<PathBuf>,
    pub linked_collections: Vec<WorkspaceCollectionState>,
    pub active_collection_id: Option<String>,
    pub workspace_root: Option<PathBuf>,
    pub metadata: Option<WorkspaceMetadata>,
    pub tree: Vec<WorkspaceTreeNode>,
    pub selected_path: Option<PathBuf>,
    pub clipboard_item: Option<ClipboardPayload>,
    pub active_context_menu: Option<ContextMenuState>,
    pub drag_state: Option<SidebarDragState>,
    #[serde(default)]
    pub scope_configs: HashMap<PathBuf, ParentScopeConfig>,
}

impl WorkspaceStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn visible_nodes(&self) -> Vec<&WorkspaceTreeNode> {
        let mut result = Vec::new();
        collect_visible_nodes(&self.tree, &mut result);
        result
    }

    pub fn select_node(&mut self, path: PathBuf) {
        self.selected_path = Some(path);
    }

    pub fn select_next_node(&mut self) {
        let visible = self.visible_nodes();
        if visible.is_empty() {
            return;
        }
        match &self.selected_path {
            None => {
                self.selected_path = Some(visible[0].path().to_path_buf());
            }
            Some(current) => {
                if let Some(pos) = visible.iter().position(|n| n.path() == current) {
                    let next_idx = (pos + 1).min(visible.len() - 1);
                    self.selected_path = Some(visible[next_idx].path().to_path_buf());
                } else {
                    self.selected_path = Some(visible[0].path().to_path_buf());
                }
            }
        }
    }

    pub fn select_prev_node(&mut self) {
        let visible = self.visible_nodes();
        if visible.is_empty() {
            return;
        }
        match &self.selected_path {
            None => {
                self.selected_path = Some(visible[0].path().to_path_buf());
            }
            Some(current) => {
                if let Some(pos) = visible.iter().position(|n| n.path() == current) {
                    let prev_idx = pos.saturating_sub(1);
                    self.selected_path = Some(visible[prev_idx].path().to_path_buf());
                } else {
                    self.selected_path = Some(visible[0].path().to_path_buf());
                }
            }
        }
    }

    pub fn expand_selected(&mut self) {
        if let Some(path) = self.selected_path.clone() {
            set_folder_expanded_recursive(&mut self.tree, &path, true);
        }
    }

    pub fn collapse_selected(&mut self) {
        if let Some(path) = self.selected_path.clone() {
            set_folder_expanded_recursive(&mut self.tree, &path, false);
        }
    }

    pub fn copy_selected(&mut self) {
        if let Some(selected) = &self.selected_path {
            if let Some(node) = find_node_recursive(&self.tree, selected) {
                match node {
                    WorkspaceTreeNode::Folder { path, .. } => {
                        self.clipboard_item = Some(ClipboardPayload::Folder(path.clone()));
                    }
                    WorkspaceTreeNode::Request { path, .. } => {
                        self.clipboard_item = Some(ClipboardPayload::Request(path.clone()));
                    }
                }
            } else if selected.extension().is_some() {
                self.clipboard_item = Some(ClipboardPayload::Request(selected.clone()));
            } else {
                self.clipboard_item = Some(ClipboardPayload::Folder(selected.clone()));
            }
        }
    }

    pub fn clear_clipboard(&mut self) {
        self.clipboard_item = None;
    }

    pub fn open_context_menu(&mut self, target_path: PathBuf, is_folder: bool, pos: (f32, f32)) {
        self.active_context_menu = Some(ContextMenuState {
            target_path,
            is_folder,
            position: pos,
        });
    }

    pub fn close_context_menu(&mut self) {
        self.active_context_menu = None;
    }

    pub fn set_drag_state(&mut self, state: Option<SidebarDragState>) {
        self.drag_state = state;
    }

    /// Sets the active workspace with root, metadata, and tree (single-collection / legacy).
    pub fn set_workspace(
        &mut self,
        root: PathBuf,
        metadata: WorkspaceMetadata,
        tree: Vec<WorkspaceTreeNode>,
    ) {
        self.workspace_root = Some(root);
        self.metadata = Some(metadata);
        self.tree = tree;
    }

    /// Sets a multi-collection workspace state.
    pub fn set_multi_collection_workspace(
        &mut self,
        id: String,
        name: String,
        manifest_path: Option<PathBuf>,
        collections: Vec<WorkspaceCollectionState>,
        active_collection_id: Option<String>,
        tree: Vec<WorkspaceTreeNode>,
    ) {
        self.workspace_id = id;
        self.workspace_name = name;
        self.workspace_manifest_path = manifest_path;
        self.linked_collections = collections;
        self.active_collection_id =
            active_collection_id.or_else(|| self.linked_collections.first().map(|c| c.id.clone()));
        if let Some(active) = self.active_collection().cloned() {
            self.workspace_root = Some(active.root_path);
            self.metadata = Some(active.metadata);
        } else {
            self.workspace_root = None;
            self.metadata = None;
        }
        self.tree = tree;
    }

    /// Returns true if `path` is the root directory of a linked collection.
    pub fn is_collection_root(&self, path: &Path) -> bool {
        self.linked_collections.iter().any(|c| c.root_path == path)
    }

    /// Finds the linked collection that owns `path` (either equal to or a descendant of `root_path`).
    pub fn collection_for_path(&self, path: &Path) -> Option<&WorkspaceCollectionState> {
        self.linked_collections
            .iter()
            .filter(|c| path == c.root_path || path.starts_with(&c.root_path))
            .max_by_key(|c| c.root_path.as_os_str().len())
    }

    /// Mutable variant of `collection_for_path`.
    pub fn collection_for_path_mut(
        &mut self,
        path: &Path,
    ) -> Option<&mut WorkspaceCollectionState> {
        let idx = self
            .linked_collections
            .iter()
            .enumerate()
            .filter(|(_, c)| path == c.root_path || path.starts_with(&c.root_path))
            .max_by_key(|(_, c)| c.root_path.as_os_str().len())
            .map(|(i, _)| i)?;
        self.linked_collections.get_mut(idx)
    }

    /// Returns the collection root path for `path`, falling back to `workspace_root`.
    pub fn collection_root_for_path(&self, path: &Path) -> Option<PathBuf> {
        self.collection_for_path(path)
            .map(|c| c.root_path.clone())
            .or_else(|| self.workspace_root.clone())
    }

    /// Stores or removes the `ParentScopeConfig` for `dir` and keeps linked collection settings in sync.
    pub fn set_scope_config(&mut self, dir: &Path, config: Option<ParentScopeConfig>) {
        let effective = config.filter(|c| !c.is_empty());
        match &effective {
            Some(cfg) => {
                self.scope_configs.insert(dir.to_path_buf(), cfg.clone());
            }
            None => {
                self.scope_configs.remove(dir);
            }
        }
        if let Some(col) = self
            .linked_collections
            .iter_mut()
            .find(|c| c.root_path == dir)
        {
            col.settings = effective.map(|c| c.settings).filter(|s| !s.is_empty());
        }
    }

    /// Returns ancestor scopes for `path` in top-down order (`[Collection, OuterFolder, ..., ImmediateParentFolder]`).
    /// For a collection root itself, returns empty. For a nested folder, returns scopes strictly above it.
    pub fn ancestor_scopes_for_path(
        &self,
        path: &Path,
    ) -> Vec<(SettingSource, &ParentScopeConfig)> {
        let Some(collection_root) = self.collection_root_for_path(path) else {
            return Vec::new();
        };
        if path == collection_root {
            return Vec::new();
        }
        let Some(stop_dir) = path.parent() else {
            return Vec::new();
        };
        let Ok(rel) = stop_dir.strip_prefix(&collection_root) else {
            return Vec::new();
        };

        let col_name = self
            .collection_for_path(&collection_root)
            .map(|c| c.name.clone())
            .or_else(|| self.metadata.as_ref().map(|m| m.name.clone()))
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| {
                collection_root
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Collection")
                    .to_string()
            });

        let mut out = Vec::new();
        if let Some(cfg) = self.scope_configs.get(&collection_root) {
            out.push((SettingSource::Collection(col_name), cfg));
        }

        let mut cur = collection_root;
        for comp in rel.components() {
            if let Component::Normal(seg) = comp {
                cur.push(seg);
                if let Some(cfg) = self.scope_configs.get(&cur) {
                    let folder_name = seg.to_string_lossy().to_string();
                    out.push((SettingSource::Folder(folder_name), cfg));
                }
            }
        }

        out
    }

    /// Formats a forward-slash-normalized path relative to the owning collection root.
    /// For a collection root itself, returns the collection folder name.
    pub fn relative_path_for(&self, path: &Path) -> String {
        if let Some(root) = self.collection_root_for_path(path) {
            if path == root {
                return root
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| root.to_string_lossy().replace('\\', "/"));
            }
            if let Ok(rel) = path.strip_prefix(&root) {
                let formatted = rel.to_string_lossy().replace('\\', "/");
                if !formatted.is_empty() {
                    return formatted;
                }
            }
        }
        path.file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| path.to_string_lossy().replace('\\', "/"))
    }

    /// Returns the currently active linked collection.
    pub fn active_collection(&self) -> Option<&WorkspaceCollectionState> {
        if let Some(id) = &self.active_collection_id {
            if let Some(c) = self.linked_collections.iter().find(|c| &c.id == id) {
                return Some(c);
            }
        }
        self.linked_collections.first()
    }

    /// Mutable variant of `active_collection`.
    pub fn active_collection_mut(&mut self) -> Option<&mut WorkspaceCollectionState> {
        if let Some(id) = self.active_collection_id.clone() {
            if let Some(pos) = self.linked_collections.iter().position(|c| c.id == id) {
                return self.linked_collections.get_mut(pos);
            }
        }
        self.linked_collections.first_mut()
    }

    /// Switches the active collection by ID and updates `workspace_root` / `metadata`.
    pub fn set_active_collection(&mut self, id: &str) {
        if let Some(col) = self.linked_collections.iter().find(|c| c.id == id).cloned() {
            self.active_collection_id = Some(col.id);
            self.workspace_root = Some(col.root_path);
            self.metadata = Some(col.metadata);
        }
    }

    /// Builds a `WorkspaceManifest` snapshot from the current store state.
    pub fn to_manifest(
        &self,
        open_tabs: Vec<String>,
        active_tab: Option<String>,
    ) -> aura_core::model::WorkspaceManifest {
        let active_env = self
            .active_collection()
            .and_then(|c| c.active_environment_id.clone());
        aura_core::model::WorkspaceManifest {
            version: 1,
            id: if self.workspace_id.is_empty() {
                uuid::Uuid::new_v4().to_string()
            } else {
                self.workspace_id.clone()
            },
            name: if self.workspace_name.is_empty() {
                "Default Workspace".to_string()
            } else {
                self.workspace_name.clone()
            },
            collections: self
                .linked_collections
                .iter()
                .map(|c| aura_core::model::CollectionMeta {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    path: c.root_path.clone(),
                    active_environment_id: c.active_environment_id.clone(),
                })
                .collect(),
            active_collection_id: self.active_collection_id.clone(),
            active_environment_id: active_env,
            open_tabs,
            active_tab,
        }
    }

    /// Applies external sync updates while preserving folder expansion state.
    pub fn apply_external_sync(
        &mut self,
        metadata: WorkspaceMetadata,
        mut new_tree: Vec<WorkspaceTreeNode>,
    ) {
        let mut expansion_states = HashMap::new();
        collect_expansion_states(&self.tree, &mut expansion_states);
        restore_expansion_states(&mut new_tree, &expansion_states);

        self.metadata = Some(metadata);
        self.tree = new_tree;
    }

    /// Toggles folder expanded/collapsed state.
    pub fn toggle_folder_expanded(&mut self, path: &Path) {
        toggle_folder_recursive(&mut self.tree, path);
    }

    /// Sets the expanded/collapsed state for all folders in the workspace tree.
    pub fn set_all_folders_expanded(&mut self, expanded: bool) {
        set_all_folders_expanded_recursive(&mut self.tree, expanded);
    }

    /// Renames a node and updates descendant paths if it is a directory.
    pub fn apply_rename(&mut self, old_path: &Path, new_path: &Path, new_name: &str) {
        rename_node_recursive(&mut self.tree, old_path, new_path, new_name);
        if let (Some(root), Some(meta)) = (&self.workspace_root, &mut self.metadata) {
            if let Ok(rel) = old_path.strip_prefix(root) {
                let _ = meta.rename_item(rel, new_name);
            }
        }
        let matching_keys: Vec<PathBuf> = self
            .scope_configs
            .keys()
            .filter(|k| *k == old_path || k.starts_with(old_path))
            .cloned()
            .collect();
        for k in matching_keys {
            if let Some(cfg) = self.scope_configs.remove(&k) {
                let updated = if k == old_path {
                    new_path.to_path_buf()
                } else if let Ok(suffix) = k.strip_prefix(old_path) {
                    new_path.join(suffix)
                } else {
                    k
                };
                self.scope_configs.insert(updated, cfg);
            }
        }
    }

    /// Deletes a node by path.
    pub fn apply_delete(&mut self, target_path: &Path) {
        delete_node_recursive(&mut self.tree, target_path);
        if let (Some(root), Some(meta)) = (&self.workspace_root, &mut self.metadata) {
            if let Ok(rel) = target_path.strip_prefix(root) {
                let _ = meta.remove_item(rel);
            }
        }
        self.scope_configs
            .retain(|k, _| k != target_path && !k.starts_with(target_path));
    }

    /// Reorders a node into a target parent container at an insert index.
    pub fn apply_reorder(&mut self, source_path: &Path, target_parent: &Path, insert_index: usize) {
        if let Some(removed_node) = extract_node_recursive(&mut self.tree, source_path) {
            insert_node_recursive(&mut self.tree, target_parent, insert_index, removed_node);
        }
        if let (Some(root), Some(meta)) = (&self.workspace_root, &mut self.metadata) {
            if let (Ok(source_rel), Ok(target_rel)) = (
                source_path.strip_prefix(root),
                target_parent.strip_prefix(root),
            ) {
                let _ = meta.move_item(source_rel, target_rel, insert_index);
            }
        }
    }

    /// Load collections from a directory (legacy support)
    pub fn load_workspace_collections(&mut self, dir: &Path) -> Result<usize> {
        let mut count = 0;
        if !dir.exists() {
            return Ok(0);
        }

        self.workspace_root = Some(dir.to_path_buf());

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let Some(col_name) = path.file_name().map(|n| n.to_string_lossy().into_owned())
                else {
                    continue;
                };
                if aura_sync::workspace_meta::is_ignored_workspace_dir(&col_name) {
                    continue;
                }
                let mut col = Collection {
                    id: uuid::Uuid::new_v4().to_string(),
                    name: col_name,
                    auth: aura_core::model::AuthConfig::Inherit,
                    variables: std::collections::HashMap::new(),
                    requests: Vec::new(),
                    folders: Vec::new(),
                };

                let mut req_files = Vec::new();
                for sub in fs::read_dir(&path)? {
                    let sub = sub?;
                    let sub_path = sub.path();
                    let is_req_file = sub_path.is_file()
                        && (sub_path.extension().and_then(|s| s.to_str()) == Some("aura")
                            || sub_path.extension().and_then(|s| s.to_str()) == Some("toml"));
                    if is_req_file {
                        if let Ok(content) = fs::read_to_string(&sub_path) {
                            if let Ok(req) = aura_parser::parse_request(&content) {
                                req_files.push(req);
                            } else if let Ok(req) = toml_to_request(&content, None) {
                                req_files.push(req);
                            }
                        }
                    }
                }

                if req_files.is_empty() {
                    req_files.push(AuraRequest::new(
                        "Sample Request",
                        HttpMethod::GET,
                        "https://postman-echo.com/get",
                    ));
                }

                col.requests = req_files;
                count += col.requests.len();
                self.collections.push(col);
            }
        }

        Ok(count)
    }

    /// Flatten all requests across collections
    pub fn all_requests(&self) -> Vec<AuraRequest> {
        let mut reqs = Vec::new();
        for col in &self.collections {
            reqs.extend(col.requests.clone());
            for folder in &col.folders {
                reqs.extend(folder.requests.clone());
            }
        }
        reqs
    }

    pub fn add_collection(&mut self, collection: Collection) {
        self.collections.push(collection);
    }

    /// Returns all folders in the workspace tree in depth-first order.
    pub fn all_folders(&self) -> Vec<PathBuf> {
        let mut folders = Vec::new();
        collect_folders_recursive(&self.tree, &mut folders);
        folders
    }
}

fn collect_folders_recursive(nodes: &[WorkspaceTreeNode], out: &mut Vec<PathBuf>) {
    for node in nodes {
        if let WorkspaceTreeNode::Folder { path, children, .. } = node {
            out.push(path.clone());
            collect_folders_recursive(children, out);
        }
    }
}

fn collect_expansion_states(nodes: &[WorkspaceTreeNode], map: &mut HashMap<PathBuf, bool>) {
    for node in nodes {
        if let WorkspaceTreeNode::Folder {
            path,
            is_expanded,
            children,
            ..
        } = node
        {
            map.insert(path.clone(), *is_expanded);
            collect_expansion_states(children, map);
        }
    }
}

fn restore_expansion_states(nodes: &mut [WorkspaceTreeNode], map: &HashMap<PathBuf, bool>) {
    for node in nodes {
        if let WorkspaceTreeNode::Folder {
            path,
            is_expanded,
            children,
            ..
        } = node
        {
            if let Some(&expanded) = map.get(path) {
                *is_expanded = expanded;
            }
            restore_expansion_states(children, map);
        }
    }
}

fn toggle_folder_recursive(nodes: &mut [WorkspaceTreeNode], target: &Path) -> bool {
    for node in nodes {
        if let WorkspaceTreeNode::Folder {
            path,
            is_expanded,
            children,
            ..
        } = node
        {
            if path == target {
                *is_expanded = !*is_expanded;
                return true;
            }
            if toggle_folder_recursive(children, target) {
                return true;
            }
        }
    }
    false
}

fn set_all_folders_expanded_recursive(nodes: &mut [WorkspaceTreeNode], expanded: bool) {
    for node in nodes {
        if let WorkspaceTreeNode::Folder {
            is_expanded,
            children,
            ..
        } = node
        {
            *is_expanded = expanded;
            set_all_folders_expanded_recursive(children, expanded);
        }
    }
}

fn rename_node_recursive(
    nodes: &mut [WorkspaceTreeNode],
    old_path: &Path,
    new_path: &Path,
    new_name: &str,
) -> bool {
    for node in nodes {
        match node {
            WorkspaceTreeNode::Folder {
                name,
                path,
                children,
                ..
            } => {
                if path == old_path {
                    *name = new_name.to_string();
                    *path = new_path.to_path_buf();
                    update_descendant_paths(children, old_path, new_path);
                    return true;
                }
                if rename_node_recursive(children, old_path, new_path, new_name) {
                    return true;
                }
            }
            WorkspaceTreeNode::Request { name, path, .. } => {
                if path == old_path {
                    *name = new_name.to_string();
                    *path = new_path.to_path_buf();
                    return true;
                }
            }
        }
    }
    false
}

fn update_descendant_paths(nodes: &mut [WorkspaceTreeNode], old_prefix: &Path, new_prefix: &Path) {
    for node in nodes {
        match node {
            WorkspaceTreeNode::Folder { path, children, .. } => {
                if let Ok(suffix) = path.strip_prefix(old_prefix) {
                    *path = new_prefix.join(suffix);
                }
                update_descendant_paths(children, old_prefix, new_prefix);
            }
            WorkspaceTreeNode::Request { path, .. } => {
                if let Ok(suffix) = path.strip_prefix(old_prefix) {
                    *path = new_prefix.join(suffix);
                }
            }
        }
    }
}

fn delete_node_recursive(nodes: &mut Vec<WorkspaceTreeNode>, target: &Path) -> bool {
    if let Some(pos) = nodes.iter().position(|n| n.path() == target) {
        nodes.remove(pos);
        return true;
    }
    for node in nodes {
        if let WorkspaceTreeNode::Folder { children, .. } = node {
            if delete_node_recursive(children, target) {
                return true;
            }
        }
    }
    false
}

fn extract_node_recursive(
    nodes: &mut Vec<WorkspaceTreeNode>,
    target: &Path,
) -> Option<WorkspaceTreeNode> {
    if let Some(pos) = nodes.iter().position(|n| n.path() == target) {
        return Some(nodes.remove(pos));
    }
    for node in nodes {
        if let WorkspaceTreeNode::Folder { children, .. } = node {
            if let Some(found) = extract_node_recursive(children, target) {
                return Some(found);
            }
        }
    }
    None
}

fn insert_node_recursive(
    nodes: &mut Vec<WorkspaceTreeNode>,
    target_parent: &Path,
    insert_index: usize,
    node_to_insert: WorkspaceTreeNode,
) -> bool {
    // If target parent is empty or matches root
    if target_parent.as_os_str().is_empty() {
        let idx = insert_index.min(nodes.len());
        nodes.insert(idx, node_to_insert);
        return true;
    }

    for node in nodes.iter_mut() {
        if let WorkspaceTreeNode::Folder { path, children, .. } = node {
            if path == target_parent {
                let idx = insert_index.min(children.len());
                children.insert(idx, node_to_insert);
                return true;
            }
            if insert_node_recursive(
                children,
                target_parent,
                insert_index,
                node_to_insert.clone(),
            ) {
                return true;
            }
        }
    }

    false
}

fn collect_visible_nodes<'a>(nodes: &'a [WorkspaceTreeNode], out: &mut Vec<&'a WorkspaceTreeNode>) {
    for node in nodes {
        out.push(node);
        if let WorkspaceTreeNode::Folder {
            is_expanded,
            children,
            ..
        } = node
        {
            if *is_expanded {
                collect_visible_nodes(children, out);
            }
        }
    }
}

fn find_node_recursive<'a>(
    nodes: &'a [WorkspaceTreeNode],
    target: &Path,
) -> Option<&'a WorkspaceTreeNode> {
    for node in nodes {
        if node.path() == target {
            return Some(node);
        }
        if let WorkspaceTreeNode::Folder { children, .. } = node {
            if let Some(found) = find_node_recursive(children, target) {
                return Some(found);
            }
        }
    }
    None
}

fn set_folder_expanded_recursive(
    nodes: &mut [WorkspaceTreeNode],
    target: &Path,
    expanded: bool,
) -> bool {
    for node in nodes {
        if let WorkspaceTreeNode::Folder {
            path,
            is_expanded,
            children,
            ..
        } = node
        {
            if path == target {
                *is_expanded = expanded;
                return true;
            }
            if set_folder_expanded_recursive(children, target, expanded) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_workspace_collections_handles_missing_and_ignored_dirs() {
        let mut store = WorkspaceStore::new();
        let missing = std::env::temp_dir().join(format!("aura_missing_{}", uuid::Uuid::new_v4()));
        assert_eq!(store.load_workspace_collections(&missing).unwrap(), 0);

        let root = std::env::temp_dir().join(format!("aura_ws_store_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::create_dir_all(root.join("users")).unwrap();
        std::fs::write(
            root.join("users").join("list.aura"),
            "version = \"1.0\"\nname = \"List\"\nmethod = \"GET\"\nurl = \"https://example.com\"\n",
        )
        .unwrap();

        let count = store.load_workspace_collections(&root).unwrap();
        assert_eq!(count, 1);
        assert_eq!(store.collections.len(), 1);
        assert_eq!(store.collections[0].name, "users");
        assert_eq!(store.collections[0].requests.len(), 1);

        let _ = std::fs::remove_dir_all(&root);
    }
}
