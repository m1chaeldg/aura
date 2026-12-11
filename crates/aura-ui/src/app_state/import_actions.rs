//! Unified Bruno, Postman, Insomnia, and cURL import state and workspace persistence helpers.

use super::AuraAppState;
use aura_core::model::{AuraRequest, Collection, EnvironmentProfile, Folder};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImportFormatTab {
    #[default]
    Auto,
    Bruno,
    Postman,
    Insomnia,
    Curl,
}

impl ImportFormatTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto-Detect",
            Self::Bruno => "Bruno",
            Self::Postman => "Postman",
            Self::Insomnia => "Insomnia",
            Self::Curl => "cURL",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ImportDialogState {
    pub active_tab: ImportFormatTab,
    pub text_input: String,
    pub error: Option<String>,
    pub is_importing: bool,
}

#[derive(Debug, Clone)]
pub struct ImportPreparedBundle {
    pub source_label: String,
    pub collection: Option<Collection>,
    pub environments: Vec<EnvironmentProfile>,
    pub single_request: Option<AuraRequest>,
}

#[derive(Debug, Clone)]
pub struct ImportDiskSummary {
    pub collection_dir: Option<PathBuf>,
    pub collection_name: Option<String>,
    pub request_count: usize,
    pub env_count: usize,
    pub first_request_path: Option<PathBuf>,
}

impl AuraAppState {
    pub fn open_import_dialog(&mut self, tab: ImportFormatTab) {
        self.import_dialog = Some(ImportDialogState {
            active_tab: tab,
            text_input: String::new(),
            error: None,
            is_importing: false,
        });
    }

    pub fn close_import_dialog(&mut self) {
        self.import_dialog = None;
    }

    /// Parses a cURL command and applies it to the currently active request tab.
    pub fn import_curl_into_active_tab(&mut self, curl_str: &str) -> anyhow::Result<()> {
        let parsed = aura_sync::importers::parse_curl_command(curl_str)?;
        let Some(tab) = self.tabs.get_mut(self.active_tab_index) else {
            self.open_request(parsed);
            self.status_message = Some("Imported cURL command into new tab".to_string());
            return Ok(());
        };

        let existing_id = tab.request.id.clone();
        let existing_name = tab.request.name.clone();
        tab.request = parsed;
        tab.request.id = existing_id;
        if existing_name != "New Request" && !existing_name.is_empty() {
            tab.request.name = existing_name;
        }
        tab.mark_dirty(true);
        tab.sync_spec_from_request();
        self.status_message = Some("Imported cURL command into current request".to_string());
        Ok(())
    }

