//! Asynchronous History Persistence Service conforming to AGENTS.md Layer B.

use anyhow::{Context, Result};
use aura_core::model::HistoryEntry;
use std::fs;
use std::path::{Path, PathBuf};

/// Service responsible for persisting and loading API request/response history off the UI thread.
pub struct HistoryService;

impl HistoryService {
    /// Returns the default OS user config path for history (`<config_dir>/aura/history.json`).
    pub fn default_history_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("aura").join("history.json"))
    }

    /// Loads history entries from the default path (blocking; call on a background executor).
    pub fn load_default() -> Vec<HistoryEntry> {
        match Self::default_history_path() {
            Some(ref path) => Self::load_from_path(path),
            None => Vec::new(),
        }
    }

    /// Saves history entries to the default path (blocking; call on a background executor).
    pub fn save_default(entries: &[HistoryEntry]) -> Result<()> {
        let path = Self::default_history_path()
            .ok_or_else(|| anyhow::anyhow!("Could not determine OS config directory"))?;
        Self::save_to_path(&path, entries)
    }

    /// Loads history entries from a specific file path, returning an empty list if missing or corrupt.
    pub fn load_from_path(path: &Path) -> Vec<HistoryEntry> {
        if !path.exists() {
            return Vec::new();
        }
        let Ok(content) = fs::read_to_string(path) else {
            return Vec::new();
        };
        serde_json::from_str(&content).unwrap_or_default()
    }

    /// Saves history entries to a specific file path, creating parent directories if needed.
    pub fn save_to_path(path: &Path, entries: &[HistoryEntry]) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create history dir {}", parent.display()))?;
        }
        let json = serde_json::to_string(entries)?;
        fs::write(path, json)?;
        Ok(())
    }
}
