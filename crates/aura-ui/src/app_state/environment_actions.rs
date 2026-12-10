use super::{AuraAppState, EnvironmentDraft, EnvironmentEditorMode, EnvironmentEditorState};
use std::path::PathBuf;

impl AuraAppState {
    pub fn reload_environments_from_workspace(&mut self) {
        if let Some(root) = self.workspace_store.workspace_root.as_deref() {
            let envs = aura_sync::load_environments_from_dir(root);
            self.apply_loaded_environments(envs);
        } else {
            self.environments.clear();
            self.active_environment_id = None;
        }
    }

    pub(crate) fn apply_loaded_environments(
        &mut self,
        envs: Vec<(PathBuf, aura_core::model::EnvironmentProfile)>,
    ) {
        if self.workspace_store.workspace_root.is_none() {
            self.environments.clear();
            self.active_environment_id = None;
            return;
        }
        self.environments = envs;
        if let Some(col) = self.workspace_store.active_collection() {
            self.active_environment_id = col.active_environment_id.clone();
        }
        if let Some(active_id) = &self.active_environment_id {
            if !self.environments.iter().any(|(_, e)| &e.id == active_id) {
                self.active_environment_id = None;
                if let Some(col) = self.workspace_store.active_collection_mut() {
                    col.active_environment_id = None;
                }
            }
        }
    }

    pub fn active_environment(&self) -> Option<&aura_core::model::EnvironmentProfile> {
        let id = self.active_environment_id.as_deref()?;
        self.environments
            .iter()
            .find(|(_, e)| e.id == id)
            .map(|(_, e)| e)
    }

    pub fn active_environment_vars(&self) -> std::collections::HashMap<String, String> {
        let mut map = std::collections::HashMap::new();
        if let Some(env) = self.active_environment() {
            for v in &env.variables {
                if v.enabled && !v.key.trim().is_empty() {
                    map.insert(v.key.clone(), v.value.clone());
                }
            }
        }
        map
    }

    pub fn set_active_environment(&mut self, id: Option<String>) {
        self.active_environment_id = id.clone();
        if let Some(col) = self.workspace_store.active_collection_mut() {
            col.active_environment_id = id;
        }
        self.save_current_workspace_manifest();
        self.is_env_dropdown_open = false;
    }

    fn new_environment_draft() -> EnvironmentDraft {
        let profile = aura_core::model::EnvironmentProfile {
            id: uuid::Uuid::new_v4().to_string(),
            name: "New Environment".to_string(),
            variables: vec![aura_core::model::VariableItem {
                key: String::new(),
                value: String::new(),
                enabled: true,
                is_secret: false,
            }],
        };
        let code_buffer = aura_sync::environment_to_toml(&profile).unwrap_or_default();
        EnvironmentDraft {
            original_path: None,
            profile,
            mode: EnvironmentEditorMode::Ui,
            code_buffer,
            code_error: None,
            is_dirty: true,
        }
    }

    fn build_env_drafts(&self) -> Vec<EnvironmentDraft> {
        self.environments
            .iter()
            .map(|(path, env)| EnvironmentDraft {
                original_path: Some(path.clone()),
                profile: env.clone(),
                mode: EnvironmentEditorMode::Ui,
                code_buffer: aura_sync::environment_to_toml(env).unwrap_or_default(),
                code_error: None,
                is_dirty: false,
            })
            .collect()
    }

    pub fn open_environment_manager(&mut self, select_id: Option<&str>) {
        self.is_env_dropdown_open = false;
        self.revealed_env_secret_rows.clear();
        let mut drafts = self.build_env_drafts();
        if drafts.is_empty() {
            drafts.push(Self::new_environment_draft());
        }
        let selected_id = select_id
            .and_then(|id| {
                drafts
                    .iter()
                    .find(|d| d.profile.id == id)
                    .map(|d| d.profile.id.clone())
            })
            .or_else(|| {
                self.active_environment_id.as_ref().and_then(|aid| {
                    drafts
                        .iter()
                        .find(|d| &d.profile.id == aid)
                        .map(|d| d.profile.id.clone())
                })
            })
            .unwrap_or_else(|| drafts[0].profile.id.clone());

        self.environment_editor = Some(EnvironmentEditorState {
            drafts,
            selected_id,
            confirm_close: false,
            last_saved_message: None,
            aws_profile_input: String::new(),
        });
    }

