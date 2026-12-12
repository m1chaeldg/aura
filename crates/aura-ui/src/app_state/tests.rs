use super::*;
use aura_core::model::AuraResponse;
use std::collections::HashMap;

#[test]
fn test_method_dropdown_and_selection() {
    let mut state = AuraAppState::new();
    state.new_request();
    assert!(!state.is_method_dropdown_open);
    state.toggle_method_dropdown();
    assert!(state.is_method_dropdown_open);
    state.set_active_method(HttpMethod::POST);
    assert!(!state.is_method_dropdown_open);
    assert_eq!(state.tabs[0].method, HttpMethod::POST);
    assert_eq!(state.tabs[0].request.method, HttpMethod::POST);
    assert!(state.tabs[0].is_dirty);
}

#[test]
fn test_settings_validation_rejects_invalid_and_accepts_valid() {
    let mut state = AuraAppState::new();
    state.new_request();
    assert_eq!(state.tabs[0].request.settings.timeout_ms, None);

    assert!(!state.update_setting_timeout("abc"));
    assert!(state.setting_timeout_error.is_some());
    assert_eq!(state.tabs[0].request.settings.timeout_ms, None);

    assert!(!state.update_setting_timeout("50"));
    assert!(state.setting_timeout_error.is_some());
    assert_eq!(state.tabs[0].request.settings.timeout_ms, None);

    assert!(state.update_setting_timeout("5000"));
    assert!(state.setting_timeout_error.is_none());
    assert_eq!(state.tabs[0].request.settings.timeout_ms, Some(5000));

    assert!(state.update_setting_timeout("0"));
    assert!(state.setting_timeout_error.is_none());
    assert_eq!(state.tabs[0].request.settings.timeout_ms, Some(0));

    assert!(!state.update_setting_max_redirects("99"));
    assert!(state.setting_max_redirects_error.is_some());
    assert_eq!(state.tabs[0].request.settings.max_redirects, None);

    assert!(state.update_setting_max_redirects("5"));
    assert!(state.setting_max_redirects_error.is_none());
    assert_eq!(state.tabs[0].request.settings.max_redirects, Some(5));
}

#[test]
fn test_variables_editing_syncs_to_request_map() {
    let mut state = AuraAppState::new();
    state.new_request();
    state.add_variable_row();
    assert_eq!(state.tabs[0].variable_rows.len(), 1);

    state.set_input_text_for(ActiveInputTarget::VariableKey(0), "base_url".to_string());
    state.set_input_text_for(
        ActiveInputTarget::VariableValue(0),
        "https://example.com".to_string(),
    );
    assert_eq!(
        state.tabs[0]
            .request
            .variables
            .get("base_url")
            .map(String::as_str),
        Some("https://example.com")
    );

    state.remove_variable_row(0);
    assert!(state.tabs[0].variable_rows.is_empty());
    assert!(state.tabs[0].request.variables.is_empty());
}

#[test]
fn test_toggle_variable_row_moves_between_enabled_and_disabled() {
    let mut state = AuraAppState::new();
    state.new_request();
    state.add_variable_row();
    state.set_input_text_for(ActiveInputTarget::VariableKey(0), "api_key".to_string());
    state.set_input_text_for(ActiveInputTarget::VariableValue(0), "secret".to_string());

    assert_eq!(
        state.tabs[0]
            .request
            .variables
            .get("api_key")
            .map(String::as_str),
        Some("secret")
    );
    assert!(state.tabs[0].request.disabled_variables.is_empty());

    state.toggle_variable_row(0);
    assert!(!state.tabs[0].variable_rows[0].2);
    assert!(state.tabs[0].request.variables.is_empty());
    assert_eq!(
        state.tabs[0]
            .request
            .disabled_variables
            .get("api_key")
            .map(String::as_str),
        Some("secret")
    );

    let spec = aura_parser::request_to_spec(&state.tabs[0].request);
    assert!(spec.contains("api_key~ = \"secret\""));

    state.toggle_variable_row(0);
    assert!(state.tabs[0].variable_rows[0].2);
    assert_eq!(
        state.tabs[0]
            .request
            .variables
            .get("api_key")
            .map(String::as_str),
        Some("secret")
    );
    assert!(state.tabs[0].request.disabled_variables.is_empty());
}

