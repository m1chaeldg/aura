//! Network UI state actions: Cookie Jar management, global & per-request HTTP/SOCKS proxy,
//! MITM Capture Proxy / Interceptor management, and Code Snippet generation.

use super::security_actions::FieldOp;
use super::AuraAppState;
use crate::preferences::AuraPreferences;
use crate::stores::WorkspaceTab;
use aura_core::codegen::{generate_snippet, CodegenLanguage};
use aura_core::cookies::CookieEntry;
use aura_core::interceptor::InterceptorRule;
use aura_core::model::{ProxyConfig, ProxyProtocol};
use chrono::Utc;
use std::collections::HashMap;

impl AuraAppState {
    pub fn persist_network_preferences(&self) {
        let mut prefs = AuraPreferences::load();
        prefs.global_proxy = self.global_proxy.clone();
        prefs.cookie_jar = self.cookie_jar.clone();
        let _ = prefs.save();
    }

    // --- Cookie Jar Manager ---

    pub fn ingest_captured_cookies(&mut self, cookies: Vec<CookieEntry>) {
        if cookies.is_empty() {
            return;
        }
        let now = Utc::now();
        for c in cookies {
            self.cookie_jar.set_cookie(c, now);
        }
        self.persist_network_preferences();
    }

    pub fn save_draft_cookie(&mut self) -> Result<(), String> {
        let domain = self
            .draft_cookie_domain
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase();
        let name = self.draft_cookie_name.trim().to_string();
        let path = if self.draft_cookie_path.trim().is_empty() {
            "/".to_string()
        } else {
            self.draft_cookie_path.trim().to_string()
        };
        if domain.is_empty() || name.is_empty() {
            return Err("Cookie domain and name are required".to_string());
        }
        let entry = CookieEntry {
            name,
            value: self.draft_cookie_value.clone(),
            domain,
            path,
            expires: None,
            max_age: None,
            secure: self.draft_cookie_secure,
            http_only: false,
            same_site: Some("Lax".to_string()),
            host_only: true,
            expires_at: None,
        };
        self.cookie_jar.set_cookie(entry, Utc::now());
        self.draft_cookie_name.clear();
        self.draft_cookie_value.clear();
        self.persist_network_preferences();
        Ok(())
    }

    pub fn remove_cookie_entry(&mut self, domain: &str, path: &str, name: &str) {
        self.cookie_jar.remove_cookie(domain, path, name);
        self.persist_network_preferences();
    }

    pub fn clear_filtered_cookies(&mut self) {
        let filter = self.cookie_domain_filter.trim().to_string();
        if filter.is_empty() {
            self.cookie_jar.clear_all();
        } else {
            self.cookie_jar.clear_domain(&filter);
        }
        self.persist_network_preferences();
    }

    // --- Proxy Configuration ---

    pub fn refresh_detected_system_proxy(&mut self) {
        self.detected_system_proxy = Some(aura_engine::proxy::detect_system_proxy());
    }

    pub fn set_global_proxy_mode(&mut self, mode: aura_core::model::ProxyMode) {
        self.global_proxy.mode = mode;
        if matches!(mode, aura_core::model::ProxyMode::Custom)
            && !self.global_proxy.enabled
            && self.global_proxy.host.trim().is_empty()
            && self.global_proxy.http_proxy.trim().is_empty()
            && self.global_proxy.https_proxy.trim().is_empty()
        {
            self.global_proxy.enabled = true;
        }
        if matches!(mode, aura_core::model::ProxyMode::Automatic) {
            self.refresh_detected_system_proxy();
        }
        self.persist_network_preferences();
    }

    pub fn set_global_proxy_host(&mut self, host: String) {
        self.global_proxy.host = host;
        if !self.proxy_per_protocol {
            self.global_proxy.http_proxy.clear();
            self.global_proxy.https_proxy.clear();
        }
        self.persist_network_preferences();
    }