    pub fn open_new_environment_editor(&mut self) {
        self.is_env_dropdown_open = false;
        self.revealed_env_secret_rows.clear();
        let new_draft = Self::new_environment_draft();
        let new_id = new_draft.profile.id.clone();

        if let Some(ref mut ed) = self.environment_editor {
            ed.drafts.push(new_draft);
            ed.selected_id = new_id;
            ed.confirm_close = false;
            ed.last_saved_message = None;
        } else {
            let mut drafts = self.build_env_drafts();
            drafts.push(new_draft);
            self.environment_editor = Some(EnvironmentEditorState {
                drafts,
                selected_id: new_id,
                confirm_close: false,
                last_saved_message: None,
                aws_profile_input: String::new(),
            });
        }
    }

    /// Populates or updates `AWS_PROFILE`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`,
    /// `AWS_SESSION_TOKEN`, and `AWS_REGION` in the currently selected environment draft
    /// using `aws-creds://` secret references.
    pub fn populate_aws_profile_variables(&mut self, profile_override: Option<&str>) {
        let Some(ref mut ed) = self.environment_editor else {
            return;
        };
        let profile = profile_override
            .unwrap_or(&ed.aws_profile_input)
            .trim()
            .to_string();

        let Some(draft) = ed.current_mut() else {
            return;
        };

        // Remove single empty placeholder row if that's all that's present
        if draft.profile.variables.len() == 1
            && draft.profile.variables[0].key.trim().is_empty()
            && draft.profile.variables[0].value.trim().is_empty()
        {
            draft.profile.variables.clear();
        }

        let entries: Vec<(&str, String, bool)> = if profile.is_empty() {
            vec![
                ("AWS_ACCESS_KEY_ID", "aws-creds://access_key_id".to_string(), true),
                ("AWS_SECRET_ACCESS_KEY", "aws-creds://secret_access_key".to_string(), true),
                ("AWS_SESSION_TOKEN", "aws-creds://session_token".to_string(), true),
                ("AWS_REGION", "aws-creds://region".to_string(), false),
            ]
        } else {
            vec![
                ("AWS_PROFILE", profile.clone(), false),
                (
                    "AWS_ACCESS_KEY_ID",
                    "aws-creds://{{AWS_PROFILE}}@access_key_id".to_string(),
                    true,
                ),
                (
                    "AWS_SECRET_ACCESS_KEY",
                    "aws-creds://{{AWS_PROFILE}}@secret_access_key".to_string(),
                    true,
                ),
                (
                    "AWS_SESSION_TOKEN",
                    "aws-creds://{{AWS_PROFILE}}@session_token".to_string(),
                    true,
                ),
                (
                    "AWS_REGION",
                    "aws-creds://{{AWS_PROFILE}}@region".to_string(),
                    false,
                ),
            ]
        };

        for (key, value, is_secret) in entries {
            if let Some(existing) = draft
                .profile
                .variables
                .iter_mut()
                .find(|v| v.key.trim() == key)
            {
                existing.value = value;
                existing.enabled = true;
                existing.is_secret = is_secret;
            } else {
                draft.profile.variables.push(aura_core::model::VariableItem {
                    key: key.to_string(),
                    value,
                    enabled: true,
                    is_secret,
                });
            }
        }

        draft.code_buffer = aura_sync::environment_to_toml(&draft.profile).unwrap_or_default();
        draft.is_dirty = true;
        ed.last_saved_message = Some(if profile.is_empty() {
            "Added AWS credential variables (OS env / default profile)".to_string()
        } else {
            format!("Added AWS credential variables for profile '{profile}'")
        });
    }

    pub fn open_environment_editor(&mut self, id: &str) {
        self.open_environment_manager(Some(id));
    }

    pub fn select_environment_draft(&mut self, id: &str) {
        let Some(ref mut ed) = self.environment_editor else {
            return;
        };
        if ed.selected_id != id && ed.drafts.iter().any(|d| d.profile.id == id) {
            ed.selected_id = id.to_string();
            ed.confirm_close = false;
            ed.last_saved_message = None;
            self.revealed_env_secret_rows.clear();
        }
    }

    pub fn set_environment_editor_mode(&mut self, mode: EnvironmentEditorMode) {
        let Some(ref mut ed) = self.environment_editor else {
            return;
        };
        let Some(draft) = ed.current_mut() else {
            return;
        };
        if draft.mode == mode {
            return;
        }
        match mode {
            EnvironmentEditorMode::Code => {
                draft.code_buffer =
                    aura_sync::environment_to_toml(&draft.profile).unwrap_or_default();
                draft.code_error = None;
                draft.mode = EnvironmentEditorMode::Code;
            }
            EnvironmentEditorMode::Ui => {
                if draft.code_error.is_none() {
                    draft.mode = EnvironmentEditorMode::Ui;
                }
            }
        }
    }

