//! Session Domain Store: Tracks open document tabs, active selection, and dirty states.

use aura_core::model::{
    AuraRequest, AuraResponse, AuthConfig, HttpMethod, InheritableSettings, ParentScopeConfig,
    RequestSettings,
};
use serde::{Deserialize, Serialize};

use std::path::{Path, PathBuf};

/// Distinguishes regular HTTP/protocol request tabs from Collection/Folder scope configuration tabs and the Mock Server tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TabKind {
    #[default]
    Request,
    CollectionScope {
        root_path: PathBuf,
    },
    FolderScope {
        path: PathBuf,
        collection_root: PathBuf,
    },
    MockServer,
}

/// Represents an open tab in the multi-tab workspace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceTab {
    pub id: String,
    #[serde(default)]
    pub kind: TabKind,
    pub title: String,
    pub method: HttpMethod,
    pub is_dirty: bool,
    pub is_active: bool,
    #[serde(default)]
    pub is_pinned: bool,
    pub request: AuraRequest,
    pub response: Option<AuraResponse>,
    pub file_path: Option<PathBuf>,
    pub spec_buffer: Option<String>,
    pub spec_error: Option<String>,
    #[serde(skip)]
    pub variable_rows: Vec<(String, String, bool)>,
}

impl WorkspaceTab {
    pub fn new(request: AuraRequest) -> Self {
        let mut variable_rows: Vec<(String, String, bool)> = request
            .variables
            .iter()
            .map(|(k, v)| (k.clone(), v.clone(), true))
            .chain(
                request
                    .disabled_variables
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone(), false)),
            )
            .collect();
        variable_rows.sort_by(|a, b| a.0.cmp(&b.0));
        Self {
            id: request.id.clone(),
            kind: TabKind::Request,
            title: request.name.clone(),
            method: request.method,
            is_dirty: false,
            is_active: true,
            is_pinned: false,
            request,
            response: None,
            file_path: None,
            spec_buffer: None,
            spec_error: None,
            variable_rows,
        }
    }

    pub fn new_mock_server() -> Self {
        Self {
            id: "__mock_server__".to_string(),
            kind: TabKind::MockServer,
            title: "Mock Server".to_string(),
            method: HttpMethod::GET,
            is_dirty: false,
            is_active: true,
            is_pinned: false,
            request: AuraRequest::new("Mock Server", HttpMethod::GET, ""),
            response: None,
            file_path: None,
            spec_buffer: None,
            spec_error: None,
            variable_rows: Vec::new(),
        }
    }

    pub fn is_scope_tab(&self) -> bool {
        matches!(
            self.kind,
            TabKind::CollectionScope { .. } | TabKind::FolderScope { .. }
        )
    }

    pub fn is_mock_server_tab(&self) -> bool {
        matches!(self.kind, TabKind::MockServer)
    }

    pub fn scope_dir(&self) -> Option<&PathBuf> {
        match &self.kind {
            TabKind::CollectionScope { root_path } => Some(root_path),
            TabKind::FolderScope { path, .. } => Some(path),
            TabKind::Request | TabKind::MockServer => None,
        }
    }

    pub fn scope_collection_root(&self) -> Option<&PathBuf> {
        match &self.kind {
            TabKind::CollectionScope { root_path } => Some(root_path),
            TabKind::FolderScope {
                collection_root, ..
            } => Some(collection_root),
            TabKind::Request | TabKind::MockServer => None,
        }
    }

    /// Returns the on-disk path associated with this tab (request file or scope directory), if saved.
    pub fn resolved_disk_path(&self) -> Option<PathBuf> {
        self.file_path
            .clone()
            .or_else(|| self.scope_dir().cloned())
    }

    pub fn from_scope_config(kind: TabKind, title: String, config: &ParentScopeConfig) -> Self {
        let mut req = AuraRequest::new(title.clone(), HttpMethod::GET, "");
        req.headers = config.headers.clone();
        req.variables = config.variables.clone();
        req.disabled_variables = config.disabled_variables.clone();
        req.auth = config.auth.clone().unwrap_or(AuthConfig::Inherit);
        req.scripts = config.scripts.clone();
        req.settings = RequestSettings {
            inherit_auth: true,
            verify_ssl: config.settings.verify_ssl,
            follow_redirects: config.settings.follow_redirects,
            max_redirects: config.settings.max_redirects,
            timeout_ms: config.settings.timeout_ms,
            client_cert: None,
            proxy: None,
        };
        let mut tab = Self::new(req);
        tab.kind = kind;
        tab.title = title;
        tab.file_path = None;
        tab.is_dirty = false;
        tab
    }

    pub fn to_scope_config(&self) -> ParentScopeConfig {
        ParentScopeConfig {
            settings: InheritableSettings {
                verify_ssl: self.request.settings.verify_ssl,
                follow_redirects: self.request.settings.follow_redirects,
                max_redirects: self.request.settings.max_redirects,
                timeout_ms: self.request.settings.timeout_ms,
            },
            auth: match &self.request.auth {
                AuthConfig::Inherit => None,
                other => Some(other.clone()),
            },
            headers: self.request.headers.clone(),
            variables: self.request.variables.clone(),
            disabled_variables: self.request.disabled_variables.clone(),
            scripts: self.request.scripts.clone(),
        }
    }

    pub fn sync_variables_from_rows(&mut self) {
        self.request.variables.clear();
        self.request.disabled_variables.clear();
        for (k, v, enabled) in &self.variable_rows {
            let trimmed = k.trim();
            if !trimmed.is_empty() {
                if *enabled {
                    self.request
                        .variables
                        .insert(trimmed.to_string(), v.clone());
                } else {
                    self.request
                        .disabled_variables
                        .insert(trimmed.to_string(), v.clone());
                }
            }
        }
    }

    pub fn sync_rows_from_variables(&mut self) {
        let mut rows: Vec<(String, String, bool)> = self
            .request
            .variables
            .iter()
            .map(|(k, v)| (k.clone(), v.clone(), true))
            .chain(
                self.request
                    .disabled_variables
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone(), false)),
            )
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        self.variable_rows = rows;
    }

    pub fn badge_color(&self) -> &'static str {
        self.method.badge_color()
    }

    pub fn mark_dirty(&mut self, is_dirty: bool) {
        self.is_dirty = is_dirty;
    }

    pub fn ensure_spec_buffer(&mut self) {
        if self.spec_buffer.is_none() {
            self.spec_buffer = Some(aura_parser::request_to_spec(&self.request));
            self.spec_error = None;
        }
    }

    pub fn sync_spec_from_request(&mut self) {
        if self.spec_error.is_none() {
            self.spec_buffer = Some(aura_parser::request_to_spec(&self.request));
        }
    }

    pub fn update_spec_buffer(&mut self, text: String) {
        self.spec_buffer = Some(text.clone());
        self.mark_dirty(true);

        match aura_parser::parse_request(&text) {
            Ok(parsed) => {
                self.request = parsed;
                self.title = self.request.name.clone();
                self.method = self.request.method;
                self.sync_rows_from_variables();
                self.spec_error = None;
            }
            Err(err) => {
                self.spec_error = Some(err);
            }
        }
    }

    pub fn revert_spec_buffer(&mut self) {
        self.spec_buffer = Some(aura_parser::request_to_spec(&self.request));
        self.spec_error = None;
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionStore {
    pub tabs: Vec<WorkspaceTab>,
    pub active_tab_index: usize,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Open a new Untitled request tab
    pub fn new_request(&mut self) {
        let req = AuraRequest::new(
            "Untitled Request",
            HttpMethod::GET,
            "https://postman-echo.com/get",
        );
        self.open_request(req);
    }

    /// Open a request into a tab
    pub fn open_request(&mut self, request: AuraRequest) {
        for tab in &mut self.tabs {
            tab.is_active = false;
        }

        let new_tab = WorkspaceTab::new(request);
        self.tabs.push(new_tab);
        self.active_tab_index = self.tabs.len() - 1;
    }

    /// Open a request backed by a file path, activating existing tab if already open.
    pub fn open_request_file(&mut self, request: AuraRequest, path: PathBuf) {
        if let Some(pos) = self
            .tabs
            .iter()
            .position(|t| t.file_path.as_ref() == Some(&path))
        {
            self.select_tab(pos);
            return;
        }

        for tab in &mut self.tabs {
            tab.is_active = false;
        }

        let mut new_tab = WorkspaceTab::new(request);
        if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
            new_tab.title = file_name.to_string();
        }
        new_tab.file_path = Some(path);
        self.tabs.push(new_tab);
        self.active_tab_index = self.tabs.len() - 1;
    }

    /// Updates tab titles and paths when a file or directory is renamed.
    pub fn handle_item_renamed(&mut self, old_path: &Path, new_path: &Path, new_name: &str) {
        for tab in &mut self.tabs {
            if let Some(ref fp) = tab.file_path.clone() {
                if fp == old_path {
                    tab.file_path = Some(new_path.to_path_buf());
                    tab.title = new_name.to_string();
                } else if let Ok(suffix) = fp.strip_prefix(old_path) {
                    tab.file_path = Some(new_path.join(suffix));
                }
            }
            match &mut tab.kind {
                TabKind::CollectionScope { root_path } => {
                    if root_path.as_path() == old_path {
                        *root_path = new_path.to_path_buf();
                        tab.title = new_name.to_string();
                    }
                }
                TabKind::FolderScope {
                    path,
                    collection_root,
                } => {
                    if path.as_path() == old_path {
                        *path = new_path.to_path_buf();
                        tab.title = new_name.to_string();
                    } else if let Ok(suffix) = path.strip_prefix(old_path) {
                        *path = new_path.join(suffix);
                    }
                    if collection_root.as_path() == old_path {
                        *collection_root = new_path.to_path_buf();
                    }
                }
                TabKind::Request | TabKind::MockServer => {}
            }
        }
    }

    /// Closes tabs corresponding to a deleted file or folder.
    pub fn handle_item_deleted(&mut self, deleted_path: &Path) {
        let matching_ids: Vec<String> = self
            .tabs
            .iter()
            .filter(|t| {
                let file_match = t
                    .file_path
                    .as_ref()
                    .is_some_and(|fp| fp == deleted_path || fp.starts_with(deleted_path));
                let scope_match = t
                    .scope_dir()
                    .is_some_and(|sd| sd == deleted_path || sd.starts_with(deleted_path));
                file_match || scope_match
            })
            .map(|t| t.id.clone())
            .collect();

        for id in matching_ids {
            self.close_tab(&id);
        }
    }

    /// Select active tab by index
    pub fn select_tab(&mut self, index: usize) {
        if index < self.tabs.len() {
            for tab in &mut self.tabs {
                tab.is_active = false;
            }
            self.tabs[index].is_active = true;
            self.active_tab_index = index;
        }
    }

    /// Close tab by id with safe fallback
    pub fn close_tab(&mut self, tab_id: &str) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == tab_id) {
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
        if !self.tabs.is_empty() {
            let id = self.tabs[self.active_tab_index].id.clone();
            self.close_tab(&id);
        }
    }

    /// Close all unpinned tabs except `keep_tab_id`.
    pub fn close_other_tabs(&mut self, keep_tab_id: &str) {
        close_other_tabs_in(&mut self.tabs, &mut self.active_tab_index, keep_tab_id);
    }

    /// Close all unpinned tabs.
    pub fn close_all_tabs(&mut self) {
        close_all_tabs_in(&mut self.tabs, &mut self.active_tab_index);
    }

    /// Toggle pin state of `tab_id`, moving pinned tabs to the left of unpinned tabs.
    pub fn toggle_pin_tab(&mut self, tab_id: &str) -> Option<bool> {
        toggle_pin_tab_in(&mut self.tabs, &mut self.active_tab_index, tab_id)
    }

    /// Mark a specific tab dirty
    pub fn mark_tab_dirty(&mut self, tab_id: &str, is_dirty: bool) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.mark_dirty(is_dirty);
        }
    }

    /// Mark active tab dirty
    pub fn mark_active_tab_dirty(&mut self, is_dirty: bool) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.mark_dirty(is_dirty);
        }
    }

    /// Checks if the active tab is currently dirty
    pub fn is_active_tab_dirty(&self) -> bool {
        self.tabs
            .get(self.active_tab_index)
            .map(|t| t.is_dirty)
            .unwrap_or(false)
    }

    /// Checks if a specific tab by ID is currently dirty
    pub fn is_tab_dirty(&self, tab_id: &str) -> bool {
        self.tabs
            .iter()
            .find(|t| t.id == tab_id)
            .map(|t| t.is_dirty)
            .unwrap_or(false)
    }

    /// Save active tab and clear dirty state
    pub fn save_active_tab(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            tab.mark_dirty(false);
        }
    }

    /// Automatically save active tab if dirty, returning whether it was saved
    pub fn auto_save_active_tab(&mut self) -> bool {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            if tab.is_dirty {
                tab.mark_dirty(false);
                return true;
            }
        }
        false
    }

    /// Navigate to next tab
    pub fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            let next = (self.active_tab_index + 1) % self.tabs.len();
            self.select_tab(next);
        }
    }

    /// Navigate to previous tab
    pub fn prev_tab(&mut self) {
        if !self.tabs.is_empty() {
            let prev = if self.active_tab_index == 0 {
                self.tabs.len() - 1
            } else {
                self.active_tab_index - 1
            };
            self.select_tab(prev);
        }
    }

    pub fn active_tab(&self) -> Option<&WorkspaceTab> {
        self.tabs.get(self.active_tab_index)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut WorkspaceTab> {
        self.tabs.get_mut(self.active_tab_index)
    }
}

