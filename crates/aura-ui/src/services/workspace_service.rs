//! Workspace Service: Handles background directory traversal, file watching, and autosave.

use anyhow::{anyhow, Result};
use aura_core::model::{AuraRequest, HttpMethod};
use aura_parser::request_to_spec;
use aura_sync::workspace_meta::WorkspaceMetadata;
use notify::{Event, EventKind, RecursiveMode, Watcher};
use parking_lot::Mutex;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

/// Disk event emitted by the background watcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceDiskEvent {
    Created(PathBuf),
    Modified(PathBuf),
    Deleted(PathBuf),
    Renamed { from: PathBuf, to: PathBuf },
}

#[derive(Debug, Clone, Default)]
pub struct WorkspaceService {
    suppression_tokens: Arc<Mutex<HashSet<PathBuf>>>,
}

impl WorkspaceService {
    pub fn new() -> Self {
        Self {
            suppression_tokens: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    /// Registers a path to be ignored by the file watcher for its next echo.
    pub fn suppress_path(&self, path: &Path) {
        self.suppression_tokens.lock().insert(path.to_path_buf());
    }

    /// Checks and consumes a suppression token for the given path.
    pub fn is_suppressed(&self, path: &Path) -> bool {
        self.suppression_tokens.lock().remove(path)
    }

    /// Builder for a native folder picker dialog.
    pub fn folder_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
    }

    /// Builder for a native workspace manifest file picker dialog.
    pub fn workspace_file_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new().add_filter("Aura Workspace", &["json"])
    }

    /// Builder for a native save-file picker dialog for saving a workspace manifest.
    pub fn save_workspace_file_dialog(default_name: &str) -> rfd::AsyncFileDialog {
        let filename = aura_sync::workspace_manifest_filename(default_name);
        rfd::AsyncFileDialog::new()
            .set_file_name(&filename)
            .add_filter("Aura Workspace", &["json"])
    }