    pub fn update_environment_code_buffer(&mut self, text: String) {
        let Some(ref mut ed) = self.environment_editor else {
            return;
        };
        let Some(draft) = ed.current_mut() else {
            return;
        };
        if draft.code_buffer == text {
            return;
        }
        draft.code_buffer = text.clone();
        draft.is_dirty = true;
        match aura_sync::toml_to_environment(&text, Some(&draft.profile.id)) {
            Ok(parsed) => {
                draft.profile = parsed;
                draft.code_error = None;
            }
            Err(err) => {
                draft.code_error = Some(err.to_string());
            }
        }
        ed.last_saved_message = None;
    }

    pub fn format_environment_code_buffer(&mut self) {
        let Some(ref mut ed) = self.environment_editor else {
            return;
        };
        let Some(draft) = ed.current_mut() else {
            return;
        };
        if draft.code_error.is_none() {
            if let Ok(formatted) = aura_sync::environment_to_toml(&draft.profile) {
                if draft.code_buffer != formatted {
                    draft.code_buffer = formatted;
                    draft.is_dirty = true;
                    ed.last_saved_message = None;
                }
            }
        }
    }

    pub fn request_close_environment_editor(&mut self) {
        if let Some(ref mut ed) = self.environment_editor {
            if ed.has_dirty() && !ed.confirm_close {
                ed.confirm_close = true;
                return;
            }
        }
        self.close_environment_editor();
    }

    pub fn cancel_close_environment_editor(&mut self) {
        if let Some(ref mut ed) = self.environment_editor {
            ed.confirm_close = false;
        }
    }

    pub fn close_environment_editor(&mut self) {
        self.environment_editor = None;
        self.revealed_env_secret_rows.clear();
    }

    fn persist_env_draft(
        root: &std::path::Path,
        draft: &mut EnvironmentDraft,
    ) -> anyhow::Result<PathBuf> {
        if draft.mode == EnvironmentEditorMode::Code {
            if let Some(ref err) = draft.code_error {
                anyhow::bail!("Fix TOML syntax errors before saving: {err}");
            }
        }
        if draft.profile.name.trim().is_empty() {
            draft.profile.name = "environment".to_string();
        }
        draft
            .profile
            .variables
            .retain(|v| !v.key.trim().is_empty() || !v.value.trim().is_empty());
        // Persist any newly entered plaintext secret variables into the OS Keychain
        // and replace their in-memory value with a `keyring://` reference before saving TOML.
        let env_svc = aura_core::model::VariableItem::env_keychain_service(&draft.profile.name);
        for v in &mut draft.profile.variables {
            let key = v.key.trim().to_string();
            if v.is_secret
                && !key.is_empty()
                && !aura_core::model::VariableItem::is_secret_uri(&v.value)
            {
                if let Err(e) = aura_engine::keychain_set(&env_svc, &key, &v.value) {
                    tracing::warn!(error = %e, key = %key, "Failed to store secret in OS Keychain");
                } else {
                    v.value =
                        aura_core::model::VariableItem::env_keychain_uri(&draft.profile.name, &key);
                }
            }
        }
        let saved_path = aura_sync::save_environment_to_dir(
            root,
            &draft.profile,
            draft.original_path.as_deref(),
        )?;
        draft.original_path = Some(saved_path.clone());
        draft.code_buffer = aura_sync::environment_to_toml(&draft.profile).unwrap_or_default();
        draft.code_error = None;
        draft.is_dirty = false;
        Ok(saved_path)
    }

