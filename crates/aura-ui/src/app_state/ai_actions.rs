use super::AuraAppState;
use crate::services::{
    AiContextSnapshot, AiReadOnlyContext, AiTabSummary, AuraAgentAction,
};
use aura_core::assertions::parse_assertion_kv;
use aura_core::extractors::parse_extractor_kv;
use aura_core::mock::MockServerConfigFile;
use aura_core::model::{
    AuraRequest, BodyType, EnvironmentProfile, HeaderItem, HttpMethod, ParamItem, VariableItem,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

impl AuraAppState {
    /// Toggles the collapsible right-side AI Assistant drawer.
    pub fn toggle_ai_drawer(&mut self) {
        self.is_ai_drawer_open = !self.is_ai_drawer_open;
    }

    /// Returns a display label for the currently selected AI provider.
    pub fn active_ai_provider_label(&self) -> String {
        let Some(ref id) = self.ai_prefs.active_provider_id else {
            return "No Provider Selected".to_string();
        };
        if let Some(cli) = self.ai_prefs.cli_profiles.iter().find(|p| &p.id == id) {
            return cli.name.clone();
        }
        if let Some(http) = self.ai_prefs.http_profiles.iter().find(|p| &p.id == id) {
            return format!("{} ({})", http.name, http.model);
        }
        id.clone()
    }

    /// Snapshots the active request, response, spec, environment, and available Aura commands
    /// for sending to an AI agent.
    pub fn build_ai_context_snapshot(&self) -> AiContextSnapshot {
        let mut snap = AiContextSnapshot::default();

        if let Some(tab) = self.tabs.get(self.active_tab_index) {
            if tab.is_mock_server_tab() {
                snap.is_mock_tab_active = true;
                snap.mock_active_profile = Some(self.mock.active_profile.clone());
                snap.mock_running = self.mock.server_handle.is_some();
                snap.mock_host_port = Some(self.mock.host_port.clone());
                snap.mock_rules_summary = self
                    .mock
                    .config
                    .routes
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let methods = if r.rule.methods.is_empty() {
                            "*".to_string()
                        } else {
                            r.rule.methods.join(",")
                        };
                        format!(
                            "[{}] {} ({}) {} {} -> {} ({:?})",
                            i,
                            r.name,
                            if r.enabled { "enabled" } else { "disabled" },
                            methods,
                            r.rule.path.display_value(),
                            r.response.status,
                            r.response.mode
                        )
                    })
                    .collect();
                snap.mock_selected_rule = self
                    .mock
                    .selected_rule_idx
                    .and_then(|idx| self.mock.config.routes.get(idx))
                    .and_then(|r| serde_json::to_string_pretty(r).ok());
                if !self.mock.toml_text.trim().is_empty() {
                    snap.mock_toml = Some(self.mock.toml_text.clone());
                } else if let Ok(toml_str) = self.mock.config.to_toml_pretty() {
                    snap.mock_toml = Some(toml_str);
                }
            } else {
                let req = &tab.request;
                snap.request_name = Some(req.name.clone());
                snap.method = Some(req.method.as_str().to_string());
                snap.url = Some(req.url.clone());
                snap.headers = req
                    .headers
                    .iter()
                    .filter(|r| r.enabled && !r.key.trim().is_empty())
                    .map(|r| (r.key.clone(), r.value.clone()))
                    .collect();
                snap.params = req
                    .params
                    .iter()
                    .filter(|r| r.enabled && !r.key.trim().is_empty())
                    .map(|r| (r.key.clone(), r.value.clone()))
                    .collect();
                snap.body = body_to_option_string(&req.body);
                if !req.scripts.pre_request.trim().is_empty() {
                    snap.pre_script = Some(req.scripts.pre_request.clone());
                }
                if !req.scripts.post_response.trim().is_empty() {
                    snap.post_script = Some(req.scripts.post_response.clone());
                }
                if !req.scripts.tests.trim().is_empty() {
                    snap.test_script = Some(req.scripts.tests.clone());
                }
                if let Some(ref buf) = tab.spec_buffer {
                    if !buf.trim().is_empty() {
                        snap.spec = Some(buf.clone());
                    }
                }
                if snap.spec.is_none() {
                    snap.spec = Some(aura_parser::request_to_spec(req));
                }

                if let Some(ref resp) = tab.response {
                    snap.response_status = Some(resp.status);
                    snap.response_headers = resp
                        .headers
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    snap.response_body = Some(resp.body.clone());
                }
            }
        }

        if let Some(env) = self.active_environment() {
            snap.env_name = Some(env.name.clone());
            let mut vars = BTreeMap::new();
            for v in &env.variables {
                if v.enabled && !v.key.trim().is_empty() {
                    vars.insert(v.key.clone(), v.value.clone());
                }
            }
            snap.env_vars = vars;
        }

        snap.available_commands = vec![
            ("cmd:send_request".into(), "Send active HTTP request".into()),
            ("cmd:new_request".into(), "Create a new request tab".into()),
            (
                "cmd:save_request".into(),
                "Save active request to disk".into(),
            ),
            ("cmd:close_tab".into(), "Close active tab".into()),
            ("cmd:export_code".into(), "Open Code Export modal".into()),
            ("cmd:mock_server".into(), "Open Mock Server workspace".into()),
            (
                "cmd:new_environment".into(),
                "Open Environment Editor".into(),
            ),
            ("cmd:import".into(), "Open Import Collection modal".into()),
            ("cmd:import_wsdl".into(), "Import WSDL / SOAP service".into()),
            ("cmd:cookies".into(), "Open Cookie Jar Manager".into()),
            ("cmd:proxy".into(), "Open Global Proxy settings".into()),
            (
                "cmd:capture_proxy".into(),
                "Open MITM Capture Proxy".into(),
            ),
            (
                "cmd:security_vault".into(),
                "Open Security Vaults & mTLS".into(),
            ),
            ("cmd:load_tester".into(), "Open Load Tester".into()),
            ("cmd:git_sync".into(), "Open Git Sync modal".into()),
            ("cmd:toggle_logs".into(), "Toggle Log Viewer".into()),
            ("cmd:toggle_layout".into(), "Toggle Split Layout".into()),
            ("cmd:toggle_sidebar".into(), "Toggle Sidebar".into()),
        ];

        snap
    }

    /// Builds an immutable `AiReadOnlyContext` snapshot for the background multi-step
    /// `aura-tool` inspection loop.
    pub fn build_ai_read_only_context(&self) -> AiReadOnlyContext {
        let collection_roots = self
            .workspace_store
            .linked_collections
            .iter()
            .map(|c| (c.name.clone(), c.root_path.clone()))
            .collect();

        let open_tabs = self
            .tabs
            .iter()
            .enumerate()
            .map(|(index, t)| AiTabSummary {
                index,
                name: t.title.clone(),
                method: t.method.as_str().to_string(),
                url: t.request.url.clone(),
                file_path: t.file_path.clone(),
                request: t.request.clone(),
            })
            .collect();

        let active_tab = self.tabs.get(self.active_tab_index);
        let active_request = active_tab.map(|t| t.request.clone());
        let active_response = active_tab.and_then(|t| t.response.clone());

        let mock_hits = self
            .mock
            .server_handle
            .as_ref()
            .map(|h| h.hit_logs())
            .unwrap_or_default();

        let load_profiles = self
            .load_saved_profiles
            .iter()
            .map(|p| p.name.clone())
            .collect();

        let snap = self.build_ai_context_snapshot();

        AiReadOnlyContext {
            workspace_root: self.workspace_store.workspace_root.clone(),
            collection_roots,
            open_tabs,
            active_tab_index: self.active_tab_index,
            active_request,
            active_response,
            environments: self.environments.clone(),
            active_env_id: self.active_environment_id.clone(),
            mock_config: self.mock.config.clone(),
            mock_active_profile: self.mock.active_profile.clone(),
            mock_available_profiles: self.mock.available_profiles.clone(),
            mock_running: self.mock.server_handle.is_some(),
            mock_host_port: self.mock.host_port.clone(),
            mock_hits,
            cookies: self.cookie_jar.cookies.clone(),
            load_profiles,
            available_commands: snap.available_commands,
            redact_secrets: self.ai_prefs.redact_secrets,
        }
    }

    /// Applies an `AuraAgentAction` to the active tab/workspace state.
    /// Returns `Ok(Some(cmd_id))` if a workspace command should be executed by the view,
    /// or `Ok(None)` if state was mutated directly.
    pub fn apply_agent_action(
        &mut self,
        action: &AuraAgentAction,
    ) -> Result<Option<String>, String> {
        match action {
            AuraAgentAction::UpdateMethodUrl { method, url } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                let http_method = parse_http_method(method);
                tab.method = http_method.clone();
                tab.request.method = http_method;
                tab.request.url = url.clone();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateBody {
                content,
                content_type,
            } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.body = make_body_type(content.clone(), content_type.as_deref());
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdatePreScript { script } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.scripts.pre_request = script.clone();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdatePostScript { script } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.scripts.post_response = script.clone();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateTestScript { script } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.scripts.tests = script.clone();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateSpec { spec } => {
                let parsed = aura_parser::parse_request(spec)
                    .map_err(|e| format!("Invalid .aura spec from AI: {e}"))?;
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request = parsed;
                tab.spec_buffer = Some(spec.clone());
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateHeaders { headers } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.headers = headers
                    .iter()
                    .map(|h| HeaderItem::new(h.key.clone(), h.value.clone()))
                    .collect();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateParams { params } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.params = params
                    .iter()
                    .map(|p| ParamItem::new(p.key.clone(), p.value.clone()))
                    .collect();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdatePathParams { path_params } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.path_params = path_params
                    .iter()
                    .map(|p| ParamItem::new(p.key.clone(), p.value.clone()))
                    .collect();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateAuth { auth } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                tab.request.auth = auth.clone();
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateAssertions { assertions } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                let mut parsed = Vec::with_capacity(assertions.len());
                for item in assertions {
                    let rule = parse_assertion_kv(&item.key, &item.value).ok_or_else(|| {
                        format!("Invalid assertion rule: {} = {}", item.key, item.value)
                    })?;
                    parsed.push(rule);
                }
                tab.request.scripts.assertions = parsed;
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::UpdateExtractors { extractors } => {
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                let mut parsed = Vec::with_capacity(extractors.len());
                for item in extractors {
                    let ext = parse_extractor_kv(&item.key, &item.value).ok_or_else(|| {
                        format!("Invalid extractor rule: {} = {}", item.key, item.value)
                    })?;
                    parsed.push(ext);
                }
                tab.request.extractors = parsed;
                tab.spec_buffer = Some(aura_parser::request_to_spec(&tab.request));
                tab.spec_error = None;
                tab.is_dirty = true;
                Ok(None)
            }
            AuraAgentAction::CreateRequest {
                name,
                method,
                url,
                headers,
                params,
                body,
                content_type,
                pre_script,
                post_script,
                test_script,
                assertions,
                extractors,
                save_path,
            } => {
                let http_method = parse_http_method(method);
                let mut req = AuraRequest::new(name.clone(), http_method, url.clone());
                req.headers = headers
                    .iter()
                    .map(|h| HeaderItem::new(h.key.clone(), h.value.clone()))
                    .collect();
                req.params = params
                    .iter()
                    .map(|p| ParamItem::new(p.key.clone(), p.value.clone()))
                    .collect();
                if let Some(b) = body {
                    req.body = make_body_type(b.clone(), content_type.as_deref());
                }
                if let Some(pre) = pre_script {
                    req.scripts.pre_request = pre.clone();
                }
                if let Some(post) = post_script {
                    req.scripts.post_response = post.clone();
                }
                if let Some(tests) = test_script {
                    req.scripts.tests = tests.clone();
                }
                for a in assertions {
                    if let Some(rule) = parse_assertion_kv(&a.key, &a.value) {
                        req.scripts.assertions.push(rule);
                    }
                }
                for e in extractors {
                    if let Some(ext) = parse_extractor_kv(&e.key, &e.value) {
                        req.extractors.push(ext);
                    }
                }
                if let Some(path_str) = save_path {
                    let target = self.resolve_ai_target_path(path_str)?;
                    if let Some(parent) = target.parent() {
                        std::fs::create_dir_all(parent)
                            .map_err(|e| format!("Failed creating directory: {e}"))?;
                    }
                    let spec = aura_parser::request_to_spec(&req);
                    std::fs::write(&target, &spec)
                        .map_err(|e| format!("Failed writing {}: {e}", target.display()))?;
                    self.open_parsed_request_in_tab(target, req);
                } else {
                    self.open_request(req);
                }
                Ok(None)
            }
            AuraAgentAction::SaveRequestAs { path } => {
                let target = self.resolve_ai_target_path(path)?;
                let tab = self
                    .tabs
                    .get_mut(self.active_tab_index)
                    .ok_or_else(|| "No active request tab".to_string())?;
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("Failed creating directory: {e}"))?;
                }
                let spec = aura_parser::request_to_spec(&tab.request);
                std::fs::write(&target, &spec)
                    .map_err(|e| format!("Failed saving {}: {e}", target.display()))?;
                tab.file_path = Some(target);
                tab.is_dirty = false;
                Ok(None)
            }
            AuraAgentAction::SwitchTab { tab_index, path } => {
                if let Some(idx) = tab_index {
                    if *idx < self.tabs.len() {
                        self.select_tab(*idx);
                        return Ok(None);
                    }
                    return Err(format!("Tab index {idx} out of range"));
                }
                if let Some(p) = path {
                    let target = self.resolve_ai_target_path(p)?;
                    if let Some(pos) = self
                        .tabs
                        .iter()
                        .position(|t| t.file_path.as_deref() == Some(target.as_path()))
                    {
                        self.select_tab(pos);
                        return Ok(None);
                    }
                    let raw = std::fs::read_to_string(&target)
                        .map_err(|e| format!("Failed reading {}: {e}", target.display()))?;
                    let req = aura_parser::parse_request(&raw)
                        .map_err(|e| format!("Failed parsing {}: {e}", target.display()))?;
                    self.open_parsed_request_in_tab(target, req);
                    return Ok(None);
                }
                Err("Specify tab_index or path".to_string())
            }
            AuraAgentAction::DeleteRequestFile { path } => {
                let target = self.resolve_ai_target_path(path)?;
                if target.exists() {
                    std::fs::remove_file(&target)
                        .map_err(|e| format!("Failed deleting {}: {e}", target.display()))?;
                    self.workspace_store.apply_delete(&target);
                }
                Ok(None)
            }
            AuraAgentAction::UpsertEnvVariables {
                env_name,
                variables,
            } => {
                let idx = if let Some(name) = env_name {
                    self.environments
                        .iter()
                        .position(|(_, e)| e.name.eq_ignore_ascii_case(name) || e.id == *name)
                        .ok_or_else(|| format!("Environment '{name}' not found"))?
                } else if let Some(active_id) = &self.active_environment_id {
                    self.environments
                        .iter()
                        .position(|(_, e)| &e.id == active_id)
                        .ok_or_else(|| "Active environment not found".to_string())?
                } else {
                    return Err("No active environment and no env_name provided".to_string());
                };
                let (path, env) = &mut self.environments[idx];
                for v in variables {
                    if let Some(existing) = env.variables.iter_mut().find(|ev| ev.key == v.key) {
                        existing.value = v.value.clone();
                        existing.is_secret = v.is_secret;
                        existing.enabled = v.enabled;
                    } else {
                        env.variables.push(VariableItem {
                            key: v.key.clone(),
                            value: v.value.clone(),
                            is_secret: v.is_secret,
                            enabled: v.enabled,
                        });
                    }
                }
                let ws_root = path
                    .parent()
                    .and_then(|p| p.parent())
                    .unwrap_or_else(|| std::path::Path::new("."));
                aura_sync::save_environment_to_dir(ws_root, env, None)
                    .map_err(|e| format!("Failed saving environment: {e}"))?;
                Ok(None)
            }
            AuraAgentAction::WriteEnvironmentToml { name, toml } => {
                let mut parsed: EnvironmentProfile = aura_sync::toml_to_environment(toml, None)
                    .map_err(|e| format!("Invalid environment TOML: {e}"))?;
                if parsed.name.trim().is_empty() {
                    parsed.name = name.clone();
                }
                let ws_root = self
                    .environments
                    .first()
                    .and_then(|(p, _)| p.parent().and_then(|d| d.parent()).map(PathBuf::from))
                    .or_else(|| {
                        self.workspace_store
                            .linked_collections
                            .first()
                            .map(|c| c.root_path.clone())
                    })
                    .or_else(|| self.workspace_store.workspace_root.clone())
                    .ok_or_else(|| "No workspace/collection open to save environment".to_string())?;
                let saved_path = aura_sync::save_environment_to_dir(&ws_root, &parsed, None)
                    .map_err(|e| format!("Failed saving environment TOML: {e}"))?;
                if let Some(pos) = self
                    .environments
                    .iter()
                    .position(|(_, e)| e.name.eq_ignore_ascii_case(&parsed.name))
                {
                    self.environments[pos] = (saved_path, parsed);
                } else {
                    self.active_environment_id = Some(parsed.id.clone());
                    self.environments.push((saved_path, parsed));
                }
                Ok(None)
            }
            AuraAgentAction::SetActiveEnvironment { name } => {
                let found_id = self
                    .environments
                    .iter()
                    .find(|(_, e)| e.name.eq_ignore_ascii_case(name) || e.id == *name)
                    .map(|(_, e)| e.id.clone())
                    .ok_or_else(|| format!("Environment '{name}' not found"))?;
                self.set_active_environment(Some(found_id));
                Ok(None)
            }
            AuraAgentAction::UpsertMockRule { rule } => {
                let target_idx = if let Some(pos) = self
                    .mock
                    .config
                    .routes
                    .iter()
                    .position(|r| r.name == rule.name)
                {
                    self.mock.config.routes[pos] = rule.clone();
                    pos
                } else {
                    self.mock.config.routes.push(rule.clone());
                    self.mock.config.routes.len() - 1
                };
                self.select_mock_rule(Some(target_idx));
                self.sync_mock_ui_to_toml();
                Ok(None)
            }
            AuraAgentAction::DeleteMockRule { name_or_index } => {
                if let Ok(idx) = name_or_index.parse::<usize>() {
                    if idx < self.mock.config.routes.len() {
                        self.mock.config.routes.remove(idx);
                    } else {
                        return Err(format!("Mock rule index {idx} out of range"));
                    }
                } else {
                    let before = self.mock.config.routes.len();
                    self.mock.config.routes.retain(|r| r.name != *name_or_index);
                    if self.mock.config.routes.len() == before {
                        return Err(format!("Mock rule '{name_or_index}' not found"));
                    }
                }
                let next_idx = if self.mock.config.routes.is_empty() {
                    None
                } else {
                    Some(
                        self.mock
                            .selected_rule_idx
                            .unwrap_or(0)
                            .min(self.mock.config.routes.len() - 1),
                    )
                };
                self.select_mock_rule(next_idx);
                self.sync_mock_ui_to_toml();
                Ok(None)
            }
            AuraAgentAction::WriteMockToml { profile, toml } => {
                let parsed = MockServerConfigFile::from_toml_str(toml)
                    .map_err(|e| format!("Invalid mock TOML: {e}"))?;
                self.mock.config = parsed;
                self.mock.toml_text = toml.clone();
                self.mock.toml_error = None;
                if let Some(prof_name) = profile {
                    self.mock.active_profile = prof_name.clone();
                    if !self.mock.available_profiles.contains(prof_name) {
                        self.mock.available_profiles.push(prof_name.clone());
                    }
                }
                let next_idx = if self.mock.config.routes.is_empty() {
                    None
                } else {
                    Some(
                        self.mock
                            .selected_rule_idx
                            .unwrap_or(0)
                            .min(self.mock.config.routes.len() - 1),
                    )
                };
                self.select_mock_rule(next_idx);
                if let Some(col) = self.workspace_store.linked_collections.first() {
                    let mocks_dir = col.root_path.join("mocks");
                    std::fs::create_dir_all(&mocks_dir)
                        .map_err(|e| format!("Failed creating mocks dir: {e}"))?;
                    let file_path = mocks_dir.join(format!("{}.toml", self.mock.active_profile));
                    std::fs::write(&file_path, toml)
                        .map_err(|e| format!("Failed writing mock TOML: {e}"))?;
                }
                Ok(None)
            }
            AuraAgentAction::ImportContent {
                format,
                content,
                collection_name,
            } => {
                match format.to_ascii_lowercase().as_str() {
                    "curl" => {
                        let req = aura_sync::importers::parse_curl_command(content)
                            .map_err(|e| format!("cURL import failed: {e}"))?;
                        self.open_request(req);
                    }
                    "openapi" => {
                        let mut col = aura_sync::importers::import_openapi(content)
                            .map_err(|e| format!("OpenAPI import failed: {e}"))?;
                        if let Some(n) = collection_name {
                            col.name = n.clone();
                        }
                        for req in col.requests {
                            self.open_request(req);
                        }
                    }
                    "postman" => {
                        let mut col = aura_sync::importers::import_postman_collection(content)
                            .map_err(|e| format!("Postman import failed: {e}"))?;
                        if let Some(n) = collection_name {
                            col.name = n.clone();
                        }
                        for req in col.requests {
                            self.open_request(req);
                        }
                    }
                    "insomnia" => {
                        let mut col = aura_sync::importers::import_insomnia(content)
                            .map_err(|e| format!("Insomnia import failed: {e}"))?;
                        if let Some(n) = collection_name {
                            col.name = n.clone();
                        }
                        for req in col.requests {
                            self.open_request(req);
                        }
                    }
                    other => return Err(format!("Unsupported import format: {other}")),
                }
                Ok(None)
            }
            AuraAgentAction::SetCookie {
                domain,
                name,
                value,
                path,
            } => {
                let entry = aura_core::cookies::CookieEntry {
                    domain: domain.clone(),
                    path: path.clone().unwrap_or_else(|| "/".to_string()),
                    name: name.clone(),
                    value: value.clone(),
                    expires: None,
                    max_age: None,
                    http_only: false,
                    secure: false,
                    same_site: None,
                    host_only: false,
                    expires_at: None,
                };
                self.cookie_jar.set_cookie(entry, chrono::Utc::now());
                Ok(None)
            }
            AuraAgentAction::ClearCookies { domain } => {
                if let Some(d) = domain {
                    self.cookie_jar.clear_domain(d);
                } else {
                    self.cookie_jar.clear_all();
                }
                Ok(None)
            }
            AuraAgentAction::StartMockServer { .. } => {
                Ok(Some("__ai_start_mock_server__".to_string()))
            }
            AuraAgentAction::StopMockServer => Ok(Some("__ai_stop_mock_server__".to_string())),
            AuraAgentAction::GitCommit { .. } => Ok(Some("__ai_git_commit__".to_string())),
            AuraAgentAction::RunCommand { command_id, .. } => Ok(Some(command_id.clone())),
        }
    }

    fn resolve_ai_target_path(&self, raw_path: &str) -> Result<PathBuf, String> {
        let p = PathBuf::from(raw_path);
        if p.is_absolute() {
            let in_ws = self
                .workspace_store
                .workspace_root
                .as_ref()
                .is_some_and(|r| p.starts_with(r));
            let in_col = self
                .workspace_store
                .linked_collections
                .iter()
                .any(|c| p.starts_with(&c.root_path));
            if in_ws || in_col {
                return Ok(p);
            }
            return Err("Path must be inside an open workspace or collection".to_string());
        }
        if let Some(col) = self.workspace_store.linked_collections.first() {
            return Ok(col.root_path.join(p));
        }
        if let Some(ws) = &self.workspace_store.workspace_root {
            return Ok(ws.join(p));
        }
        Err("No open workspace or collection to resolve relative path".to_string())
    }
}

