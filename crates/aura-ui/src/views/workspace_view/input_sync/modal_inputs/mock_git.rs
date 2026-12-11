use crate::input_registry::InputKey;
use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(super) fn sync_mock_and_git_modal_inputs(
        &self,
        inputs: &mut crate::input_registry::InputRegistry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.active_tab().is_some_and(|t| t.is_mock_server_tab()) {
            inputs.ensure_input(
                InputKey::MockHostPort,
                &self.state.mock.host_port,
                "127.0.0.1:18080",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockPassthroughUrl,
                &self.state.mock.passthrough_url,
                "https://api.example.com",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockProfileName,
                &self.state.mock.new_profile_name,
                "New profile name...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockSearch,
                &self.state.mock.search_query,
                "Filter rules...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleName,
                &self.state.mock.rule_name,
                "Rule name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRulePath,
                &self.state.mock.rule_path,
                "/api/users/:id",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleStatus,
                &self.state.mock.rule_status,
                "200",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleDelay,
                &self.state.mock.rule_delay_ms,
                "Delay ms (0)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            let mock_body_lang = self
                .state
                .mock
                .selected_rule_idx
                .and_then(|idx| self.state.mock.config.routes.get(idx))
                .map(|r| {
                    if r.response.mode == aura_core::mock::MockResponseMode::Script {
                        "javascript"
                    } else {
                        let ct = r
                            .response
                            .headers
                            .iter()
                            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                            .map(|(_, v)| v.to_ascii_lowercase())
                            .unwrap_or_default();
                        if ct.contains("xml") {
                            "xml"
                        } else if ct.contains("html") {
                            "html"
                        } else if ct.contains("text/plain") {
                            "text"
                        } else if ct.contains("json")
                            || self.state.mock.rule_body.trim_start().starts_with('{')
                            || self.state.mock.rule_body.trim_start().starts_with('[')
                        {
                            "json"
                        } else {
                            "json"
                        }
                    }
                })
                .unwrap_or("json");

            let mock_route_params =
                crate::editor_support::extract_mock_route_params(&self.state.mock.rule_path);
            let active_ds_name = self.state.mock.rule_dataset_name.trim().to_string();
            let mut mock_dataset_fields = Vec::new();
            if !active_ds_name.is_empty() {
                if let Some(ds_cfg) = self
                    .state
                    .mock
                    .config
                    .datasets
                    .iter()
                    .find(|d| d.name == active_ds_name)
                {
                    match &ds_cfg.source {
                        aura_core::mock::MockDatasetSource::InlineJson { rows, .. } => {
                            mock_dataset_fields = aura_mock::preview_dataset_rows(rows).columns;
                        }
                        aura_core::mock::MockDatasetSource::File { path, .. } => {
                            let cached = self
                                .state
                                .mock
                                .dataset_preview_cache
                                .get(&active_ds_name)
                                .filter(|(cached_path, _)| cached_path == path);
                            if let Some((_, preview)) = cached {
                                mock_dataset_fields = preview.columns.clone();
                            } else if !path.trim().is_empty() {
                                let ds_name_owned = active_ds_name.clone();
                                let path_owned = path.clone();
                                cx.spawn(async move |this, cx| {
                                    let path_bg = path_owned.clone();
                                    let preview = cx
                                        .background_executor()
                                        .spawn(async move {
                                            aura_mock::preview_dataset_file(&path_bg)
                                                .unwrap_or_default()
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.state.mock.dataset_preview_cache.insert(
                                            ds_name_owned,
                                            (path_owned, preview),
                                        );
                                        cx.notify();
                                    });
                                })
                                .detach();
                            }
                        }
                    }
                }
            }
            inputs.update_mock_editor_context(mock_route_params, mock_dataset_fields);

            inputs.ensure_editor(
                InputKey::MockRuleBody,
                &self.state.mock.rule_body,
                "Response body / Template / JS script",
                mock_body_lang,
                window,
                cx,
                Self::handle_editor_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleFilePath,
                &self.state.mock.rule_file_path,
                "Path to response file (e.g. C:/path/to/sample.png)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleDatasetName,
                &self.state.mock.rule_dataset_name,
                "Dataset name (e.g. users)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleDatasetIdField,
                &self.state.mock.rule_dataset_id_field,
                "id",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleHeaderKey,
                &self.state.mock.rule_header_key,
                "Header name",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::MockRuleHeaderVal,
                &self.state.mock.rule_header_val,
                "Header value",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_editor(
                InputKey::MockTomlCode,
                &self.state.mock.toml_text,
                "# Mock Server TOML config",
                "toml",
                window,
                cx,
                Self::handle_editor_event,
            );
            inputs.ensure_input(
                InputKey::MockDraftDatasetPath,
                &self.state.mock.draft_dataset_path,
                "Optional user dataset path (CSV / JSON / NDJSON)",
                false,
                window,
                cx,
                Self::handle_input_event,
            );

            if let Some(idx) = self.state.mock.selected_rule_idx {
                if let Some(rule) = self.state.mock.config.routes.get(idx) {
                    if let Some(when) = &rule.rule.when {
                        for (c_idx, node) in when.conditions.iter().enumerate() {
                            if let aura_core::mock::MockConditionNode::Leaf(cond) = node {
                                inputs.ensure_input(
                                    InputKey::MockCondProperty(c_idx),
                                    &cond.property,
                                    "Property / JSONPath",
                                    false,
                                    window,
                                    cx,
                                    Self::handle_input_event,
                                );
                                inputs.ensure_input(
                                    InputKey::MockCondValue(c_idx),
                                    &cond.value,
                                    "Expected value",
                                    false,
                                    window,
                                    cx,
                                    Self::handle_input_event,
                                );
                            }
                        }
                    }
                }
            }
        }

        if self.state.git.is_open {
            inputs.ensure_input(
                InputKey::GitCommitMessage,
                &self.state.git.commit_message,
                "Commit message (e.g. Add auth requests)...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
            inputs.ensure_input(
                InputKey::GitNewBranchName,
                &self.state.git.new_branch_name,
                "New branch name...",
                false,
                window,
                cx,
                Self::handle_input_event,
            );
        }
    }
}