    pub fn save_environment_editor(&mut self) -> anyhow::Result<()> {
        let Some(ref mut ed) = self.environment_editor else {
            return Ok(());
        };
        let Some(draft) = ed.current() else {
            return Ok(());
        };
        if draft.mode == EnvironmentEditorMode::Code {
            if let Some(ref err) = draft.code_error {
                anyhow::bail!("Fix TOML syntax errors before saving: {err}");
            }
        }
        let Some(root) = self.workspace_store.workspace_root.clone() else {
            self.status_message =
                Some("Open a workspace folder first to save environments".to_string());
            return Ok(());
        };
        let selected_id = ed.selected_id.clone();
        let was_active = self.active_environment_id.as_deref() == Some(selected_id.as_str());
        let saved_path = {
            let draft = ed.current_mut().expect("checked above");
            Self::persist_env_draft(&root, draft)?
        };
        self.revealed_env_secret_rows.clear();
        self.reload_environments_from_workspace();

        let mut activated_id: Option<String> = None;
        let mut saved_name = String::new();
        if let Some(ref mut ed) = self.environment_editor {
            if let Some((_, matched)) = self.environments.iter().find(|(p, _)| p == &saved_path) {
                saved_name = matched.name.clone();
                if let Some(draft) = ed.current_mut() {
                    draft.profile.id = matched.id.clone();
                }
                ed.selected_id = matched.id.clone();
                if was_active || self.active_environment_id.is_none() {
                    activated_id = Some(matched.id.clone());
                }
            } else if let Some(draft) = ed.current() {
                saved_name = draft.profile.name.clone();
            }
            ed.confirm_close = false;
            ed.last_saved_message = Some(format!("Saved '{saved_name}'"));
        }
        if let Some(id) = activated_id {
            self.set_active_environment(Some(id));
        }
        self.status_message = Some(format!("Saved environment '{saved_name}'"));
        Ok(())
    }

    pub fn save_all_environment_drafts(&mut self) -> anyhow::Result<()> {
        let Some(ref ed) = self.environment_editor else {
            return Ok(());
        };
        for draft in &ed.drafts {
            if draft.is_dirty && draft.mode == EnvironmentEditorMode::Code {
                if let Some(ref err) = draft.code_error {
                    anyhow::bail!(
                        "Fix TOML syntax errors in '{}' before saving: {err}",
                        draft.profile.name
                    );
                }
            }
        }
        let Some(root) = self.workspace_store.workspace_root.clone() else {
            self.status_message =
                Some("Open a workspace folder first to save environments".to_string());
            return Ok(());
        };
        let mut saved_count = 0usize;
        let mut saved_paths: Vec<(String, PathBuf)> = Vec::new();
        if let Some(ref mut ed) = self.environment_editor {
            for draft in &mut ed.drafts {
                if draft.is_dirty {
                    let old_id = draft.profile.id.clone();
                    let path = Self::persist_env_draft(&root, draft)?;
                    saved_paths.push((old_id, path));
                    saved_count += 1;
                }
            }
        }
        if saved_count == 0 {
            return self.save_environment_editor();
        }
        self.revealed_env_secret_rows.clear();
        self.reload_environments_from_workspace();

        let mut activated_id: Option<String> = None;
        if let Some(ref mut ed) = self.environment_editor {
            for (old_id, path) in saved_paths {
                if let Some((_, matched)) = self.environments.iter().find(|(p, _)| p == &path) {
                    if let Some(draft) = ed.drafts.iter_mut().find(|d| d.profile.id == old_id) {
                        draft.profile.id = matched.id.clone();
                    }
                    if ed.selected_id == old_id {
                        ed.selected_id = matched.id.clone();
                    }
                    if self.active_environment_id.as_deref() == Some(old_id.as_str())
                        || (self.active_environment_id.is_none() && activated_id.is_none())
                    {
                        activated_id = Some(matched.id.clone());
                    }
                }
            }
            ed.confirm_close = false;
            ed.last_saved_message = Some(format!("Saved {saved_count} environment(s)"));
        }
        if let Some(id) = activated_id {
            self.set_active_environment(Some(id));
        }
        self.status_message = Some(format!("Saved {saved_count} environment(s)"));
        Ok(())
    }

    pub fn save_all_and_close_environment_editor(&mut self) -> anyhow::Result<()> {
        self.save_all_environment_drafts()?;
        self.close_environment_editor();
        Ok(())
    }

    pub fn duplicate_environment_in_editor(&mut self, id: &str) -> anyhow::Result<()> {
        let Some(ref mut ed) = self.environment_editor else {
            return Ok(());
        };
        let Some(src) = ed.drafts.iter().find(|d| d.profile.id == id).cloned() else {
            return Ok(());
        };
        let mut dup_profile = src.profile;
        dup_profile.id = uuid::Uuid::new_v4().to_string();
        dup_profile.name = format!("{} Copy", dup_profile.name);
        let code_buffer = aura_sync::environment_to_toml(&dup_profile).unwrap_or_default();
        let new_id = dup_profile.id.clone();
        let mut new_draft = EnvironmentDraft {
            original_path: None,
            profile: dup_profile,
            mode: EnvironmentEditorMode::Ui,
            code_buffer,
            code_error: None,
            is_dirty: true,
        };
        if let Some(root) = self.workspace_store.workspace_root.clone() {
            if let Ok(saved_path) = Self::persist_env_draft(&root, &mut new_draft) {
                self.reload_environments_from_workspace();
                if let Some((_, matched)) = self.environments.iter().find(|(p, _)| p == &saved_path)
                {
                    new_draft.profile.id = matched.id.clone();
                }
            }
        }
        let final_id = new_draft.profile.id.clone();
        if let Some(ref mut ed) = self.environment_editor {
            ed.drafts.push(new_draft);
            ed.selected_id = final_id.clone();
            ed.confirm_close = false;
            ed.last_saved_message = None;
        } else {
            let _ = new_id;
        }
        self.revealed_env_secret_rows.clear();
        Ok(())
    }

