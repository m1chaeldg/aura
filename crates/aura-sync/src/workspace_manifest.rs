//! Workspace Manifest persistence (`*.aura-workspace.json`) and Collection linking helpers.

use crate::workspace_meta::WorkspaceMetadata;
use anyhow::{anyhow, Context, Result};
use aura_core::model::{CollectionMeta, WorkspaceManifest};
use std::fs;
use std::path::{Path, PathBuf};

/// File extension suffix for Aura workspace manifest files.
pub const WORKSPACE_MANIFEST_SUFFIX: &str = ".aura-workspace.json";

/// Sanitizes a workspace name into a safe filename stem.
pub fn sanitize_workspace_filename(name: &str) -> String {
    let sanitized: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = sanitized.trim().replace(' ', "_");
    if trimmed.is_empty() {
        "workspace".to_string()
    } else {
        trimmed
    }
}

/// Returns the default manifest filename for a workspace name (e.g. `My_Workspace.aura-workspace.json`).
pub fn workspace_manifest_filename(name: &str) -> String {
    format!("{}{}", sanitize_workspace_filename(name), WORKSPACE_MANIFEST_SUFFIX)
}

/// Returns true if the path points to a workspace manifest file.
pub fn is_workspace_manifest_path(path: &Path) -> bool {
    path.is_file()
        && path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|n| n.ends_with(WORKSPACE_MANIFEST_SUFFIX))
}

/// Loads a `WorkspaceManifest` from a JSON file.
pub fn load_workspace_manifest(path: &Path) -> Result<WorkspaceManifest> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read workspace manifest '{}'", path.display()))?;
    let manifest: WorkspaceManifest = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse workspace manifest '{}'", path.display()))?;
    Ok(manifest)
}

/// Saves a `WorkspaceManifest` to a JSON file, creating parent directories if needed.
pub fn save_workspace_manifest(manifest: &WorkspaceManifest, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create workspace dir '{}'", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(manifest)
        .context("Failed to serialize workspace manifest")?;
    fs::write(path, json)
        .with_context(|| format!("Failed to write workspace manifest '{}'", path.display()))?;
    Ok(())
}

/// Lists all valid `*.aura-workspace.json` manifests inside a directory, sorted by name.
pub fn list_workspaces_in_dir(dir: &Path) -> Vec<(PathBuf, WorkspaceManifest)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !is_workspace_manifest_path(&path) {
            continue;
        }
        if let Ok(manifest) = load_workspace_manifest(&path) {
            out.push((path, manifest));
        }
    }
    out.sort_by(|a, b| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase()));
    out
}

/// Creates a new collection directory on disk with `collection.json` and `environments/`.
pub fn create_collection_dir(path: &Path, name: &str) -> Result<CollectionMeta> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err(anyhow!("Collection name cannot be empty"));
    }

    fs::create_dir_all(path)
        .with_context(|| format!("Failed to create collection directory '{}'", path.display()))?;
    fs::create_dir_all(path.join("environments"))?;

    let meta = WorkspaceMetadata::new(trimmed_name);
    meta.save_collection_to_disk(path)?;

    Ok(CollectionMeta {
        id: uuid::Uuid::new_v4().to_string(),
        name: trimmed_name.to_string(),
        path: path.to_path_buf(),
        active_environment_id: None,
    })
}

/// Links an existing folder on disk as a collection, reading `collection.json` or `workspace.json` if present.
pub fn link_collection_dir(path: &Path) -> Result<CollectionMeta> {
    if !path.exists() || !path.is_dir() {
        return Err(anyhow!(
            "Collection path '{}' does not exist or is not a directory",
            path.display()
        ));
    }

    let existing_meta = WorkspaceMetadata::load_collection_from_disk(path).ok();
    let name = existing_meta
        .as_ref()
        .map(|m| m.name.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| {
            path.file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Collection".to_string())
        });

    Ok(CollectionMeta {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        path: path.to_path_buf(),
        active_environment_id: None,
    })
}

/// Wraps a legacy single-folder workspace directory into an in-memory `WorkspaceManifest`
/// containing that directory as its single collection.
pub fn wrap_legacy_folder_as_manifest(folder: &Path) -> Result<WorkspaceManifest> {
    let col = link_collection_dir(folder)?;
    let mut manifest = WorkspaceManifest::new(col.name.clone());
    manifest.active_collection_id = Some(col.id.clone());
    manifest.collections.push(col);
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_manifest_roundtrip_and_list() {
        let dir = std::env::temp_dir().join(format!("aura_ws_manifest_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();

        let col_dir = dir.join("payments-api");
        let col_meta = create_collection_dir(&col_dir, "Payments API").unwrap();
        assert!(col_dir.join("collection.json").exists());
        assert!(col_dir.join("environments").exists());

        let mut manifest = WorkspaceManifest::new("Work");
        manifest.collections.push(col_meta.clone());
        manifest.active_collection_id = Some(col_meta.id.clone());

        let manifest_path = dir.join(workspace_manifest_filename(&manifest.name));
        save_workspace_manifest(&manifest, &manifest_path).unwrap();

        let loaded = load_workspace_manifest(&manifest_path).unwrap();
        assert_eq!(loaded.name, "Work");
        assert_eq!(loaded.collections.len(), 1);
        assert_eq!(loaded.collections[0].name, "Payments API");
        assert_eq!(loaded.collections[0].path, col_dir);

        let listed = list_workspaces_in_dir(&dir);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].1.id, manifest.id);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_wrap_legacy_folder_reads_workspace_json_name() {
        let dir = std::env::temp_dir().join(format!("aura_legacy_ws_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();

        let legacy_meta = WorkspaceMetadata::new("Legacy Project");
        legacy_meta.save_to_disk(&dir).unwrap();

        let manifest = wrap_legacy_folder_as_manifest(&dir).unwrap();
        assert_eq!(manifest.name, "Legacy Project");
        assert_eq!(manifest.collections.len(), 1);
        assert_eq!(manifest.collections[0].name, "Legacy Project");
        assert_eq!(manifest.collections[0].path, dir);

        let _ = fs::remove_dir_all(&dir);
    }
}