#[test]
fn test_run_active_tests_uses_duration_and_variables() {
    let mut state = AuraAppState::new();
    state.new_request();
    state.tabs[0]
        .request
        .variables
        .insert("expected_status".to_string(), "200".to_string());
    state.tabs[0].request.scripts.tests = r#"
            describe('Response', () => {
                it('status matches variable', () => {
                    expect(response.status).toBe(Number(aura.variables.get('expected_status')));
                });
                it('duration_ms is available', () => {
                    expect(response.duration_ms).toBeLessThan(500);
                });
            });
        "#
    .to_string();
    state.tabs[0].response = Some(AuraResponse {
        status: 200,
        status_text: "OK".to_string(),
        duration_ms: 42,
        size_bytes: 2,
        headers: HashMap::new(),
        body: "{}".to_string(),
        timestamp: chrono::Utc::now(),
        assertions: Vec::new(),
        console_logs: Vec::new(),
        script_errors: Vec::new(),
        sse_events: Vec::new(),
        stream_messages: Vec::new(),
        timing: None,
        captured_cookies: Vec::new(),
        next_request: None,
        stop_chain: false,
        exported_variables: HashMap::new(),
    });

    let count = state.run_active_tests().expect("tests should run");
    assert_eq!(count, 2);
    let assertions = &state.tabs[0].response.as_ref().unwrap().assertions;
    assert!(assertions.iter().all(|a| a.passed));
    assert_eq!(state.active_response_tab, crate::stores::ResponseTab::Tests);
}

#[test]
fn test_environment_editor_ui_and_code_mode_sync() {
    let mut state = AuraAppState::new();
    state.open_new_environment_editor();

    {
        let draft = state
            .environment_editor
            .as_mut()
            .unwrap()
            .current_mut()
            .unwrap();
        assert_eq!(draft.mode, EnvironmentEditorMode::Ui);
        draft.profile.name = "Staging".to_string();
        draft.profile.variables = vec![
            aura_core::model::VariableItem {
                key: "API_URL".to_string(),
                value: "https://staging.example.com".to_string(),
                enabled: true,
                is_secret: false,
            },
            aura_core::model::VariableItem {
                key: "DEBUG".to_string(),
                value: "1".to_string(),
                enabled: false,
                is_secret: false,
            },
        ];
    }

    // Switch UI -> Code: serializes current profile to TOML
    state.set_environment_editor_mode(EnvironmentEditorMode::Code);
    {
        let draft = state
            .environment_editor
            .as_ref()
            .unwrap()
            .current()
            .unwrap();
        assert_eq!(draft.mode, EnvironmentEditorMode::Code);
        assert!(draft.code_error.is_none());
        assert!(draft.code_buffer.contains("name = \"Staging\""));
        assert!(draft
            .code_buffer
            .contains("API_URL = \"https://staging.example.com\""));
        assert!(draft.code_buffer.contains("\"DEBUG~\" = \"1\""));
    }

    // Edit in Code mode with valid TOML -> updates profile
    state.update_environment_code_buffer(
        "name = \"Production\"\n\n[variables]\nAPI_URL = \"https://api.example.com\"\n".to_string(),
    );
    {
        let draft = state
            .environment_editor
            .as_ref()
            .unwrap()
            .current()
            .unwrap();
        assert!(draft.code_error.is_none());
        assert_eq!(draft.profile.name, "Production");
        assert_eq!(draft.profile.variables.len(), 1);
        assert_eq!(draft.profile.variables[0].key, "API_URL");
        assert_eq!(draft.profile.variables[0].value, "https://api.example.com");
        assert!(draft.is_dirty);
    }

    // Edit with invalid TOML -> records error and blocks switching back or saving
    state.update_environment_code_buffer("name = [invalid".to_string());
    assert!(state
        .environment_editor
        .as_ref()
        .unwrap()
        .current()
        .unwrap()
        .code_error
        .is_some());
    state.set_environment_editor_mode(EnvironmentEditorMode::Ui);
    assert_eq!(
        state
            .environment_editor
            .as_ref()
            .unwrap()
            .current()
            .unwrap()
            .mode,
        EnvironmentEditorMode::Code
    );
    assert!(state.save_environment_editor().is_err());
    assert!(state.environment_editor.is_some());

    // Fix TOML and switch back to UI
    state.update_environment_code_buffer(
        "name = \"Production\"\n\n[variables]\nTOKEN = \"xyz\"\n".to_string(),
    );
    state.set_environment_editor_mode(EnvironmentEditorMode::Ui);
    let draft = state
        .environment_editor
        .as_ref()
        .unwrap()
        .current()
        .unwrap();
    assert_eq!(draft.mode, EnvironmentEditorMode::Ui);
    assert!(draft.code_error.is_none());
    assert_eq!(draft.profile.variables[0].key, "TOKEN");
}