    /// Parses raw text (cURL, Postman JSON, Bruno JSON, or single `.bru`) into an `ImportPreparedBundle`.
    pub fn parse_import_text(
        raw: &str,
        format: ImportFormatTab,
    ) -> anyhow::Result<ImportPreparedBundle> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            anyhow::bail!(
                "Paste a cURL command, Postman JSON, Insomnia JSON/YAML, or Bruno JSON/file first"
            );
        }

        match format {
            ImportFormatTab::Curl => {
                let req = aura_sync::importers::parse_curl_command(trimmed)?;
                Ok(ImportPreparedBundle {
                    source_label: "cURL".to_string(),
                    collection: None,
                    environments: Vec::new(),
                    single_request: Some(req),
                })
            }
            ImportFormatTab::Postman => {
                let res = aura_sync::importers::import_postman_collection_with_envs(trimmed)?;
                Ok(ImportPreparedBundle {
                    source_label: "Postman".to_string(),
                    collection: res.collection,
                    environments: res.environments,
                    single_request: None,
                })
            }
            ImportFormatTab::Insomnia => {
                let res = aura_sync::importers::import_insomnia_with_envs(trimmed)?;
                Ok(ImportPreparedBundle {
                    source_label: "Insomnia".to_string(),
                    collection: Some(res.collection),
                    environments: res.environments,
                    single_request: None,
                })
            }
            ImportFormatTab::Bruno => {
                if trimmed.starts_with('{') {
                    let res = aura_sync::importers::import_bruno_json(trimmed)?;
                    Ok(ImportPreparedBundle {
                        source_label: "Bruno".to_string(),
                        collection: Some(res.collection),
                        environments: res.environments,
                        single_request: None,
                    })
                } else if aura_sync::importers::is_bruno_yaml(trimmed) {
                    Self::bruno_yaml_to_bundle(trimmed)
                } else {
                    let req = aura_sync::importers::parse_bru_request(trimmed, "Bruno Request")?;
                    Ok(ImportPreparedBundle {
                        source_label: "Bruno".to_string(),
                        collection: None,
                        environments: Vec::new(),
                        single_request: Some(req),
                    })
                }
            }
            ImportFormatTab::Auto => {
                if trimmed.to_ascii_lowercase().starts_with("curl") {
                    let req = aura_sync::importers::parse_curl_command(trimmed)?;
                    return Ok(ImportPreparedBundle {
                        source_label: "cURL".to_string(),
                        collection: None,
                        environments: Vec::new(),
                        single_request: Some(req),
                    });
                }
                if trimmed.starts_with('{') {
                    let val: serde_json::Value = serde_json::from_str(trimmed)
                        .map_err(|e| anyhow::anyhow!("Invalid JSON: {e}"))?;
                    // Insomnia JSON has `resources` array or `__export_format`
                    if aura_sync::importers::is_insomnia_document(trimmed) {
                        let res = aura_sync::importers::import_insomnia_with_envs(trimmed)?;
                        return Ok(ImportPreparedBundle {
                            source_label: "Insomnia".to_string(),
                            collection: Some(res.collection),
                            environments: res.environments,
                            single_request: None,
                        });
                    }
                    // Bruno JSON has `items` array (Postman uses `item`)
                    if val.get("items").and_then(|v| v.as_array()).is_some() {
                        let res = aura_sync::importers::import_bruno_json(trimmed)?;
                        return Ok(ImportPreparedBundle {
                            source_label: "Bruno".to_string(),
                            collection: Some(res.collection),
                            environments: res.environments,
                            single_request: None,
                        });
                    }
                    let res = aura_sync::importers::import_postman_collection_with_envs(trimmed)?;
                    return Ok(ImportPreparedBundle {
                        source_label: "Postman".to_string(),
                        collection: res.collection,
                        environments: res.environments,
                        single_request: None,
                    });
                }
                if aura_sync::importers::is_insomnia_document(trimmed) {
                    let res = aura_sync::importers::import_insomnia_with_envs(trimmed)?;
                    return Ok(ImportPreparedBundle {
                        source_label: "Insomnia".to_string(),
                        collection: Some(res.collection),
                        environments: res.environments,
                        single_request: None,
                    });
                }
                if aura_sync::importers::is_bruno_yaml(trimmed) {
                    return Self::bruno_yaml_to_bundle(trimmed);
                }
                // Fallback: try `.bru` request syntax
                let req = aura_sync::importers::parse_bru_request(trimmed, "Bruno Request")?;
                Ok(ImportPreparedBundle {
                    source_label: "Bruno".to_string(),
                    collection: None,
                    environments: Vec::new(),
                    single_request: Some(req),
                })
            }
        }
    }

    fn bruno_yaml_to_bundle(raw: &str) -> anyhow::Result<ImportPreparedBundle> {
        match aura_sync::importers::parse_bruno_yaml_document(raw, "Bruno Request")? {
            aura_sync::importers::BrunoYamlDocument::Request(req) => Ok(ImportPreparedBundle {
                source_label: "Bruno".to_string(),
                collection: None,
                environments: Vec::new(),
                single_request: Some(req),
            }),
            aura_sync::importers::BrunoYamlDocument::Environment(env) => Ok(ImportPreparedBundle {
                source_label: "Bruno".to_string(),
                collection: None,
                environments: vec![env],
                single_request: None,
            }),
            aura_sync::importers::BrunoYamlDocument::Collection(res) => Ok(ImportPreparedBundle {
                source_label: "Bruno".to_string(),
                collection: Some(res.collection),
                environments: res.environments,
                single_request: None,
            }),
        }
    }

    /// Applies an imported bundle in memory (when no workspace directory is open) or opens the
    /// first imported request after disk persistence.
    pub fn apply_imported_bundle_ui(
        &mut self,
        bundle: ImportPreparedBundle,
        disk_summary: Option<ImportDiskSummary>,
    ) {
        if let Some(req) = bundle.single_request {
            self.open_request(req);
            self.import_dialog = None;
            self.status_message = Some(format!("Imported {} request", bundle.source_label));
            return;
        }

        if let Some(summary) = disk_summary {
            let _ = self.reconcile_workspace_sync();
            if let Some(col) = &bundle.collection {
                if let Some(first_req) = first_collection_request(col).cloned() {
                    self.open_request(first_req);
                    if let Some(first_path) = summary.first_request_path {
                        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
                            tab.file_path = Some(first_path);
                            tab.mark_dirty(false);
                        }
                    }
                }
            }
            self.import_dialog = None;
            let col_part = summary
                .collection_name
                .map(|n| format!("collection '{n}' ({} requests)", summary.request_count))
                .unwrap_or_default();
            let env_part = if summary.env_count > 0 {
                format!("{} environment(s)", summary.env_count)
            } else {
                String::new()
            };
            let msg = match (col_part.is_empty(), env_part.is_empty()) {
                (false, false) => {
                    format!("Imported {} {col_part} and {env_part}", bundle.source_label)
                }
                (false, true) => format!("Imported {} {col_part}", bundle.source_label),
                (true, false) => format!("Imported {} {env_part}", bundle.source_label),
                (true, true) => format!("Imported {}", bundle.source_label),
            };
            self.status_message = Some(msg);
            return;
        }

        // In-memory fallback when no workspace folder is open
        let mut status_parts = Vec::new();
        if let Some(mut col) = bundle.collection {
            let existing: HashSet<String> =
                self.collections.iter().map(|c| c.name.clone()).collect();
            col.name = deduplicate_name(&col.name, &existing);
            let req_count = count_collection_requests(&col);
            let first_req = first_collection_request(&col).cloned();
            status_parts.push(format!("collection '{}' ({req_count} requests)", col.name));
            self.collections.push(col);
            if let Some(r) = first_req {
                self.open_request(r);
            }
        }
        if !bundle.environments.is_empty() {
            let mut existing_envs: HashSet<String> = self
                .environments
                .iter()
                .map(|(_, e)| e.name.clone())
                .collect();
            for mut env in bundle.environments {
                env.name = deduplicate_name(&env.name, &existing_envs);
                existing_envs.insert(env.name.clone());
                self.environments.push((PathBuf::new(), env));
            }
            status_parts.push("environment(s)".to_string());
        }
        self.import_dialog = None;
        self.status_message = Some(format!(
            "Imported {} {}",
            bundle.source_label,
            status_parts.join(" & ")
        ));
    }
}

