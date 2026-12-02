use aura_core::model::{EnvironmentProfile, HttpMethod, VariableItem};
use aura_ui::app_state::AuraAppState;
use std::fs;

#[test]
fn test_multi_collection_workspace_and_per_collection_environments() {
    let base = std::env::temp_dir().join(format!("aura_multi_col_{}", uuid::Uuid::new_v4()));
    let col1_dir = base.join("services").join("users-api");
    let col2_dir = base.join("external").join("billing-api");
    let manifest_path = base.join("MyWork.aura-workspace.json");

    fs::create_dir_all(&col1_dir).unwrap();
    fs::create_dir_all(&col2_dir).unwrap();

    // Populate collection 1 with a request and an environment
    let req1_path = col1_dir.join("get_user.aura");
    fs::write(
        &req1_path,
        aura_parser::request_to_spec(&aura_core::model::AuraRequest::new(
            "Get User",
            HttpMethod::GET,
            "{{BASE_URL}}/users",
        )),
    )
    .unwrap();
    let env1 = EnvironmentProfile {
        id: "env-users-dev".to_string(),
        name: "Users Dev".to_string(),
        variables: vec![VariableItem {
            key: "BASE_URL".to_string(),
            value: "https://users.dev.local".to_string(),
            enabled: true,
            is_secret: false,
        }],
    };
    aura_sync::save_environment_to_dir(&col1_dir, &env1, None).unwrap();

    // Populate collection 2 with a request and a different environment
    let req2_path = col2_dir.join("create_invoice.aura");
    fs::write(
        &req2_path,
        aura_parser::request_to_spec(&aura_core::model::AuraRequest::new(
            "Create Invoice",
            HttpMethod::POST,
            "{{BASE_URL}}/invoices",
        )),
    )
    .unwrap();
    let env2 = EnvironmentProfile {
        id: "env-billing-prod".to_string(),
        name: "Billing Prod".to_string(),
        variables: vec![VariableItem {
            key: "BASE_URL".to_string(),
            value: "https://billing.prod.local".to_string(),
            enabled: true,
            is_secret: false,
        }],
    };
    aura_sync::save_environment_to_dir(&col2_dir, &env2, None).unwrap();

    // Initialize workspace manifest and add both collections
    let mut state = AuraAppState::new();
    let manifest = aura_core::model::WorkspaceManifest::new("MyWork");
    aura_sync::save_workspace_manifest(&manifest, &manifest_path).unwrap();
    state.open_workspace_manifest_sync(&manifest_path).unwrap();

    state
        .add_existing_collection_to_workspace(&col1_dir)
        .unwrap();
    let env1_id = state.environments[0].1.id.clone();
    state.set_active_environment(Some(env1_id.clone()));

    state
        .add_existing_collection_to_workspace(&col2_dir)
        .unwrap();
    let env2_id = state.environments[0].1.id.clone();
    state.set_active_environment(Some(env2_id.clone()));

    assert_eq!(state.workspace_store.linked_collections.len(), 2);
    assert_eq!(state.workspace_store.tree.len(), 2);

    // Open request from collection 1 -> switches active collection & environments to collection 1
    let req1 = aura_parser::parse_request(&std::fs::read_to_string(&req1_path).unwrap()).unwrap();
    state.open_parsed_request_in_tab(req1_path.clone(), req1);
    assert_eq!(
        state.workspace_store.workspace_root.as_deref(),
        Some(col1_dir.as_path())
    );
    assert_eq!(state.environments.len(), 1);
    assert_eq!(state.environments[0].1.name, "Users Dev");
    assert_eq!(
        state.active_environment_id.as_deref(),
        Some(env1_id.as_str())
    );

    // Open request from collection 2 -> switches active collection & environments to collection 2
    let req2 = aura_parser::parse_request(&std::fs::read_to_string(&req2_path).unwrap()).unwrap();
    state.open_parsed_request_in_tab(req2_path.clone(), req2);
    assert_eq!(
        state.workspace_store.workspace_root.as_deref(),
        Some(col2_dir.as_path())
    );
    assert_eq!(state.environments.len(), 1);
    assert_eq!(state.environments[0].1.name, "Billing Prod");
    assert_eq!(
        state.active_environment_id.as_deref(),
        Some(env2_id.as_str())
    );

    // Remove collection 1 from workspace -> unlinks without deleting disk files
    state.remove_collection_from_workspace(&col1_dir).unwrap();
    assert_eq!(state.workspace_store.linked_collections.len(), 1);
    assert!(req1_path.exists());

    let _ = fs::remove_dir_all(&base);
}