fn body_to_option_string(body: &BodyType) -> Option<String> {
    match body {
        BodyType::None => None,
        BodyType::Json(s) | BodyType::Xml(s) | BodyType::Text(s) => Some(s.clone()),
        BodyType::Raw { content, .. } => Some(content.clone()),
        BodyType::GraphQL { query, variables } => {
            Some(format!("{query}\n\n# Variables:\n{variables}"))
        }
        _ => Some(format!("{body:?}")),
    }
}

fn make_body_type(content: String, content_type: Option<&str>) -> BodyType {
    match content_type.map(|s| s.to_ascii_lowercase()) {
        Some(ct) if ct.contains("xml") => BodyType::Xml(content),
        Some(ct) if ct.contains("text") => BodyType::Text(content),
        Some(ct) if ct.contains("graphql") => BodyType::GraphQL {
            query: content,
            variables: String::new(),
        },
        _ => BodyType::Json(content),
    }
}

fn parse_http_method(s: &str) -> HttpMethod {
    match s.trim().to_ascii_uppercase().as_str() {
        "POST" => HttpMethod::POST,
        "PUT" => HttpMethod::PUT,
        "PATCH" => HttpMethod::PATCH,
        "DELETE" => HttpMethod::DELETE,
        "HEAD" => HttpMethod::HEAD,
        "OPTIONS" => HttpMethod::OPTIONS,
        _ => HttpMethod::GET,
    }
}