fn sync_active_tab_flags(
    tabs: &mut [WorkspaceTab],
    active_tab_index: &mut usize,
    preferred_active_id: Option<&str>,
) {
    if tabs.is_empty() {
        *active_tab_index = 0;
        return;
    }
    let next_idx = preferred_active_id
        .and_then(|id| tabs.iter().position(|t| t.id == id))
        .unwrap_or_else(|| (*active_tab_index).min(tabs.len() - 1));
    *active_tab_index = next_idx;
    for (idx, tab) in tabs.iter_mut().enumerate() {
        tab.is_active = idx == next_idx;
    }
}

pub(crate) fn close_other_tabs_in(
    tabs: &mut Vec<WorkspaceTab>,
    active_tab_index: &mut usize,
    keep_tab_id: &str,
) {
    if !tabs.iter().any(|t| t.id == keep_tab_id) {
        return;
    }
    tabs.retain(|t| t.id == keep_tab_id || t.is_pinned);
    sync_active_tab_flags(tabs, active_tab_index, Some(keep_tab_id));
}

pub(crate) fn close_all_tabs_in(tabs: &mut Vec<WorkspaceTab>, active_tab_index: &mut usize) {
    let active_id = tabs.get(*active_tab_index).map(|t| t.id.clone());
    tabs.retain(|t| t.is_pinned);
    sync_active_tab_flags(tabs, active_tab_index, active_id.as_deref());
}

pub(crate) fn toggle_pin_tab_in(
    tabs: &mut Vec<WorkspaceTab>,
    active_tab_index: &mut usize,
    tab_id: &str,
) -> Option<bool> {
    let pos = tabs.iter().position(|t| t.id == tab_id)?;
    let active_id = tabs.get(*active_tab_index).map(|t| t.id.clone());
    let mut tab = tabs.remove(pos);
    tab.is_pinned = !tab.is_pinned;
    let new_pinned = tab.is_pinned;

    let insert_idx = tabs.iter().take_while(|t| t.is_pinned).count();
    tabs.insert(insert_idx, tab);
    sync_active_tab_flags(tabs, active_tab_index, active_id.as_deref());
    Some(new_pinned)
}