    /// Removes an environment draft from the editor after disk deletion (or if unsaved).
    pub fn remove_environment_editor_draft(&mut self, id: &str) {
        if let Some(ref mut ed) = self.environment_editor {
            ed.drafts.retain(|d| d.profile.id != id);
            if ed.drafts.is_empty() {
                let blank = Self::new_environment_draft();
                ed.selected_id = blank.profile.id.clone();
                ed.drafts.push(blank);
            } else if ed.selected_id == id {
                ed.selected_id = ed.drafts[0].profile.id.clone();
            }
            ed.confirm_close = false;
            ed.last_saved_message = None;
        }
        self.revealed_env_secret_rows.clear();
    }

    #[cfg(test)]
    pub fn delete_environment_in_editor(&mut self, id: &str) -> anyhow::Result<()> {
        let has_path = self
            .environment_editor
            .as_ref()
            .and_then(|ed| ed.drafts.iter().find(|d| d.profile.id == id))
            .is_some_and(|d| d.original_path.is_some());
        if has_path {
            self.delete_environment(id)?;
        }
        self.remove_environment_editor_draft(id);
        Ok(())
    }

    pub fn duplicate_environment(&mut self, id: &str) -> anyhow::Result<()> {
        let Some(root) = self.workspace_store.workspace_root.clone() else {
            return Ok(());
        };
        let Some((_, src)) = self.environments.iter().find(|(_, e)| e.id == id).cloned() else {
            return Ok(());
        };
        let mut dup = src.clone();
        dup.id = uuid::Uuid::new_v4().to_string();
        dup.name = format!("{} Copy", src.name);
        aura_sync::save_environment_to_dir(&root, &dup, None)?;
        self.reload_environments_from_workspace();
        self.status_message = Some(format!("Duplicated environment '{}'", dup.name));
        Ok(())
    }

    pub fn copy_environment(&mut self, id: &str) {
        if let Some((_, src)) = self.environments.iter().find(|(_, e)| e.id == id) {
            self.clipboard_environment = Some(src.clone());
            self.status_message = Some(format!("Copied environment '{}'", src.name));
        }
    }

    pub fn paste_environment(&mut self) -> anyhow::Result<()> {
        let Some(root) = self.workspace_store.workspace_root.clone() else {
            return Ok(());
        };
        let Some(src) = self.clipboard_environment.clone() else {
            return Ok(());
        };
        let mut pasted = src;
        pasted.id = uuid::Uuid::new_v4().to_string();
        if self
            .environments
            .iter()
            .any(|(_, e)| e.name.eq_ignore_ascii_case(&pasted.name))
        {
            pasted.name = format!("{} Copy", pasted.name);
        }
        aura_sync::save_environment_to_dir(&root, &pasted, None)?;
        self.reload_environments_from_workspace();
        self.status_message = Some(format!("Pasted environment '{}'", pasted.name));
        Ok(())
    }

    /// Returns `(path, name)` for an environment profile if it exists on disk.
    pub fn prepare_delete_environment(&self, id: &str) -> Option<(std::path::PathBuf, String)> {
        self.environments
            .iter()
            .find(|(_, e)| e.id == id)
            .map(|(p, e)| (p.clone(), e.name.clone()))
    }

    /// Applies post-deletion state updates after `WorkspaceService::delete_file` completes.
    pub fn apply_deleted_environment(&mut self, id: &str, name: &str) {
        if self.active_environment_id.as_deref() == Some(id) {
            self.set_active_environment(None);
        }
        self.reload_environments_from_workspace();
        self.status_message = Some(format!("Deleted environment '{name}'"));
    }

    #[cfg(test)]
    pub fn delete_environment(&mut self, id: &str) -> anyhow::Result<()> {
        if let Some((path, env)) = self.environments.iter().find(|(_, e)| e.id == id).cloned() {
            if path.exists() {
                std::fs::remove_file(&path)?;
            }
            self.apply_deleted_environment(id, &env.name);
        }
        Ok(())
    }
}