/// Persists an imported `ImportPreparedBundle` to disk under `workspace_root` (runs on background thread).
pub fn persist_imported_bundle_to_disk(
    workspace_root: &Path,
    existing_env_names: &[String],
    bundle: &ImportPreparedBundle,
) -> anyhow::Result<ImportDiskSummary> {
    let mut collection_dir = None;
    let mut collection_name = None;
    let mut request_count = 0usize;
    let mut first_request_path = None;

    if let Some(col) = &bundle.collection {
        let base_name = sanitize_fs_name(&col.name, "Imported Collection");
        let target_dir = unique_dir_path(workspace_root, &base_name);
        std::fs::create_dir_all(&target_dir)?;

        write_requests_and_folders(
            &target_dir,
            &col.requests,
            &col.folders,
            &mut first_request_path,
        )?;
        request_count = count_collection_requests(col);

        let meta =
            aura_sync::workspace_meta::WorkspaceMetadata::reconcile_with_disk(&target_dir, None)?;
        let _ = meta.save_collection_to_disk(&target_dir);

        collection_name = target_dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string());
        collection_dir = Some(target_dir);
    }

    let env_target_dir = collection_dir.as_deref().unwrap_or(workspace_root);
    let mut env_names: HashSet<String> = existing_env_names.iter().cloned().collect();
    let mut env_count = 0usize;
    for env in &bundle.environments {
        let mut deduped = env.clone();
        deduped.name = deduplicate_name(&env.name, &env_names);
        env_names.insert(deduped.name.clone());
        aura_sync::environment::save_environment_to_dir(env_target_dir, &deduped, None)?;
        env_count += 1;
    }

    Ok(ImportDiskSummary {
        collection_dir,
        collection_name,
        request_count,
        env_count,
        first_request_path,
    })
}