    /// Builder for a native CSV / JSON data feeder file picker dialog.
    pub fn data_file_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .add_filter("Data Files (CSV, JSON)", &["csv", "tsv", "json", "ndjson"])
    }

    /// Builder for a native file picker dialog for any file.
    pub fn any_file_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
    }

    /// Builder for a native save-file picker dialog for exporting load test reports.
    pub fn save_report_file_dialog(default_name: &str, ext: &str) -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_file_name(default_name)
            .add_filter("Report", &[ext])
    }

    /// Builder for a native WSDL specification file picker dialog.
    pub fn wsdl_file_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title("Open WSDL Specification")
            .add_filter("WSDL / XML", &["wsdl", "xml"])
    }

    /// Builder for a native Bruno collection folder picker dialog.
    pub fn bruno_folder_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new().set_title("Open Bruno Collection Folder")
    }

    /// Builder for a native API collection/request import file picker dialog.
    pub fn import_file_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title("Open Postman, Insomnia, Bruno, or cURL File")
            .add_filter(
                "API Collections & Requests",
                &["json", "bru", "yml", "yaml", "txt", "sh"],
            )
    }

    /// Builder for a native `.proto` schema file picker dialog.
    pub fn proto_file_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title("Load .proto Schema")
            .add_filter("Protocol Buffers", &["proto"])
    }

    /// Builder for a native KeePass `.kdbx` database file picker dialog.
    pub fn keepass_db_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title("Select KeePass Database")
            .add_filter("KeePass Database", &["kdbx"])
    }

    /// Builder for a native KeePass keyfile picker dialog.
    pub fn keepass_keyfile_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title("Select KeePass Keyfile")
            .add_filter("Keyfiles", &["key", "keyx", "xml", "bin"])
    }

    /// Builder for a native mTLS client certificate or private key file picker dialog.
    pub fn client_cert_dialog() -> rfd::AsyncFileDialog {
        rfd::AsyncFileDialog::new()
            .set_title("Select Certificate or Private Key")
            .add_filter("Certificates & Keys", &["pem", "crt", "cer", "pfx", "p12", "key"])
    }

    /// Native folder picker dialog.
    pub async fn pick_folder() -> Option<PathBuf> {
        let handle = Self::folder_dialog().pick_folder().await;
        handle.map(|h| h.path().to_path_buf())
    }

    /// Native workspace manifest file picker dialog.
    pub async fn pick_workspace_file() -> Option<PathBuf> {
        let handle = Self::workspace_file_dialog().pick_file().await;
        handle.map(|h| h.path().to_path_buf())
    }

    /// Native save-file picker dialog for saving a workspace manifest anywhere on disk.
    pub async fn pick_save_workspace_file(default_name: &str) -> Option<PathBuf> {
        let handle = Self::save_workspace_file_dialog(default_name)
            .save_file()
            .await;
        handle.map(|h| h.path().to_path_buf())
    }

    /// Native CSV / JSON data feeder file picker dialog.
    pub async fn pick_data_file() -> Option<PathBuf> {
        let handle = Self::data_file_dialog().pick_file().await;
        handle.map(|h| h.path().to_path_buf())
    }

    /// Native file picker dialog for any file (e.g. mock binary/file responses).
    pub async fn pick_any_file() -> Option<PathBuf> {
        let handle = Self::any_file_dialog().pick_file().await;
        handle.map(|h| h.path().to_path_buf())
    }

    /// Native save-file picker dialog for exporting load test telemetry / HTML reports.
    pub async fn pick_save_report_file(default_name: &str, ext: &str) -> Option<PathBuf> {
        let handle = Self::save_report_file_dialog(default_name, ext)
            .save_file()
            .await;
        handle.map(|h| h.path().to_path_buf())
    }

    /// Asynchronously creates a new request `.aura` file and updates `workspace.json`.
    pub async fn create_request(
        &self,
        root: &Path,
        parent_dir: &Path,
        name: &str,
        method: HttpMethod,
    ) -> Result<PathBuf> {
        tokio::fs::create_dir_all(parent_dir).await?;

        let base_stem = name.trim_end_matches(".aura");
        let file_name = Self::resolve_unique_request_name(parent_dir, base_stem);
        let file_path = parent_dir.join(&file_name);
        let req_name = file_name.trim_end_matches(".aura");
        let req = AuraRequest::new(req_name, method, "https://postman-echo.com/get");
        let spec_str = request_to_spec(&req);

        self.suppress_path(&file_path);
        tokio::fs::write(&file_path, spec_str).await?;

        self.sync_meta_file(root).await?;

        tracing::info!(target: "aura_ui::workspace", path = %file_path.display(), "Created new request file");
        Ok(file_path)
    }

    fn resolve_unique_request_name(parent_dir: &Path, base_stem: &str) -> String {
        let initial = format!("{}.aura", base_stem);
        if !parent_dir.join(&initial).exists() {
            return initial;
        }
        let mut n = 2usize;
        loop {
            let candidate = format!("{} {}.aura", base_stem, n);
            if !parent_dir.join(&candidate).exists() {
                return candidate;
            }
            n += 1;
        }
    }

    /// Asynchronously creates a folder and updates `workspace.json`.
    pub async fn create_folder(
        &self,
        root: &Path,
        parent_dir: &Path,
        name: &str,
    ) -> Result<PathBuf> {
        let folder_path = parent_dir.join(name);
        self.suppress_path(&folder_path);
        tokio::fs::create_dir_all(&folder_path).await?;

        self.sync_meta_file(root).await?;

        tracing::info!(target: "aura_ui::workspace", path = %folder_path.display(), "Created workspace folder");
        Ok(folder_path)
    }

    /// Asynchronously renames a request file or folder and updates `workspace.json`.
    pub async fn rename_item(
        &self,
        root: &Path,
        old_path: &Path,
        new_name: &str,
    ) -> Result<PathBuf> {
        let parent = old_path.parent().unwrap_or(root);
        let final_name = if old_path.is_file() && !new_name.ends_with(".aura") {
            format!("{}.aura", new_name)
        } else {
            new_name.to_string()
        };

        let new_path = parent.join(&final_name);

        self.suppress_path(old_path);
        self.suppress_path(&new_path);
        tokio::fs::rename(old_path, &new_path).await?;

        self.sync_meta_file(root).await?;

        tracing::info!(
            target: "aura_ui::workspace",
            from = %old_path.display(),
            to = %new_path.display(),
            "Renamed workspace item"
        );
        Ok(new_path)
    }

    /// Asynchronously deletes a file or directory and updates `workspace.json`.
    pub async fn delete_item(&self, root: &Path, target_path: &Path) -> Result<()> {
        self.suppress_path(target_path);

        if target_path.is_dir() {
            tokio::fs::remove_dir_all(target_path).await?;
        } else if target_path.exists() {
            tokio::fs::remove_file(target_path).await?;
        }

        self.sync_meta_file(root).await?;

        tracing::info!(target: "aura_ui::workspace", path = %target_path.display(), "Deleted workspace item");
        Ok(())
    }

    /// Computes a non-colliding duplicate name following `<stem> (Copy).ext` and `<stem> (Copy N).ext`.
    pub fn resolve_duplicate_name(parent_dir: &Path, file_name: &str) -> String {
        let (base_stem, ext) = if let Some(stripped) = file_name.strip_suffix(".aura") {
            (stripped, Some(".aura"))
        } else if let Some(idx) = file_name.rfind('.') {
            (&file_name[..idx], Some(&file_name[idx..]))
        } else {
            (file_name, None)
        };

        let clean_stem = if let Some(prefix) = base_stem.strip_suffix(" (Copy)") {
            prefix
        } else if let Some(idx) = base_stem.rfind(" (Copy ") {
            if base_stem.ends_with(')')
                && base_stem[idx + 7..base_stem.len() - 1]
                    .chars()
                    .all(|c| c.is_ascii_digit())
            {
                &base_stem[..idx]
            } else {
                base_stem
            }
        } else {
            base_stem
        };

        let make_candidate = |n: usize| -> String {
            let copy_suffix = if n == 1 {
                " (Copy)".to_string()
            } else {
                format!(" (Copy {})", n)
            };
            match ext {
                Some(e) => format!("{}{}{}", clean_stem, copy_suffix, e),
                None => format!("{}{}", clean_stem, copy_suffix),
            }
        };

        let mut n = 1;
        loop {
            let candidate = make_candidate(n);
            if !parent_dir.join(&candidate).exists() {
                return candidate;
            }
            n += 1;
        }
    }

    /// Asynchronously duplicates a file or folder with auto-incrementing naming and updates `workspace.json`.
    pub async fn duplicate_item(&self, root: &Path, source_path: &Path) -> Result<PathBuf> {
        if !source_path.exists() {
            return Err(anyhow!(
                "Source path does not exist: {}",
                source_path.display()
            ));
        }

        let parent = source_path.parent().unwrap_or(root);
        let file_name = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow!("Invalid source filename"))?;

        let new_name = Self::resolve_duplicate_name(parent, file_name);
        let new_path = parent.join(&new_name);

        if source_path.is_dir() {
            copy_dir_all(self, source_path, &new_path).await?;
        } else {
            self.suppress_path(&new_path);
            tokio::fs::copy(source_path, &new_path).await?;
        }

        self.sync_meta_file(root).await?;

        tracing::info!(
            target: "aura_ui::workspace",
            source = %source_path.display(),
            destination = %new_path.display(),
            "Duplicated workspace item"
        );
        Ok(new_path)
    }

    /// Asynchronously pastes a clipboard item into target_parent with collision resolution.
    pub async fn paste_item(
        &self,
        root: &Path,
        payload: &crate::stores::workspace_store::ClipboardPayload,
        target_parent: &Path,
    ) -> Result<PathBuf> {
        let source_path = payload.path();
        if !source_path.exists() {
            return Err(anyhow!(
                "Clipboard source path does not exist: {}",
                source_path.display()
            ));
        }

        let dest_dir = if target_parent.is_dir() {
            target_parent.to_path_buf()
        } else if target_parent.is_file() {
            target_parent.parent().unwrap_or(root).to_path_buf()
        } else {
            tokio::fs::create_dir_all(target_parent).await?;
            target_parent.to_path_buf()
        };

        let file_name = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow!("Invalid source filename"))?;

        let dest_name = if dest_dir.join(file_name).exists() {
            Self::resolve_duplicate_name(&dest_dir, file_name)
        } else {
            file_name.to_string()
        };

        let dest_path = dest_dir.join(&dest_name);

        if source_path.is_dir() {
            copy_dir_all(self, source_path, &dest_path).await?;
        } else {
            self.suppress_path(&dest_path);
            tokio::fs::copy(source_path, &dest_path).await?;
        }

        self.sync_meta_file(root).await?;

        tracing::info!(
            target: "aura_ui::workspace",
            source = %source_path.display(),
            destination = %dest_path.display(),
            "Pasted workspace item"
        );
        Ok(dest_path)
    }

    /// Asynchronously moves/reorders an item within a collection or across collections.
    pub async fn move_item_across_collections(
        &self,
        source_root: &Path,
        target_root: &Path,
        source_path: &Path,
        target_parent: &Path,
        insert_index: usize,
    ) -> Result<PathBuf> {
        let file_name = source_path
            .file_name()
            .ok_or_else(|| anyhow!("Invalid source path"))?;
        let target_path = target_parent.join(file_name);

        if source_path != target_path {
            self.suppress_path(source_path);
            self.suppress_path(&target_path);
            if tokio::fs::rename(source_path, &target_path).await.is_err() {
                if source_path.is_dir() {
                    copy_dir_all(self, source_path, &target_path).await?;
                    tokio::fs::remove_dir_all(source_path).await?;
                } else {
                    tokio::fs::copy(source_path, &target_path).await?;
                    tokio::fs::remove_file(source_path).await?;
                }
            }
        }

        if source_root == target_root {
            let existing_meta = WorkspaceMetadata::load_collection_from_disk(source_root).ok();
            let mut meta = WorkspaceMetadata::reconcile_with_disk(source_root, existing_meta)?;
            if let (Ok(source_rel), Ok(target_rel)) = (
                source_path.strip_prefix(source_root),
                target_parent.strip_prefix(source_root),
            ) {
                let _ = meta.move_item(source_rel, target_rel, insert_index);
            }
            meta.save_collection_to_disk(source_root)?;
        } else {
            self.sync_meta_file(source_root).await?;
            let existing_target = WorkspaceMetadata::load_collection_from_disk(target_root).ok();
            let mut target_meta =
                WorkspaceMetadata::reconcile_with_disk(target_root, existing_target)?;
            if let (Ok(new_rel), Ok(target_rel)) = (
                target_path.strip_prefix(target_root),
                target_parent.strip_prefix(target_root),
            ) {
                let _ = target_meta.move_item(new_rel, target_rel, insert_index);
            }
            target_meta.save_collection_to_disk(target_root)?;
        }

        Ok(target_path)
    }

    /// Asynchronously moves/reorders an item.
    pub async fn reorder_item(
        &self,
        root: &Path,
        source_path: &Path,
        target_parent: &Path,
        insert_index: usize,
    ) -> Result<()> {
        let _ = self
            .move_item_across_collections(root, root, source_path, target_parent, insert_index)
            .await?;
        Ok(())
    }

    /// Spawns a filesystem watcher for a single root directory.
    pub fn start_watcher(
        &self,
        root: &Path,
    ) -> Result<(
        tokio_util::sync::CancellationToken,
        UnboundedReceiver<WorkspaceDiskEvent>,
    )> {
        self.start_multi_watcher(&[root.to_path_buf()])
    }

    /// Spawns a filesystem watcher for multiple collection root directories.
    pub fn start_multi_watcher(
        &self,
        roots: &[PathBuf],
    ) -> Result<(
        tokio_util::sync::CancellationToken,
        UnboundedReceiver<WorkspaceDiskEvent>,
    )> {
        let (debounced_tx, debounced_rx) = unbounded_channel();
        let (raw_tx, raw_rx) = std::sync::mpsc::channel::<WorkspaceDiskEvent>();
        let suppression_tokens = Arc::clone(&self.suppression_tokens);
        let cancel_token = tokio_util::sync::CancellationToken::new();
        let cancel_for_thread = cancel_token.clone();

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                for path in event.paths {
                    // Ignore manifest/metadata writes, hidden files, and build directories
                    let fname = path.file_name().and_then(|s| s.to_str());
                    if fname == Some("workspace.json")
                        || fname == Some("collection.json")
                        || path.components().any(|c| {
                            let s = c.as_os_str().to_string_lossy();
                            s == "node_modules"
                                || s == "target"
                                || (s.starts_with('.') && s != "." && s != "..")
                        })
                    {
                        continue;
                    }

                    if suppression_tokens.lock().remove(&path) {
                        continue;
                    }

                    let disk_event = match event.kind {
                        EventKind::Create(_) => Some(WorkspaceDiskEvent::Created(path)),
                        EventKind::Modify(_) => Some(WorkspaceDiskEvent::Modified(path)),
                        EventKind::Remove(_) => Some(WorkspaceDiskEvent::Deleted(path)),
                        EventKind::Any => Some(WorkspaceDiskEvent::Modified(path)),
                        _ => Some(WorkspaceDiskEvent::Modified(path)),
                    };

                    if let Some(e) = disk_event {
                        let _ = raw_tx.send(e);
                    }
                }
            }
        })?;

        for root in roots {
            if root.exists() {
                watcher.watch(root, RecursiveMode::Recursive)?;
            }
        }

        // Dedicated background worker: debounces filesystem bursts off the UI thread
        std::thread::spawn(move || {
            let _keep_alive = watcher;
            while !cancel_for_thread.is_cancelled() {
                match raw_rx.recv_timeout(std::time::Duration::from_millis(100)) {
                    Ok(first_event) => {
                        // Debounce: allow Windows Explorer burst writes / copies to finish
                        std::thread::sleep(std::time::Duration::from_millis(150));
                        let mut last_event = first_event;
                        while let Ok(extra) = raw_rx.try_recv() {
                            last_event = extra;
                        }

                        if cancel_for_thread.is_cancelled() {
                            break;
                        }

                        let _ = debounced_tx.send(last_event);
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        Ok((cancel_token, debounced_rx))
    }

    /// Reconciles disk state and updates `collection.json` (or legacy `workspace.json` if present).
    async fn sync_meta_file(&self, root: &Path) -> Result<()> {
        let existing = WorkspaceMetadata::load_collection_from_disk(root).ok();
        let meta = WorkspaceMetadata::reconcile_with_disk(root, existing)?;
        if !root.join("collection.json").exists() && root.join("workspace.json").exists() {
            meta.save_to_disk(root)?;
        } else {
            meta.save_collection_to_disk(root)?;
        }
        Ok(())
    }

    /// Save a request asynchronously to disk (legacy support)
    pub async fn persist_request(
        &self,
        request: &AuraRequest,
        target_dir: &Path,
    ) -> Result<PathBuf> {
        let spec_str = request_to_spec(request);
        let sanitized_name = request
            .name
            .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
        let file_path = target_dir.join(format!("{}.aura", sanitized_name));
        self.suppress_path(&file_path);
        tokio::fs::write(&file_path, spec_str).await?;
        Ok(file_path)
    }

    /// Asynchronously saves a request `.aura` file to disk and suppresses watcher notification.
    pub async fn save_request_file(&self, file_path: &Path, request: &AuraRequest) -> Result<()> {
        let spec_str = request_to_spec(request);
        self.suppress_path(file_path);
        tokio::fs::write(file_path, spec_str).await?;
        tracing::info!(target: "aura_ui::workspace", path = %file_path.display(), "Saved request file to disk");
        Ok(())
    }

    /// Asynchronously saves (or removes if empty) `<dir>/settings.toml` and suppresses watcher notification.
    pub async fn save_scope_config(
        &self,
        dir: &Path,
        config: Option<&aura_core::model::ParentScopeConfig>,
    ) -> Result<()> {
        let settings_path = dir.join("settings.toml");
        self.suppress_path(&settings_path);
        let dir_owned = dir.to_path_buf();
        let cfg_owned = config.cloned();
        tokio::task::spawn_blocking(move || {
            aura_sync::workspace_meta::save_scope_config(&dir_owned, cfg_owned.as_ref())
        })
        .await??;
        tracing::info!(target: "aura_ui::workspace", path = %settings_path.display(), "Saved scope settings.toml");
        Ok(())
    }

    /// Asynchronously reads and parses a `.aura` request file off the UI thread.
    pub async fn read_request_file(path: &Path) -> Result<AuraRequest> {
        let content = tokio::fs::read_to_string(path).await.unwrap_or_default();
        let file_stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");
        let req = if content.trim().is_empty() {
            AuraRequest::new(file_stem, HttpMethod::GET, "https://postman-echo.com/get")
        } else if let Ok(r) = aura_parser::parse_request(&content) {
            r
        } else {
            aura_sync::toml_to_request(&content, None).unwrap_or_else(|_| {
                AuraRequest::new(file_stem, HttpMethod::GET, "https://postman-echo.com/get")
            })
        };
        Ok(req)
    }

    /// Asynchronously discovers and parses collection files in `dir` off the UI thread.
    pub async fn load_workspace_collections(
        dir: &Path,
    ) -> Result<Vec<aura_core::model::Collection>> {
        if !tokio::fs::try_exists(dir).await.unwrap_or(false) {
            return Ok(Vec::new());
        }
        let mut paths_to_check = Vec::new();
        if let Ok(mut entries) = tokio::fs::read_dir(dir).await {
            while let Ok(Some(entry)) = entries.next_entry().await {
                let p = entry.path();
                if let Ok(ft) = entry.file_type().await {
                    if ft.is_file() {
                        paths_to_check.push(p);
                    } else if ft.is_dir() {
                        let dir_name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                        if aura_sync::workspace_meta::is_ignored_workspace_dir(dir_name) {
                            continue;
                        }
                        if let Ok(mut sub_entries) = tokio::fs::read_dir(&p).await {
                            while let Ok(Some(sub)) = sub_entries.next_entry().await {
                                if let Ok(sub_ft) = sub.file_type().await {
                                    if sub_ft.is_file() {
                                        paths_to_check.push(sub.path());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut collections = Vec::new();
        let mut seen_ids = HashSet::new();
        for p in paths_to_check {
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !(fname.ends_with(".collection.json")
                || fname.ends_with(".collection.toml")
                || fname.ends_with(".aura.json")
                || fname.ends_with(".aura.toml"))
            {
                continue;
            }
            if let Ok(content) = tokio::fs::read_to_string(&p).await {
                let parsed = if fname.ends_with(".json") {
                    serde_json::from_str::<aura_core::model::Collection>(&content).ok()
                } else {
                    toml::from_str::<aura_core::model::Collection>(&content).ok()
                };
                if let Some(col) = parsed {
                    if seen_ids.insert(col.id.clone()) {
                        collections.push(col);
                    }
                }
            }
        }
        Ok(collections)
    }

    /// Asynchronously deletes a file if it exists.
    pub async fn delete_file(path: &Path) -> Result<()> {
        if tokio::fs::try_exists(path).await.unwrap_or(false) {
            tokio::fs::remove_file(path).await?;
        }
        Ok(())
    }

    /// Asynchronously reads a UTF-8 text file off the UI thread.
    pub async fn read_text_file(path: &Path) -> Result<String> {
        Ok(tokio::fs::read_to_string(path).await?)
    }

    /// Asynchronously writes all requests in an imported WSDL collection to `target_dir`.
    pub async fn write_wsdl_collection(
        target_dir: &Path,
        collection: &aura_core::model::Collection,
    ) -> Result<()> {
        tokio::fs::create_dir_all(target_dir).await?;
        for req in &collection.requests {
            let sanitized = req
                .name
                .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
            let file_path = target_dir.join(format!("{sanitized}.aura"));
            let content = request_to_spec(req);
            tokio::fs::write(&file_path, content).await?;
        }
        Ok(())
    }
}

async fn copy_dir_all(service: &WorkspaceService, src: &Path, dst: &Path) -> Result<()> {
    tokio::fs::create_dir_all(dst).await?;
    service.suppress_path(dst);

    let mut stack = vec![(src.to_path_buf(), dst.to_path_buf())];
    while let Some((curr_src, curr_dst)) = stack.pop() {
        let mut entries = tokio::fs::read_dir(&curr_src).await?;
        while let Some(entry) = entries.next_entry().await? {
            let entry_path = entry.path();
            let file_name = entry.file_name();
            let dest_child = curr_dst.join(&file_name);
            let file_type = entry.file_type().await?;

            if file_type.is_dir() {
                tokio::fs::create_dir_all(&dest_child).await?;
                service.suppress_path(&dest_child);
                stack.push((entry_path, dest_child));
            } else if file_type.is_file() {
                service.suppress_path(&dest_child);
                tokio::fs::copy(&entry_path, &dest_child).await?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn read_request_file_parses_aura_spec_async() {
        let dir = std::env::temp_dir().join(format!("aura_ws_req_{}", uuid::Uuid::new_v4()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let file = dir.join("users.aura");
        let req = AuraRequest::new("Get Users", HttpMethod::POST, "https://example.com/users");
        let spec = request_to_spec(&req);
        tokio::fs::write(&file, spec).await.unwrap();

        let parsed = WorkspaceService::read_request_file(&file).await.unwrap();
        assert_eq!(parsed.name, "Get Users");
        assert_eq!(parsed.method, HttpMethod::POST);
        assert_eq!(parsed.url, "https://example.com/users");

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn load_workspace_collections_scans_dir_async() {
        let dir = std::env::temp_dir().join(format!("aura_ws_cols_{}", uuid::Uuid::new_v4()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let col = aura_core::model::Collection {
            id: uuid::Uuid::new_v4().to_string(),
            name: "Demo API".to_string(),
            auth: aura_core::model::AuthConfig::None,
            variables: std::collections::HashMap::new(),
            requests: Vec::new(),
            folders: Vec::new(),
        };
        let json = serde_json::to_string(&col).unwrap();
        tokio::fs::write(dir.join("demo.collection.json"), json)
            .await
            .unwrap();

        let cols = WorkspaceService::load_workspace_collections(&dir)
            .await
            .unwrap();
        assert_eq!(cols.len(), 1);
        assert_eq!(cols[0].name, "Demo API");

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn delete_file_removes_existing_file_async() {
        let dir = std::env::temp_dir().join(format!("aura_ws_del_{}", uuid::Uuid::new_v4()));
        tokio::fs::create_dir_all(&dir).await.unwrap();
        let file = dir.join("dev.toml");
        tokio::fs::write(&file, "base_url = \"http://localhost\"")
            .await
            .unwrap();

        WorkspaceService::delete_file(&file).await.unwrap();
        assert!(!file.exists());

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }

    #[tokio::test]
    async fn write_wsdl_collection_persists_requests_async() {
        let dir = std::env::temp_dir().join(format!("aura_ws_wsdl_{}", uuid::Uuid::new_v4()));
        let mut col = aura_core::model::Collection {
            id: uuid::Uuid::new_v4().to_string(),
            name: "WeatherSoap".to_string(),
            auth: aura_core::model::AuthConfig::None,
            variables: std::collections::HashMap::new(),
            requests: Vec::new(),
            folders: Vec::new(),
        };
        col.requests.push(AuraRequest::new(
            "GetWeather",
            HttpMethod::POST,
            "https://example.com/soap",
        ));

        WorkspaceService::write_wsdl_collection(&dir, &col)
            .await
            .unwrap();
        assert!(dir.join("GetWeather.aura").exists());

        let _ = tokio::fs::remove_dir_all(&dir).await;
    }
}