#[test]
fn test_environment_manager_switch_save_without_close_and_confirm() {
    let dir = std::env::temp_dir().join(format!("aura_env_mgr_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();

    let mut state = AuraAppState::new();
    state.workspace_store.workspace_root = Some(dir.clone());

    // Create two environments
    state.open_new_environment_editor();
    let id1 = state
        .environment_editor
        .as_ref()
        .unwrap()
        .selected_id
        .clone();
    state
        .environment_editor
        .as_mut()
        .unwrap()
        .current_mut()
        .unwrap()
        .profile
        .name = "Dev".to_string();
    state.save_environment_editor().unwrap();

    // Modal must remain open after Save!
    assert!(state.environment_editor.is_some());
    let saved_id1 = state
        .environment_editor
        .as_ref()
        .unwrap()
        .selected_id
        .clone();
    assert!(
        !state
            .environment_editor
            .as_ref()
            .unwrap()
            .current()
            .unwrap()
            .is_dirty
    );

    // Add second profile while modal is open
    state.open_new_environment_editor();
    let id2 = state
        .environment_editor
        .as_ref()
        .unwrap()
        .selected_id
        .clone();
    assert_ne!(id1, id2);
    state
        .environment_editor
        .as_mut()
        .unwrap()
        .current_mut()
        .unwrap()
        .profile
        .name = "Prod".to_string();

    // Switch back to Dev without losing Prod's dirty draft
    state.select_environment_draft(&saved_id1);
    assert_eq!(
        state.environment_editor.as_ref().unwrap().selected_id,
        saved_id1
    );
    assert_eq!(state.environment_editor.as_ref().unwrap().dirty_count(), 1);

    // Request close with dirty draft -> triggers confirm_close, keeps modal open
    state.request_close_environment_editor();
    assert!(state.environment_editor.as_ref().unwrap().confirm_close);

    // Save all & close -> persists Prod and closes modal
    state.save_all_and_close_environment_editor().unwrap();
    assert!(state.environment_editor.is_none());
    assert_eq!(state.environments.len(), 2);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_load_runner_config_builder_modes() {
    let mut state = AuraAppState::new();
    state.load_concurrency_str = "8".into();
    state.load_iterations_str = "40".into();
    state.load_duration_str = "30".into();
    state.load_ramp_up_str = "5".into();
    state.load_ramp_down_str = "4".into();
    state.load_target_rps_enabled = true;
    state.load_target_rps_str = "250".into();

    state.load_profile_mode = aura_engine::LoadProfileMode::RampUpDown;
    let ramp_cfg = state.build_load_runner_config();
    assert_eq!(ramp_cfg.concurrency, 8);
    assert_eq!(ramp_cfg.duration_secs, Some(30.0));
    assert_eq!(ramp_cfg.ramp_up_secs, 5.0);
    assert_eq!(ramp_cfg.ramp_down_secs, 4.0);
    assert_eq!(ramp_cfg.target_rps, Some(250.0));

    state.load_profile_mode = aura_engine::LoadProfileMode::SteppedStages;
    state.load_stages = vec![("10".into(), "30".into()), ("100".into(), "60".into())];
    let stage_cfg = state.build_load_runner_config();
    assert_eq!(stage_cfg.stages.len(), 2);
    assert_eq!(stage_cfg.stages[0].target_vus, 10);
    assert_eq!(stage_cfg.stages[1].target_vus, 100);
    assert_eq!(stage_cfg.stages[1].duration_secs, 60.0);

    state.load_think_mode = LoadThinkMode::Gaussian;
    state.load_think_a_str = "300".into();
    state.load_think_b_str = "75".into();
    state.load_barrier_enabled = true;
    state.load_barrier_size_str = "6".into();
    state.load_barrier_timeout_str = "2500".into();
    state.load_weighted_routing = true;
    let adv_cfg = state.build_load_runner_config();
    assert_eq!(
        adv_cfg.think_time,
        aura_core::model::ThinkTimeConfig::Gaussian {
            mean_ms: 300.0,
            stddev_ms: 75.0
        }
    );
    assert_eq!(
        adv_cfg.sync_barrier,
        Some(aura_engine::SynchronizingTimerConfig {
            group_size: 6,
            timeout_ms: 2500
        })
    );
    assert!(adv_cfg.weighted_routing);

    state.load_data_enabled = true;
    state.load_data_file_path = "users.csv".into();
    state.load_data_sharing = aura_engine::DataSharingMode::PerVU;
    state.load_data_eof = aura_engine::DataEofBehavior::StopVuOnEof;
    state.load_max_duration_ms_str = "200".into();
    state.load_sla_p95_str = "150".into();
    state.load_sla_err_str = "1.5".into();
    let data_cfg = state.build_load_runner_config();
    let feeder = data_cfg.data_feeder.expect("data feeder set");
    assert_eq!(feeder.file_path, "users.csv");
    assert_eq!(feeder.sharing_mode, aura_engine::DataSharingMode::PerVU);
    assert_eq!(
        feeder.eof_behavior,
        aura_engine::DataEofBehavior::StopVuOnEof
    );
    assert_eq!(data_cfg.sample_assertions.max_duration_ms, Some(200));
    let sla = data_cfg.sla_thresholds.expect("sla gates set");
    assert_eq!(sla.max_p95_ms, Some(150));
    assert_eq!(sla.max_error_rate_percent, Some(1.5));
}

#[test]
fn test_workspace_load_profile_roundtrip_and_effective_requests() {
    let mut state = AuraAppState::new();
    state.load_profile_name_str = "API Spike".to_string();
    state.load_target_scope = aura_sync::LoadTargetScope::Folder {
        relative_path: "users".to_string(),
    };
    state.load_env_override = Some("Staging".to_string());
    state.load_concurrency_str = "16".to_string();
    state.load_profile_mode = aura_engine::LoadProfileMode::Duration;
    state.load_duration_str = "45".to_string();
    state.environments.push((
        PathBuf::from("environment/staging.toml"),
        aura_core::model::EnvironmentProfile {
            id: "env-1".to_string(),
            name: "Staging".to_string(),
            variables: vec![aura_core::model::VariableItem {
                key: "BASE_URL".to_string(),
                value: "https://staging.example.com".to_string(),
                enabled: true,
                is_secret: false,
            }],
        },
    ));

    let req_a = AuraRequest::new("Login", HttpMethod::POST, "https://example.com/login");
    let req_b = AuraRequest::new("GetUser", HttpMethod::GET, "https://example.com/user");
    state.load_discovered_requests = vec![
        LoadRequestEntry {
            relative_path: "users/login.aura".to_string(),
            abs_path: PathBuf::from("users/login.aura"),
            name: "Login".to_string(),
            method: HttpMethod::POST,
            url: "https://example.com/login".to_string(),
            included: true,
            is_dirty_tab: false,
            request: req_a,
        },
        LoadRequestEntry {
            relative_path: "users/get.aura".to_string(),
            abs_path: PathBuf::from("users/get.aura"),
            name: "GetUser".to_string(),
            method: HttpMethod::GET,
            url: "https://example.com/user".to_string(),
            included: false,
            is_dirty_tab: true,
            request: req_b,
        },
    ];
    state.sync_override_for_request_idx(0);
    state.sync_override_for_request_idx(1);

    let effective = state.effective_load_requests();
    assert_eq!(effective.len(), 1);
    assert_eq!(effective[0].name, "Login");

    let ctx = state.template_context_for_load();
    assert_eq!(
        ctx.environment_vars.get("BASE_URL").map(String::as_str),
        Some("https://staging.example.com")
    );

    let saved = state.to_workspace_load_profile();
    let mut restored = AuraAppState::new();
    restored.apply_workspace_load_profile(&saved);
    assert_eq!(restored.load_profile_name_str, "API Spike");
    assert_eq!(restored.load_concurrency_str, "16");
    assert_eq!(restored.load_env_override.as_deref(), Some("Staging"));
    assert_eq!(
        restored.load_target_scope,
        aura_sync::LoadTargetScope::Folder {
            relative_path: "users".to_string()
        }
    );
}

#[test]
fn test_cycle_response_bi_col_with_stale_column_starts_at_first() {
    let mut state = AuraAppState::new();
    let cols = vec!["a".to_string(), "b".to_string(), "c".to_string()];

    state.response_bi_x_col = Some("stale_col".to_string());
    state.cycle_response_bi_x_col(&cols);
    assert_eq!(state.response_bi_x_col.as_deref(), Some("a"));

    state.response_bi_y_col = Some("stale_col".to_string());
    state.cycle_response_bi_y_col(&cols);
    assert_eq!(state.response_bi_y_col.as_deref(), Some("a"));

    state.response_bi_pivot_col = Some("stale_col".to_string());
    state.cycle_response_bi_pivot_col(&cols);
    assert_eq!(state.response_bi_pivot_col.as_deref(), Some("a"));
}

#[tokio::test]
async fn test_reconcile_workspace_with_disk_prunes_deleted_tabs_off_thread() {
    let dir = std::env::temp_dir().join(format!("aura_reconcile_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let req_path = dir.join("req1.aura");
    let req = AuraRequest::new("Req1", HttpMethod::GET, "https://example.com");
    std::fs::write(&req_path, aura_parser::request_to_spec(&req)).unwrap();

    let mut state = AuraAppState::new();
    state.open_workspace_directory(&dir).await.unwrap();
    state.open_file_in_tab(&req_path).unwrap();
    assert_eq!(state.tabs.len(), 1);

    std::fs::remove_file(&req_path).unwrap();
    state.reconcile_workspace_with_disk().await.unwrap();
    assert_eq!(state.tabs.len(), 0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn test_open_and_save_scope_tabs_for_collection_and_folder() {
    let dir = std::env::temp_dir().join(format!("aura_scope_tab_test_{}", uuid::Uuid::new_v4()));
    let folder = dir.join("users");
    std::fs::create_dir_all(&folder).unwrap();
    let req_path = folder.join("list.aura");
    let req = AuraRequest::new("ListUsers", HttpMethod::GET, "https://example.com/users");
    std::fs::write(&req_path, aura_parser::request_to_spec(&req)).unwrap();

    let mut state = AuraAppState::new();
    state.open_workspace_directory(&dir).await.unwrap();

    state.open_scope_tab(&dir);
    assert_eq!(state.tabs.len(), 1);
    assert!(matches!(
        state.tabs[0].kind,
        crate::stores::TabKind::CollectionScope { ref root_path } if root_path == &dir
    ));
    assert!(state.tabs[0].file_path.is_none());

    // Re-opening same scope focuses instead of duplicating.
    state.open_scope_tab(&folder);
    assert_eq!(state.tabs.len(), 2);
    assert_eq!(state.active_tab_index, 1);
    assert!(matches!(
        state.tabs[1].kind,
        crate::stores::TabKind::FolderScope { ref path, .. } if path == &folder
    ));
    state.open_scope_tab(&dir);
    assert_eq!(state.tabs.len(), 2);
    assert_eq!(state.active_tab_index, 0);

    // Configure collection scope fields and save.
    {
        let tab = &mut state.tabs[0];
        tab.request.headers.push(aura_core::model::HeaderItem {
            enabled: true,
            key: "X-Collection".to_string(),
            value: "true".to_string(),
            description: None,
        });
        tab.variable_rows
            .push(("ENV_TAG".to_string(), "prod".to_string(), true));
        tab.request.settings.timeout_ms = Some(12_000);
        tab.request.auth = aura_core::model::AuthConfig::Bearer {
            token: "col-secret".to_string(),
        };
        tab.request.scripts.pre_request = "aura.variables.set('A', '1');".to_string();
        tab.mark_dirty(true);
    }
    state.save_active_tab();

    assert!(dir.join("settings.toml").exists());
    assert!(!state.tabs[0].is_dirty);
    let saved_col = state
        .workspace_store
        .scope_configs
        .get(&dir)
        .expect("collection scope should be cached in workspace_store");
    assert_eq!(saved_col.settings.timeout_ms, Some(12_000));
    assert_eq!(
        saved_col.variables.get("ENV_TAG").map(String::as_str),
        Some("prod")
    );
    assert_eq!(saved_col.headers.len(), 1);

    // Clearing all fields removes settings.toml and clears cache entry.
    {
        let tab = &mut state.tabs[0];
        tab.request.headers.clear();
        tab.variable_rows.clear();
        tab.request.settings = aura_core::model::RequestSettings::default();
        tab.request.auth = aura_core::model::AuthConfig::Inherit;
        tab.request.scripts = aura_core::model::ScriptConfig::default();
        tab.mark_dirty(true);
    }
    state.save_active_tab();
    assert!(!dir.join("settings.toml").exists());
    assert!(!state.workspace_store.scope_configs.contains_key(&dir));

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn test_resolved_request_for_execution_with_collection_and_folder_scopes() {
    let dir = std::env::temp_dir().join(format!("aura_inherit_exec_{}", uuid::Uuid::new_v4()));
    let folder = dir.join("orders");
    std::fs::create_dir_all(&folder).unwrap();

    let mut col_scope = aura_core::model::ParentScopeConfig::default();
    col_scope.headers.push(aura_core::model::HeaderItem {
        enabled: true,
        key: "X-Global".to_string(),
        value: "col".to_string(),
        description: None,
    });
    col_scope.headers.push(aura_core::model::HeaderItem {
        enabled: true,
        key: "X-Override".to_string(),
        value: "from-col".to_string(),
        description: None,
    });
    col_scope
        .variables
        .insert("COL_ONLY".to_string(), "1".to_string());
    col_scope
        .variables
        .insert("SHARED".to_string(), "col".to_string());
    col_scope.scripts.pre_request = "// col pre".to_string();
    col_scope.settings.verify_ssl = Some(false);
    col_scope.auth = Some(aura_core::model::AuthConfig::Bearer {
        token: "tok-col".to_string(),
    });
    aura_sync::workspace_meta::save_scope_config(&dir, Some(&col_scope)).unwrap();

    let mut folder_scope = aura_core::model::ParentScopeConfig::default();
    folder_scope.headers.push(aura_core::model::HeaderItem {
        enabled: true,
        key: "x-override".to_string(),
        value: "from-folder".to_string(),
        description: None,
    });
    folder_scope
        .variables
        .insert("SHARED".to_string(), "folder".to_string());
    folder_scope.scripts.pre_request = "// folder pre".to_string();
    folder_scope.settings.max_redirects = Some(3);
    aura_sync::workspace_meta::save_scope_config(&folder, Some(&folder_scope)).unwrap();

    let req_path = folder.join("create.aura");
    let mut child_req = AuraRequest::new(
        "CreateOrder",
        HttpMethod::POST,
        "https://example.com/orders",
    );
    child_req.headers.push(aura_core::model::HeaderItem {
        enabled: true,
        key: "X-Child".to_string(),
        value: "child".to_string(),
        description: None,
    });
    child_req
        .variables
        .insert("CHILD".to_string(), "c".to_string());
    child_req.scripts.pre_request = "// req pre".to_string();
    child_req.auth = aura_core::model::AuthConfig::Inherit;
    child_req.settings.inherit_auth = true;
    std::fs::write(&req_path, aura_parser::request_to_spec(&child_req)).unwrap();

    let mut state = AuraAppState::new();
    state.open_workspace_directory(&dir).await.unwrap();
    state.open_file_in_tab(&req_path).unwrap();

    let tab = &state.tabs[state.active_tab_index];
    let resolved = state.resolved_request_for_execution(&tab.request, tab.file_path.as_deref());

    let header_map: std::collections::HashMap<String, String> = resolved
        .headers
        .iter()
        .filter(|h| h.enabled)
        .map(|h| (h.key.to_ascii_lowercase(), h.value.clone()))
        .collect();
    assert_eq!(header_map.get("x-global").map(String::as_str), Some("col"));
    assert_eq!(
        header_map.get("x-override").map(String::as_str),
        Some("from-folder")
    );
    assert_eq!(header_map.get("x-child").map(String::as_str), Some("child"));
    assert_eq!(resolved.headers.len(), 3);

    assert_eq!(
        resolved.variables.get("COL_ONLY").map(String::as_str),
        Some("1")
    );
    assert_eq!(
        resolved.variables.get("SHARED").map(String::as_str),
        Some("folder")
    );
    assert_eq!(
        resolved.variables.get("CHILD").map(String::as_str),
        Some("c")
    );

    let col_pos = resolved.scripts.pre_request.find("// col pre").unwrap();
    let fld_pos = resolved.scripts.pre_request.find("// folder pre").unwrap();
    let req_pos = resolved.scripts.pre_request.find("// req pre").unwrap();
    assert!(col_pos < fld_pos && fld_pos < req_pos);

    assert_eq!(
        resolved.auth,
        aura_core::model::AuthConfig::Bearer {
            token: "tok-col".to_string()
        }
    );
    assert_eq!(resolved.settings.verify_ssl, Some(false));
    assert_eq!(resolved.settings.max_redirects, Some(3));

    // Verify toggle helpers flip flags and mark dirty.
    assert!(
        state.tabs[state.active_tab_index]
            .request
            .scripts
            .pre_request_enabled
    );
    state.toggle_pre_request_enabled();
    assert!(
        !state.tabs[state.active_tab_index]
            .request
            .scripts
            .pre_request_enabled
    );
    assert!(state.tabs[state.active_tab_index].is_dirty);

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn test_scope_tab_survives_reconcile_until_directory_deleted() {
    let dir = std::env::temp_dir().join(format!("aura_scope_reconcile_{}", uuid::Uuid::new_v4()));
    let folder = dir.join("temp_folder");
    std::fs::create_dir_all(&folder).unwrap();

    let mut state = AuraAppState::new();
    state.open_workspace_directory(&dir).await.unwrap();
    state.open_scope_tab(&folder);
    assert_eq!(state.tabs.len(), 1);

    // Even with no settings.toml on disk, existing directory keeps its scope tab.
    state.reconcile_workspace_with_disk().await.unwrap();
    assert_eq!(state.tabs.len(), 1);

    // Deleting the directory prunes the scope tab.
    std::fs::remove_dir_all(&folder).unwrap();
    state.reconcile_workspace_with_disk().await.unwrap();
    assert_eq!(state.tabs.len(), 0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_open_parsed_request_in_tab_deduplicates_and_activates() {
    let mut state = AuraAppState::new();
    let path_a = std::path::PathBuf::from("a.aura");
    let path_b = std::path::PathBuf::from("b.aura");

    state.open_parsed_request_in_tab(
        path_a.clone(),
        AuraRequest::new("Alpha", HttpMethod::GET, "https://example.com/a"),
    );
    state.open_parsed_request_in_tab(
        path_b.clone(),
        AuraRequest::new("Beta", HttpMethod::POST, "https://example.com/b"),
    );
    assert_eq!(state.tabs.len(), 2);
    assert_eq!(state.active_tab_index, 1);

    // Re-opening path_a selects existing tab without duplicating
    state.open_parsed_request_in_tab(
        path_a,
        AuraRequest::new("Alpha", HttpMethod::GET, "https://example.com/a"),
    );
    assert_eq!(state.tabs.len(), 2);
    assert_eq!(state.active_tab_index, 0);
}

#[test]
fn test_apply_loaded_collections_deduplicates_by_id() {
    let mut state = AuraAppState::new();
    let col = aura_core::model::Collection {
        id: "col-1".to_string(),
        name: "First".to_string(),
        auth: aura_core::model::AuthConfig::None,
        variables: std::collections::HashMap::new(),
        requests: Vec::new(),
        folders: Vec::new(),
    };
    assert_eq!(state.apply_loaded_collections(vec![col.clone(), col]), 1);
    assert_eq!(state.collections.len(), 1);
}

#[test]
fn test_file_dialog_single_instance_guard() {
    let mut state = AuraAppState::new();
    assert!(!state.is_file_dialog_open);

    // First acquisition succeeds
    assert!(state.try_acquire_file_dialog());
    assert!(state.is_file_dialog_open);

    // Second acquisition while open is rejected
    assert!(!state.try_acquire_file_dialog());
    assert!(state.is_file_dialog_open);

    // Releasing allows a subsequent dialog to open
    state.release_file_dialog();
    assert!(!state.is_file_dialog_open);
    assert!(state.try_acquire_file_dialog());
    assert!(state.is_file_dialog_open);
}

#[test]
fn test_collect_runnable_seed_data_includes_loaded_collections_and_clean_disk_paths() {
    let mut state = AuraAppState::new();

    let mut top_req = AuraRequest::new("Health", HttpMethod::GET, "https://example.com/health");
    top_req.settings.inherit_auth = true;

    let mut folder_req = AuraRequest::new("Get Token", HttpMethod::POST, "https://example.com/token");
    folder_req.settings.inherit_auth = true;

    let mut col_vars = std::collections::HashMap::new();
    col_vars.insert("base".to_string(), "https://example.com".to_string());

    let col = aura_core::model::Collection {
        id: "col-demo".to_string(),
        name: "Demo".to_string(),
        auth: aura_core::model::AuthConfig::Bearer {
            token: "col-secret".to_string(),
        },
        variables: col_vars,
        requests: vec![top_req],
        folders: vec![aura_core::model::Folder {
            id: "folder-auth".to_string(),
            name: "Auth".to_string(),
            auth: aura_core::model::AuthConfig::None,
            requests: vec![folder_req],
            subfolders: Vec::new(),
        }],
    };
    state.apply_loaded_collections(vec![col]);

    state.workspace_store.tree = vec![crate::stores::workspace_store::WorkspaceTreeNode::Folder {
        name: "Auth".to_string(),
        path: PathBuf::from("Auth"),
        is_expanded: true,
        children: vec![crate::stores::workspace_store::WorkspaceTreeNode::Request {
            name: "Refresh.aura".to_string(),
            path: PathBuf::from("Auth/Refresh.aura"),
            method: HttpMethod::POST,
        }],
    }];

    let (entries, disk_paths, _, _) = state.collect_runnable_seed_data();

    let health = entries
        .iter()
        .find(|e| e.name == "Health")
        .expect("Health request from loaded collection should be collected");
    assert_eq!(health.path, "Demo/Health");
    assert_eq!(
        health.request.auth,
        aura_core::model::AuthConfig::Bearer {
            token: "col-secret".to_string(),
        }
    );
    assert_eq!(
        health.request.variables.get("base").map(String::as_str),
        Some("https://example.com")
    );

    let token = entries
        .iter()
        .find(|e| e.name == "Get Token")
        .expect("Folder request from loaded collection should be collected");
    assert_eq!(token.path, "Demo/Auth/Get Token");
    assert_eq!(
        token.request.auth,
        aura_core::model::AuthConfig::Bearer {
            token: "col-secret".to_string(),
        }
    );

    assert_eq!(
        disk_paths,
        vec![(PathBuf::from("Auth/Refresh.aura"), "Auth/Refresh".to_string())]
    );
}