fn write_requests_and_folders(
    dir: &Path,
    requests: &[AuraRequest],
    folders: &[Folder],
    first_request_path: &mut Option<PathBuf>,
) -> anyhow::Result<()> {
    let mut used_files: HashSet<String> = HashSet::new();
    for req in requests {
        let base = sanitize_fs_name(&req.name, "Request");
        let unique = deduplicate_name(&base, &used_files);
        used_files.insert(unique.clone());
        let file_path = dir.join(format!("{unique}.aura"));
        let content = aura_parser::request_to_spec(req);
        std::fs::write(&file_path, content)?;
        if first_request_path.is_none() {
            *first_request_path = Some(file_path);
        }
    }

    let mut used_dirs: HashSet<String> = HashSet::new();
    for folder in folders {
        let base = sanitize_fs_name(&folder.name, "Folder");
        let unique = deduplicate_name(&base, &used_dirs);
        used_dirs.insert(unique.clone());
        let sub_dir = dir.join(&unique);
        std::fs::create_dir_all(&sub_dir)?;
        write_requests_and_folders(
            &sub_dir,
            &folder.requests,
            &folder.subfolders,
            first_request_path,
        )?;
    }

    Ok(())
}

fn sanitize_fs_name(name: &str, fallback: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    if cleaned.is_empty() {
        fallback.to_string()
    } else {
        cleaned
    }
}

fn unique_dir_path(parent: &Path, base: &str) -> PathBuf {
    let candidate = parent.join(base);
    if !candidate.exists() {
        return candidate;
    }
    let mut idx = 2usize;
    loop {
        let next = parent.join(format!("{base} ({idx})"));
        if !next.exists() {
            return next;
        }
        idx += 1;
    }
}

fn deduplicate_name(base: &str, existing: &HashSet<String>) -> String {
    if !existing.contains(base) {
        return base.to_string();
    }
    let mut idx = 2usize;
    loop {
        let candidate = format!("{base} ({idx})");
        if !existing.contains(&candidate) {
            return candidate;
        }
        idx += 1;
    }
}

fn count_collection_requests(col: &Collection) -> usize {
    col.requests.len() + col.folders.iter().map(count_folder_requests).sum::<usize>()
}

fn count_folder_requests(folder: &Folder) -> usize {
    folder.requests.len()
        + folder
            .subfolders
            .iter()
            .map(count_folder_requests)
            .sum::<usize>()
}

fn first_collection_request(col: &Collection) -> Option<&AuraRequest> {
    if let Some(r) = col.requests.first() {
        return Some(r);
    }
    for f in &col.folders {
        if let Some(r) = first_folder_request(f) {
            return Some(r);
        }
    }
    None
}

fn first_folder_request(folder: &Folder) -> Option<&AuraRequest> {
    if let Some(r) = folder.requests.first() {
        return Some(r);
    }
    for sub in &folder.subfolders {
        if let Some(r) = first_folder_request(sub) {
            return Some(r);
        }
    }
    None
}