    pub fn set_global_proxy_port(&mut self, raw: String) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            self.proxy_port_error = None;
            self.global_proxy.port = match self.global_proxy.protocol {
                ProxyProtocol::Http => 8080,
                ProxyProtocol::Https => 8443,
                ProxyProtocol::Socks5 | ProxyProtocol::Socks5h => 1080,
            };
        } else {
            match trimmed.parse::<u16>() {
                Ok(p) if p > 0 => {
                    self.proxy_port_error = None;
                    self.global_proxy.port = p;
                }
                _ => {
                    self.proxy_port_error = Some("Port must be between 1 and 65535".to_string());
                }
            }
        }
        if !self.proxy_per_protocol {
            self.global_proxy.http_proxy.clear();
            self.global_proxy.https_proxy.clear();
        }
        self.persist_network_preferences();
    }

    pub fn toggle_global_proxy_per_protocol(&mut self) {
        self.proxy_per_protocol = !self.proxy_per_protocol;
        if self.proxy_per_protocol {
            if self.global_proxy.http_proxy.trim().is_empty()
                && self.global_proxy.https_proxy.trim().is_empty()
                && !self.global_proxy.host.trim().is_empty()
            {
                let url = format!(
                    "{}://{}:{}",
                    self.global_proxy.protocol.scheme(),
                    self.global_proxy.host.trim(),
                    self.global_proxy.port
                );
                self.global_proxy.http_proxy = url.clone();
                self.global_proxy.https_proxy = url;
            }
        } else {
            if self.global_proxy.host.trim().is_empty() {
                let candidate = if !self.global_proxy.https_proxy.trim().is_empty() {
                    self.global_proxy.https_proxy.trim()
                } else {
                    self.global_proxy.http_proxy.trim()
                };
                if let Ok((proto, host, port)) = ProxyConfig::parse_proxy_url(candidate) {
                    self.global_proxy.protocol = proto;
                    self.global_proxy.host = host;
                    self.global_proxy.port = port;
                }
            }
            self.global_proxy.http_proxy.clear();
            self.global_proxy.https_proxy.clear();
            self.proxy_http_url_error = None;
            self.proxy_https_url_error = None;
        }
        self.persist_network_preferences();
    }

    pub fn set_global_proxy_http_url(&mut self, raw: String) {
        let trimmed = raw.trim();
        self.proxy_http_url_error = if trimmed.is_empty() {
            None
        } else {
            ProxyConfig::parse_proxy_url(trimmed).err()
        };
        self.global_proxy.http_proxy = raw;
        self.persist_network_preferences();
    }

    pub fn set_global_proxy_https_url(&mut self, raw: String) {
        let trimmed = raw.trim();
        self.proxy_https_url_error = if trimmed.is_empty() {
            None
        } else {
            ProxyConfig::parse_proxy_url(trimmed).err()
        };
        self.global_proxy.https_proxy = raw;
        self.persist_network_preferences();
    }

    pub fn toggle_global_proxy_enabled(&mut self) {
        self.global_proxy.enabled = !self.global_proxy.enabled;
        self.persist_network_preferences();
    }

    pub fn set_global_proxy_protocol(&mut self, proto: ProxyProtocol) {
        self.global_proxy.protocol = proto;
        self.persist_network_preferences();
    }

    pub fn toggle_global_proxy_auth(&mut self) {
        self.global_proxy.auth_enabled = !self.global_proxy.auth_enabled;
        self.persist_network_preferences();
    }

    pub fn set_global_proxy_bypass_csv(&mut self, csv: &str) {
        self.set_global_proxy_bypass_rules(csv);
    }

    pub fn set_global_proxy_bypass_rules(&mut self, raw: &str) {
        self.global_proxy.bypass_list = raw
            .split(|c| c == '\n' || c == ',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        self.persist_network_preferences();
    }

    pub fn toggle_request_proxy_enabled(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let proxy = tab
                .request
                .settings
                .proxy
                .get_or_insert_with(ProxyConfig::default);
            proxy.enabled = !proxy.enabled;
            tab.mark_dirty(true);
        }
    }

    pub fn set_request_proxy_protocol(&mut self, proto: ProxyProtocol) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let proxy = tab
                .request
                .settings
                .proxy
                .get_or_insert_with(ProxyConfig::default);
            proxy.protocol = proto;
            tab.mark_dirty(true);
        }
    }

    pub fn toggle_request_proxy_auth(&mut self) {
        if let Some(tab) = self.tabs.get_mut(self.active_tab_index) {
            let proxy = tab
                .request
                .settings
                .proxy
                .get_or_insert_with(ProxyConfig::default);
            proxy.auth_enabled = !proxy.auth_enabled;
            tab.mark_dirty(true);
        }
    }

    // --- Network Interceptor / Capture Proxy ---

    pub fn add_interceptor_rule_from_draft(&mut self) -> Result<(), String> {
        let m = self.draft_rule_match.trim().to_string();
        if m.is_empty() {
            return Err("URL match pattern is required".to_string());
        }
        let target = if self.draft_rule_target.trim().is_empty() {
            None
        } else {
            Some(self.draft_rule_target.trim().to_string())
        };
        self.interceptor_manager.add_rule(InterceptorRule {
            match_url_pattern: m,
            rewrite_url_target: target,
            override_headers: HashMap::new(),
        });
        self.draft_rule_match.clear();
        self.draft_rule_target.clear();
        Ok(())
    }

    pub fn open_captured_transaction_in_tab(&mut self, idx: usize) {
        let captures = self.interceptor_manager.list_captures();
        let Some(tx) = captures.get(idx) else {
            return;
        };
        let req = tx.to_aura_request();
        for tab in &mut self.tabs {
            tab.is_active = false;
        }
        self.tabs.push(WorkspaceTab::new(req));
        self.active_tab_index = self.tabs.len() - 1;
        self.is_interceptor_modal_open = false;
        self.status_message = Some(format!("Opened captured request: {}", tx.url));
    }

    // --- Code Snippet Generator ---

    pub fn active_code_snippet(&self) -> String {
        let Some(tab) = self.active_tab() else {
            return "// No active request".to_string();
        };
        let ctx = if self.codegen_resolve_vars {
            Some(self.active_template_context())
        } else {
            None
        };
        let resolved_req =
            self.resolved_request_for_execution(&tab.request, tab.file_path.as_deref());
        generate_snippet(&resolved_req, ctx.as_ref(), self.codegen_language)
    }

    pub fn set_codegen_language(&mut self, lang: CodegenLanguage) {
        self.codegen_language = lang;
    }

    // --- Mock Server Actions (Per-Collection .toml + When/Then + Two-Way Sync) ---

    pub fn mock_dir_for_active_collection(&self) -> std::path::PathBuf {
        self.workspace_store
            .active_collection()
            .map(|c| c.root_path.clone())
            .unwrap_or_else(|| self.git_workspace_dir())
            .join("mocks")
    }

    pub fn open_mock_workspace(&mut self) {
        self.open_or_focus_mock_server_tab();
        self.refresh_mock_profiles();
        if self.mock.config.routes.is_empty() {
            let profile = self.mock.active_profile.clone();
            let path = self.mock_dir_for_active_collection().join(format!("{profile}.toml"));
            if path.exists() {
                self.load_mock_profile(&profile);
                return;
            }
        }
        self.sync_mock_ui_to_toml_without_save();
        if self.mock.selected_rule_idx.is_none() && !self.mock.config.routes.is_empty() {
            self.select_mock_rule(Some(0));
        }
    }

    pub fn refresh_mock_profiles(&mut self) {
        let dir = self.mock_dir_for_active_collection();
        let mut profiles = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("toml") {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        profiles.push(stem.to_string());
                    }
                }
            }
        }
        profiles.sort();
        if profiles.is_empty() {
            profiles.push(self.mock.active_profile.clone());
        }
        self.mock.available_profiles = profiles;
    }

    pub fn load_mock_profile(&mut self, name: &str) {
        let clean = name.trim();
        if clean.is_empty() {
            return;
        }
        let path = self.mock_dir_for_active_collection().join(format!("{clean}.toml"));
        self.mock.active_profile = clean.to_string();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            match aura_core::mock::MockServerConfigFile::from_toml_str(&raw) {
                Ok(cfg) => {
                    self.mock.host_port = format!("{}:{}", cfg.host, cfg.port);
                    if let aura_core::mock::MockUnmatchedPolicy::ProxyPassthrough {
                        target_base_url,
                    } = &cfg.unmatched
                    {
                        self.mock.passthrough_url = target_base_url.clone();
                    }
                    self.mock.config = cfg;
                    self.mock.toml_text = raw;
                    self.mock.toml_error = None;
                    let first = (!self.mock.config.routes.is_empty()).then_some(0);
                    self.select_mock_rule(first);
                    self.push_mock_config_to_running_server();
                    self.status_message = Some(format!("Loaded mock profile '{clean}.toml'"));
                }
                Err(e) => {
                    self.mock.toml_text = raw;
                    self.mock.toml_error = Some(e.to_string());
                }
            }
        } else {
            self.mock.config = aura_core::mock::MockServerConfigFile::default();
            self.select_mock_rule(None);
            self.sync_mock_ui_to_toml_without_save();
        }
        self.refresh_mock_profiles();
    }

    pub fn create_mock_profile(&mut self, name: &str) {
        let clean = name
            .trim()
            .trim_end_matches(".toml")
            .replace(['/', '\\', ' '], "-");
        if clean.is_empty() {
            return;
        }
        self.mock.active_profile = clean.clone();
        self.mock.new_profile_name.clear();
        self.save_current_mock_profile();
        self.refresh_mock_profiles();
        self.status_message = Some(format!("Saved mock profile '{clean}.toml'"));
    }

    pub fn save_current_mock_profile(&self) {
        let dir = self.mock_dir_for_active_collection();
        let path = dir.join(format!("{}.toml", self.mock.active_profile));
        let content = self.mock.toml_text.clone();
        std::thread::spawn(move || {
            if std::fs::create_dir_all(&dir).is_ok() {
                let _ = std::fs::write(&path, content);
            }
        });
    }

    fn push_mock_config_to_running_server(&self) {
        if let Some(handle) = &self.mock.server_handle {
            let _ = handle.replace_config(&self.mock.config);
        }
    }

    pub fn sync_mock_ui_to_toml_without_save(&mut self) {
        if let Ok(toml_str) = self.mock.config.to_toml_pretty() {
            self.mock.toml_text = toml_str;
            self.mock.toml_error = None;
        }
        self.push_mock_config_to_running_server();
    }

    pub fn sync_mock_ui_to_toml(&mut self) {
        self.sync_mock_ui_to_toml_without_save();
        self.save_current_mock_profile();
    }

    pub fn sync_mock_toml_to_ui(&mut self, raw: String) {
        self.mock.toml_text = raw.clone();
        match aura_core::mock::MockServerConfigFile::from_toml_str(&raw) {
            Ok(cfg) => {
                self.mock.config = cfg;
                self.mock.toml_error = None;
                let idx = self
                    .mock
                    .selected_rule_idx
                    .filter(|&i| i < self.mock.config.routes.len())
                    .or_else(|| (!self.mock.config.routes.is_empty()).then_some(0));
                self.select_mock_rule(idx);
                self.push_mock_config_to_running_server();
                self.save_current_mock_profile();
            }
            Err(e) => {
                self.mock.toml_error = Some(e.to_string());
            }
        }
    }

    pub fn format_mock_toml(&mut self) {
        if let Ok(cfg) = aura_core::mock::MockServerConfigFile::from_toml_str(&self.mock.toml_text)
        {
            self.mock.config = cfg;
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn revert_mock_toml(&mut self) {
        let profile = self.mock.active_profile.clone();
        self.load_mock_profile(&profile);
    }

    pub fn select_mock_rule(&mut self, idx: Option<usize>) {
        let valid = idx.filter(|&i| i < self.mock.config.routes.len());
        self.mock.selected_rule_idx = valid;
        self.mock.open_dropdown = None;
        if let Some(i) = valid {
            let r = &self.mock.config.routes[i];
            self.mock.rule_name = r.name.clone();
            self.mock.rule_methods = if r.rule.methods.is_empty() {
                "*".to_string()
            } else {
                r.rule.methods.join(", ")
            };
            self.mock.rule_path = r.rule.path.display_value().to_string();
            self.mock.rule_status = r.response.status.to_string();
            self.mock.rule_delay_ms = r
                .response
                .delay_ms
                .map(|d| d.to_string())
                .unwrap_or_default();
            self.mock.rule_body = if r.response.mode == aura_core::mock::MockResponseMode::Script
            {
                r.response.script.clone()
            } else {
                r.response.body.clone()
            };
            self.mock.rule_file_path = r.response.file_path.clone().unwrap_or_default();
            let ds_name = r.response.dataset_name.clone().unwrap_or_default();
            self.mock.rule_dataset_name = ds_name.clone();
            if let Some(ds) = self.mock.config.datasets.iter().find(|d| d.name == ds_name) {
                match &ds.source {
                    aura_core::mock::MockDatasetSource::File { path, id_field, .. } => {
                        self.mock.draft_dataset_path = path.clone();
                        self.mock.rule_dataset_id_field = id_field.clone();
                    }
                    aura_core::mock::MockDatasetSource::InlineJson { id_field, .. } => {
                        self.mock.draft_dataset_path.clear();
                        self.mock.rule_dataset_id_field = id_field.clone();
                    }
                }
            } else {
                self.mock.draft_dataset_path.clear();
                self.mock.rule_dataset_id_field = "id".to_string();
            }
        } else {
            self.mock.rule_name.clear();
            self.mock.rule_methods.clear();
            self.mock.rule_path.clear();
            self.mock.rule_status.clear();
            self.mock.rule_delay_ms.clear();
            self.mock.rule_body.clear();
            self.mock.rule_file_path.clear();
            self.mock.rule_dataset_name.clear();
            self.mock.draft_dataset_path.clear();
            self.mock.rule_dataset_id_field = "id".to_string();
        }
    }

    pub fn add_new_mock_rule(&mut self) {
        use aura_core::mock::{
            ConditionCombinator, MockConditionGroup, MockResponseMode, MockRouteRule,
        };
        let mut rule = MockRouteRule::simple(
            "GET",
            "/api/example/:id",
            200,
            r#"{"id":"{{req.params.id}}","uuid":"{{$uuid}}"}"#,
        );
        rule.name = format!("Rule {}", self.mock.config.routes.len() + 1);
        rule.response.mode = MockResponseMode::Template;
        rule.response
            .headers
            .insert("Content-Type".to_string(), "application/json".to_string());
        rule.rule.when = Some(MockConditionGroup {
            combinator: ConditionCombinator::All,
            negate: false,
            conditions: Vec::new(),
        });
        self.mock.config.routes.push(rule);
        let new_idx = self.mock.config.routes.len() - 1;
        self.select_mock_rule(Some(new_idx));
        self.sync_mock_ui_to_toml();
    }

    pub fn add_sample_mock_rule(&mut self, rule: aura_core::mock::MockRouteRule) {
        self.mock.config.routes.push(rule);
        let new_idx = self.mock.config.routes.len() - 1;
        self.select_mock_rule(Some(new_idx));
        self.sync_mock_ui_to_toml();
    }

    fn ensure_mock_dataset(&mut self, dataset: aura_core::mock::MockDatasetConfig) {
        if self
            .mock
            .config
            .datasets
            .iter()
            .all(|d| d.name != dataset.name)
        {
            self.mock.config.datasets.push(dataset);
        }
    }

    pub fn sample_products_csv_path(&self) -> std::path::PathBuf {
        self.mock_dir_for_active_collection()
            .join("sample-products.csv")
    }

    pub fn sample_avatar_png_path(&self) -> std::path::PathBuf {
        self.mock_dir_for_active_collection()
            .join("sample-avatar.png")
    }

    pub fn insert_mock_sample(&mut self, kind: super::MockSampleKind) {
        use aura_core::mock::{MockDatasetConfig, MockRouteRule};
        use super::MockSampleKind;

        let csv_path = self.sample_products_csv_path().to_string_lossy().to_string();
        let png_path = self.sample_avatar_png_path().to_string_lossy().to_string();

        let first_new_idx = self.mock.config.routes.len();
        match kind {
            MockSampleKind::Template => {
                self.mock.config.routes.push(MockRouteRule::sample_template());
            }
            MockSampleKind::Faker => {
                self.mock.config.routes.push(MockRouteRule::sample_faker());
            }
            MockSampleKind::DatasetCrud => {
                self.ensure_mock_dataset(MockDatasetConfig::sample_users_inline());
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_dataset_crud_collection());
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_dataset_crud_item());
            }
            MockSampleKind::DatasetCsv => {
                self.ensure_mock_dataset(MockDatasetConfig::sample_products_file(csv_path));
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_dataset_file_round_robin());
            }
            MockSampleKind::ScriptLogic => {
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_script_logic());
            }
            MockSampleKind::BinaryFile => {
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_binary_file(png_path));
            }
            MockSampleKind::PostmanEcho => {
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_postman_echo());
            }
            MockSampleKind::StandardEcho => {
                self.mock
                    .config
                    .routes
                    .push(MockRouteRule::sample_standard_echo());
            }
            MockSampleKind::AllExamples => {
                self.ensure_mock_dataset(MockDatasetConfig::sample_users_inline());
                self.ensure_mock_dataset(MockDatasetConfig::sample_products_file(csv_path));
                self.mock.config.routes.extend([
                    MockRouteRule::sample_template(),
                    MockRouteRule::sample_faker(),
                    MockRouteRule::sample_dataset_crud_collection(),
                    MockRouteRule::sample_dataset_crud_item(),
                    MockRouteRule::sample_dataset_file_round_robin(),
                    MockRouteRule::sample_script_logic(),
                    MockRouteRule::sample_binary_file(png_path),
                ]);
            }
        }

        if first_new_idx < self.mock.config.routes.len() {
            self.select_mock_rule(Some(first_new_idx));
        }
        self.mock.open_dropdown = None;
        self.sync_mock_ui_to_toml();
    }

    pub fn duplicate_mock_rule(&mut self, idx: usize) {
        if let Some(orig) = self.mock.config.routes.get(idx).cloned() {
            let mut copy = orig;
            copy.id = uuid::Uuid::new_v4().to_string();
            copy.name = format!("{} (Copy)", copy.name);
            let insert_at = (idx + 1).min(self.mock.config.routes.len());
            self.mock.config.routes.insert(insert_at, copy);
            self.select_mock_rule(Some(insert_at));
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn move_mock_rule(&mut self, idx: usize, delta: isize) {
        let len = self.mock.config.routes.len();
        if idx >= len {
            return;
        }
        let target = idx as isize + delta;
        if target < 0 || target >= len as isize {
            return;
        }
        let target_idx = target as usize;
        self.mock.config.routes.swap(idx, target_idx);
        if self.mock.selected_rule_idx == Some(idx) {
            self.mock.selected_rule_idx = Some(target_idx);
        } else if self.mock.selected_rule_idx == Some(target_idx) {
            self.mock.selected_rule_idx = Some(idx);
        }
        self.sync_mock_ui_to_toml();
    }

    pub fn remove_mock_route(&mut self, idx: usize) {
        if idx < self.mock.config.routes.len() {
            self.mock.config.routes.remove(idx);
            let next = if self.mock.config.routes.is_empty() {
                None
            } else {
                Some(idx.min(self.mock.config.routes.len() - 1))
            };
            self.select_mock_rule(next);
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn toggle_mock_route(&mut self, idx: usize) {
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            r.enabled = !r.enabled;
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn toggle_mock_rule_stop_processing(&mut self, idx: usize) {
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            r.stop_processing = !r.stop_processing;
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn toggle_mock_dropdown(&mut self, kind: super::domain_states::MockDropdownKind) {
        if self.mock.open_dropdown == Some(kind) {
            self.mock.open_dropdown = None;
        } else {
            self.mock.open_dropdown = Some(kind);
        }
    }

    pub fn close_mock_dropdown(&mut self) {
        self.mock.open_dropdown = None;
    }

    pub fn toggle_mock_rule_method(&mut self, idx: usize, method: &str) {
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let upper = method.to_uppercase();
            if upper == "*" {
                r.rule.methods.clear();
            } else {
                r.rule.methods.retain(|m| m != "*");
                if let Some(pos) = r.rule.methods.iter().position(|m| m.eq_ignore_ascii_case(&upper)) {
                    r.rule.methods.remove(pos);
                } else {
                    r.rule.methods.push(upper);
                }
            }
            self.mock.rule_methods = if r.rule.methods.is_empty() {
                "*".to_string()
            } else {
                r.rule.methods.join(", ")
            };
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn set_mock_rule_path_type(&mut self, idx: usize, kind: &str) {
        use aura_core::mock::MockPathMatcher;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let cur = r.rule.path.display_value().to_string();
            r.rule.path = match kind {
                "pattern" => MockPathMatcher::Pattern(cur),
                "regex" => MockPathMatcher::Regex(cur),
                _ => MockPathMatcher::Exact(cur),
            };
            self.mock.open_dropdown = None;
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn set_mock_rule_response_mode(
        &mut self,
        idx: usize,
        mode: aura_core::mock::MockResponseMode,
    ) {
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            r.response.mode = mode;
            self.select_mock_rule(Some(idx));
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn set_mock_rule_file_path(&mut self, idx: usize, path: String) {
        self.mock.rule_file_path = path.clone();
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let trimmed = path.trim().to_string();
            r.response.file_path = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
            self.sync_mock_ui_to_toml();
        }
    }

    fn ensure_mock_route_dataset_name(&mut self, idx: usize) -> Option<String> {
        let route = self.mock.config.routes.get_mut(idx)?;
        let existing = route
            .response
            .dataset_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        if let Some(name) = existing {
            self.mock.rule_dataset_name = name.clone();
            return Some(name);
        }
        let fallback = format!("dataset_{}", idx + 1);
        route.response.dataset_name = Some(fallback.clone());
        self.mock.rule_dataset_name = fallback.clone();
        Some(fallback)
    }

    pub fn set_mock_rule_dataset_name(&mut self, idx: usize, name: String) {
        self.mock.rule_dataset_name = name.clone();
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let trimmed = name.trim().to_string();
            r.response.dataset_name = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            };
            self.select_mock_rule(Some(idx));
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn insert_mock_body_snippet(&mut self, idx: usize, snippet: &str) {
        if self.mock.rule_body.is_empty() {
            self.mock.rule_body = snippet.to_string();
        } else {
            if !self.mock.rule_body.ends_with('\n') && !self.mock.rule_body.ends_with(' ') {
                self.mock.rule_body.push(' ');
            }
            self.mock.rule_body.push_str(snippet);
        }
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if r.response.mode == aura_core::mock::MockResponseMode::Script {
                r.response.script = self.mock.rule_body.clone();
            } else {
                r.response.body = self.mock.rule_body.clone();
            }
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn replace_mock_body(&mut self, idx: usize, body: String) {
        self.mock.rule_body = body.clone();
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if r.response.mode == aura_core::mock::MockResponseMode::Script {
                r.response.script = body;
            } else {
                r.response.body = body;
            }
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn set_mock_rule_dataset_file_path(&mut self, idx: usize, path: String) {
        use aura_core::mock::{MockDatasetConfig, MockDatasetSource};
        self.mock.draft_dataset_path = path.clone();
        let Some(ds_name) = self.ensure_mock_route_dataset_name(idx) else {
            return;
        };
        let id_field = if self.mock.rule_dataset_id_field.trim().is_empty() {
            "id".to_string()
        } else {
            self.mock.rule_dataset_id_field.trim().to_string()
        };
        if let Some(ds) = self.mock.config.datasets.iter_mut().find(|d| d.name == ds_name) {
            let stateful = match &ds.source {
                MockDatasetSource::File { stateful_crud, .. }
                | MockDatasetSource::InlineJson { stateful_crud, .. } => *stateful_crud,
            };
            ds.source = MockDatasetSource::File {
                path,
                stateful_crud: stateful,
                id_field,
            };
        } else {
            self.mock.config.datasets.push(MockDatasetConfig {
                name: ds_name,
                source: MockDatasetSource::File {
                    path,
                    stateful_crud: true,
                    id_field,
                },
            });
        }
        self.sync_mock_ui_to_toml();
    }

    pub fn toggle_mock_dataset_stateful_crud(&mut self, idx: usize) {
        use aura_core::mock::{MockDatasetConfig, MockDatasetSource};
        let Some(ds_name) = self.ensure_mock_route_dataset_name(idx) else {
            return;
        };
        if let Some(ds) = self.mock.config.datasets.iter_mut().find(|d| d.name == ds_name) {
            match &mut ds.source {
                MockDatasetSource::File { stateful_crud, .. }
                | MockDatasetSource::InlineJson { stateful_crud, .. } => {
                    *stateful_crud = !*stateful_crud;
                }
            }
        } else {
            let id_field = if self.mock.rule_dataset_id_field.trim().is_empty() {
                "id".to_string()
            } else {
                self.mock.rule_dataset_id_field.trim().to_string()
            };
            self.mock.config.datasets.push(MockDatasetConfig {
                name: ds_name,
                source: MockDatasetSource::File {
                    path: self.mock.draft_dataset_path.clone(),
                    stateful_crud: true,
                    id_field,
                },
            });
        }
        self.sync_mock_ui_to_toml();
    }

    pub fn set_mock_dataset_id_field(&mut self, idx: usize, id_field: String) {
        use aura_core::mock::MockDatasetSource;
        self.mock.rule_dataset_id_field = id_field.clone();
        let trimmed = id_field.trim();
        let effective = if trimmed.is_empty() { "id" } else { trimmed }.to_string();
        if let Some(ds_name) = self
            .mock
            .config
            .routes
            .get(idx)
            .and_then(|r| r.response.dataset_name.clone())
        {
            if let Some(ds) = self.mock.config.datasets.iter_mut().find(|d| d.name == ds_name) {
                match &mut ds.source {
                    MockDatasetSource::File { id_field, .. }
                    | MockDatasetSource::InlineJson { id_field, .. } => {
                        *id_field = effective;
                    }
                }
                self.sync_mock_ui_to_toml();
            }
        }
    }

    pub fn set_mock_when_combinator(
        &mut self,
        idx: usize,
        combinator: aura_core::mock::ConditionCombinator,
    ) {
        use aura_core::mock::MockConditionGroup;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let when = r.rule.when.get_or_insert_with(MockConditionGroup::default);
            when.combinator = combinator;
            self.mock.open_dropdown = None;
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn set_mock_condition_target(
        &mut self,
        idx: usize,
        cond_idx: usize,
        target: aura_core::mock::ConditionTarget,
    ) {
        use aura_core::mock::MockConditionNode;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if let Some(when) = &mut r.rule.when {
                if let Some(MockConditionNode::Leaf(cond)) = when.conditions.get_mut(cond_idx) {
                    cond.target = target;
                    self.mock.open_dropdown = None;
                    self.sync_mock_ui_to_toml();
                }
            }
        }
    }

    pub fn set_mock_condition_operator(
        &mut self,
        idx: usize,
        cond_idx: usize,
        operator: aura_core::mock::MatchOperator,
    ) {
        use aura_core::mock::MockConditionNode;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if let Some(when) = &mut r.rule.when {
                if let Some(MockConditionNode::Leaf(cond)) = when.conditions.get_mut(cond_idx) {
                    cond.operator = operator;
                    self.mock.open_dropdown = None;
                    self.sync_mock_ui_to_toml();
                }
            }
        }
    }

    pub fn cycle_mock_rule_path_type(&mut self, idx: usize) {
        use aura_core::mock::MockPathMatcher;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let cur = r.rule.path.display_value().to_string();
            r.rule.path = match &r.rule.path {
                MockPathMatcher::Exact(_) => MockPathMatcher::Pattern(cur),
                MockPathMatcher::Pattern(_) => MockPathMatcher::Regex(cur),
                MockPathMatcher::Regex(_) => MockPathMatcher::Exact(cur),
            };
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn cycle_mock_rule_response_mode(&mut self, idx: usize) {
        use aura_core::mock::MockResponseMode;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            r.response.mode = match r.response.mode {
                MockResponseMode::Static => MockResponseMode::Template,
                MockResponseMode::Template => MockResponseMode::Dataset,
                MockResponseMode::Dataset => MockResponseMode::Script,
                MockResponseMode::Script => MockResponseMode::File,
                MockResponseMode::File => MockResponseMode::Static,
            };
            self.select_mock_rule(Some(idx));
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn toggle_mock_when_combinator(&mut self, idx: usize) {
        use aura_core::mock::{ConditionCombinator, MockConditionGroup};
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let when = r.rule.when.get_or_insert_with(MockConditionGroup::default);
            when.combinator = match when.combinator {
                ConditionCombinator::All => ConditionCombinator::Any,
                ConditionCombinator::Any => ConditionCombinator::All,
            };
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn toggle_mock_when_negate(&mut self, idx: usize) {
        use aura_core::mock::MockConditionGroup;
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let when = r.rule.when.get_or_insert_with(MockConditionGroup::default);
            when.negate = !when.negate;
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn add_mock_condition(&mut self, idx: usize) {
        use aura_core::mock::{MockCondition, MockConditionGroup, MockConditionNode};
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            let when = r.rule.when.get_or_insert_with(MockConditionGroup::default);
            when.conditions
                .push(MockConditionNode::Leaf(MockCondition::default()));
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn remove_mock_condition(&mut self, idx: usize, cond_idx: usize) {
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if let Some(when) = &mut r.rule.when {
                if cond_idx < when.conditions.len() {
                    when.conditions.remove(cond_idx);
                    self.sync_mock_ui_to_toml();
                }
            }
        }
    }

    pub fn cycle_mock_condition_target(&mut self, idx: usize, cond_idx: usize) {
        use aura_core::mock::{ConditionTarget, MockConditionNode};
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if let Some(when) = &mut r.rule.when {
                if let Some(MockConditionNode::Leaf(cond)) = when.conditions.get_mut(cond_idx) {
                    let all = ConditionTarget::all();
                    let pos = all.iter().position(|t| *t == cond.target).unwrap_or(0);
                    cond.target = all[(pos + 1) % all.len()];
                    self.sync_mock_ui_to_toml();
                }
            }
        }
    }

    pub fn cycle_mock_condition_operator(&mut self, idx: usize, cond_idx: usize) {
        use aura_core::mock::{MatchOperator, MockConditionNode};
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            if let Some(when) = &mut r.rule.when {
                if let Some(MockConditionNode::Leaf(cond)) = when.conditions.get_mut(cond_idx) {
                    let all = MatchOperator::all();
                    let pos = all.iter().position(|o| *o == cond.operator).unwrap_or(0);
                    cond.operator = all[(pos + 1) % all.len()];
                    self.sync_mock_ui_to_toml();
                }
            }
        }
    }

    pub fn add_mock_rule_response_header(&mut self, idx: usize) {
        let k = self.mock.rule_header_key.trim().to_string();
        let v = self.mock.rule_header_val.trim().to_string();
        if k.is_empty() {
            return;
        }
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            r.response.headers.insert(k, v);
            self.mock.rule_header_key.clear();
            self.mock.rule_header_val.clear();
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn remove_mock_rule_response_header(&mut self, idx: usize, key: &str) {
        if let Some(r) = self.mock.config.routes.get_mut(idx) {
            r.response.headers.remove(key);
            self.sync_mock_ui_to_toml();
        }
    }

    pub fn generate_mock_routes_from_tabs(&mut self) {
        let reqs: Vec<aura_core::model::AuraRequest> =
            self.tabs.iter().map(|t| t.request.clone()).collect();
        let generated = aura_core::mock::generate_mock_config_from_requests(&reqs);
        let count = generated.routes.len();
        self.mock.config.routes.extend(generated.routes);
        if self.mock.selected_rule_idx.is_none() && !self.mock.config.routes.is_empty() {
            self.select_mock_rule(Some(0));
        }
        self.sync_mock_ui_to_toml();
        self.status_message = Some(format!("Generated {count} mock route(s) from open tabs"));
    }
}

pub(super) fn edit_request_proxy_field(
    proxy_opt: &mut Option<ProxyConfig>,
    idx: usize,
    op: FieldOp<'_>,
) {
    let proxy = proxy_opt.get_or_insert_with(ProxyConfig::default);
    match idx {
        0 => apply_req_str(&mut proxy.host, op),
        1 => {
            let mut buf = proxy.port.to_string();
            apply_req_str(&mut buf, op);
            proxy.port = buf.trim().parse::<u16>().unwrap_or(0);
        }
        2 => apply_req_str(&mut proxy.username, op),
        3 => apply_req_str(&mut proxy.password, op),
        _ => {
            let mut csv = proxy.bypass_list.join(", ");
            apply_req_str(&mut csv, op);
            proxy.bypass_list = csv
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }
}

pub(super) fn read_request_proxy_field(proxy_opt: Option<&ProxyConfig>, idx: usize) -> String {
    let Some(proxy) = proxy_opt else {
        return match idx {
            1 => "8080".to_string(),
            _ => String::new(),
        };
    };
    match idx {
        0 => proxy.host.clone(),
        1 => proxy.port.to_string(),
        2 => proxy.username.clone(),
        3 => proxy.password.clone(),
        _ => proxy.bypass_list.join(", "),
    }
}

fn apply_req_str(s: &mut String, op: FieldOp<'_>) {
    match op {
        FieldOp::PushChar(c) => s.push(c),
        FieldOp::PopChar => {
            s.pop();
        }
        FieldOp::PushStr(t) => s.push_str(t),
        FieldOp::SetStr(t) => *s = t,
    }
}
