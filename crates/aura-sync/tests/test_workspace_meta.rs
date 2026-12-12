use aura_sync::workspace_meta::{WorkspaceMetadata, WorkspaceOrderItem};
use std::fs;
use std::path::{Path, PathBuf};

struct TempDir(PathBuf);
impl TempDir {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!("aura_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&p).expect("create temp dir");
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn tempdir() -> Result<TempDir, std::io::Error> {
    Ok(TempDir::new())
}

#[test]
fn test_workspace_metadata_serde_schema() {
    let json_sample = r#"{
      "version": 1,
      "name": "My Workspace",
      "order": [
        {
          "type": "folder",
          "name": "Auth",
          "order": [
            { "type": "request", "name": "Login.aura" },
            { "type": "request", "name": "Refresh.aura" }
          ]
        },
        {
          "type": "folder",
          "name": "Users",
          "order": [
            { "type": "request", "name": "Get Profile.aura" }
          ]
        },
        { "type": "request", "name": "Health Check.aura" }
      ]
    }"#;

    let meta: WorkspaceMetadata = serde_json::from_str(json_sample).expect("valid parse");
    assert_eq!(meta.version, 1);
    assert_eq!(meta.name, "My Workspace");
    assert_eq!(meta.order.len(), 3);

    let serialized = serde_json::to_string_pretty(&meta).expect("serialize");
    let back: WorkspaceMetadata = serde_json::from_str(&serialized).expect("deserialize back");
    assert_eq!(meta, back);
}

#[test]
fn test_reconcile_with_disk_discovers_new_files_and_cleans_orphans() {
    let tmp = tempdir().expect("tempdir");
    let root = tmp.path();

    // Create folders and files
    fs::create_dir_all(root.join("Auth")).unwrap();
    fs::write(root.join("Auth").join("Login.aura"), "").unwrap();
    fs::write(root.join("Health.aura"), "").unwrap();

    // Initial reconcile with no existing metadata
    let meta = WorkspaceMetadata::reconcile_with_disk(root, None).expect("reconcile");
    assert_eq!(meta.version, 1);
    assert_eq!(meta.order.len(), 2);

    // Save to disk
    meta.save_to_disk(root).expect("save");
    assert!(root.join("workspace.json").exists());

    // External change: add Users/Profile.aura and delete Health.aura
    fs::create_dir_all(root.join("Users")).unwrap();
    fs::write(root.join("Users").join("Profile.aura"), "").unwrap();
    fs::remove_file(root.join("Health.aura")).unwrap();

    // Reconcile again with existing metadata
    let updated =
        WorkspaceMetadata::reconcile_with_disk(root, Some(meta)).expect("reconcile update");
    // Health.aura should be gone; Users should be added; Auth should remain
    let has_health = updated
        .order
        .iter()
        .any(|item| matches!(item, WorkspaceOrderItem::Request { name } if name == "Health.aura"));
    let has_users = updated
        .order
        .iter()
        .any(|item| matches!(item, WorkspaceOrderItem::Folder { name, .. } if name == "Users"));
    assert!(!has_health);
    assert!(has_users);
}

#[test]
fn test_reconcile_empty_or_nonexistent_directory_does_not_crash() {
    // Review Focus #1
    let tmp = tempdir().expect("tempdir");
    let missing_path = tmp.path().join("does_not_exist");
    let meta =
        WorkspaceMetadata::reconcile_with_disk(&missing_path, None).expect("reconcile missing");
    assert_eq!(meta.version, 1);
    assert!(meta.order.is_empty());
}

#[test]
fn test_workspace_meta_item_mutations() {
    let mut meta = WorkspaceMetadata::new("Mutations");
    meta.order = vec![
        WorkspaceOrderItem::Folder {
            name: "Auth".to_string(),
            order: vec![
                WorkspaceOrderItem::Request {
                    name: "Login.aura".to_string(),
                },
                WorkspaceOrderItem::Request {
                    name: "Signup.aura".to_string(),
                },
            ],
        },
        WorkspaceOrderItem::Request {
            name: "Root.aura".to_string(),
        },
    ];

    // Reorder inside Auth
    meta.reorder_item(Path::new("Auth"), 0, 1).expect("reorder");
    if let WorkspaceOrderItem::Folder { order, .. } = &meta.order[0] {
        assert_eq!(order[0].name(), "Signup.aura");
        assert_eq!(order[1].name(), "Login.aura");
    }

    // Rename
    meta.rename_item(Path::new("Auth/Login.aura"), "SignIn.aura")
        .expect("rename");
    if let WorkspaceOrderItem::Folder { order, .. } = &meta.order[0] {
        assert_eq!(order[1].name(), "SignIn.aura");
    }

    // Move from Auth to root
    meta.move_item(Path::new("Auth/SignIn.aura"), Path::new(""), 0)
        .expect("move");
    assert_eq!(meta.order[0].name(), "SignIn.aura");

    // Remove
    meta.remove_item(Path::new("Root.aura")).expect("remove");
    assert_eq!(meta.order.len(), 2);
}

#[test]
fn test_collection_settings_toml_roundtrip_and_ignored_by_reconcile() {
    use aura_core::model::InheritableSettings;
    use aura_sync::workspace_meta::{load_collection_settings, save_collection_settings};
    use std::fs;

    let tmp = tempdir().expect("tempdir");
    let root = tmp.path();
    fs::write(
        root.join("Ping.aura"),
        "version = \"1.0\"\nname = \"Ping\"\n",
    )
    .unwrap();

    assert_eq!(load_collection_settings(root), None);

    let settings = InheritableSettings {
        verify_ssl: Some(false),
        follow_redirects: None,
        max_redirects: Some(3),
        timeout_ms: Some(12000),
    };
    save_collection_settings(root, Some(&settings)).expect("save settings.toml");
    assert!(root.join("settings.toml").exists());

    let loaded = load_collection_settings(root).expect("load settings.toml");
    assert_eq!(loaded, settings);

    let meta = WorkspaceMetadata::reconcile_with_disk(root, None).expect("reconcile");
    assert_eq!(meta.order.len(), 1);
    assert_eq!(meta.order[0].name(), "Ping.aura");

    // Clearing settings removes settings.toml
    save_collection_settings(root, None).expect("clear settings.toml");
    assert!(!root.join("settings.toml").exists());
}

#[test]
fn test_scope_config_toml_roundtrip_legacy_compat_and_removal() {
    use aura_core::assertions::{AssertOperator, DeclarativeAssertion};
    use aura_core::model::{
        AuthConfig, HeaderItem, InheritableSettings, ParentScopeConfig, ScriptConfig,
    };
    use aura_sync::workspace_meta::{load_scope_config, save_scope_config};
    use std::collections::HashMap;

    let tmp = tempdir().expect("tempdir");
    let dir = tmp.path();

    // 1. Legacy [settings]-only settings.toml parses cleanly
    fs::write(
        dir.join("settings.toml"),
        "[settings]\nverify_ssl = false\ntimeout_ms = 5000\n",
    )
    .unwrap();
    let legacy = load_scope_config(dir).expect("legacy settings.toml should load");
    assert_eq!(legacy.settings.verify_ssl, Some(false));
    assert_eq!(legacy.settings.timeout_ms, Some(5000));
    assert!(legacy.auth.is_none());
    assert!(legacy.headers.is_empty());
    assert!(legacy.variables.is_empty());
    assert!(legacy.scripts.pre_request_enabled);
    assert!(legacy.scripts.post_response_enabled);
    assert!(legacy.scripts.tests_enabled);

    // 2. Full ParentScopeConfig roundtrip
    let mut vars = HashMap::new();
    vars.insert(
        "api_host".to_string(),
        "https://api.example.com".to_string(),
    );
    let mut disabled_vars = HashMap::new();
    disabled_vars.insert("old_key".to_string(), "old_val".to_string());

    let cfg = ParentScopeConfig {
        settings: InheritableSettings {
            verify_ssl: Some(true),
            follow_redirects: Some(false),
            max_redirects: Some(4),
            timeout_ms: Some(9000),
        },
        auth: Some(AuthConfig::Bearer {
            token: "scope-tok".to_string(),
        }),
        headers: vec![
            HeaderItem::new("X-Env", "staging"),
            HeaderItem::disabled("X-Muted", "off"),
        ],
        variables: vars,
        disabled_variables: disabled_vars,
        scripts: ScriptConfig {
            pre_request: "console.log('pre');".to_string(),
            pre_request_enabled: true,
            post_response: "console.log('post');".to_string(),
            post_response_enabled: false,
            tests: "describe('t', () => {});".to_string(),
            tests_enabled: true,
            assertions: vec![DeclarativeAssertion::new(
                "res.status",
                AssertOperator::Eq,
                "200",
            )],
        },
    };

    save_scope_config(dir, Some(&cfg)).expect("save full scope config");
    assert!(dir.join("settings.toml").exists());

    let reloaded = load_scope_config(dir).expect("reload full scope config");
    assert_eq!(reloaded, cfg);

    // 3. Empty/default config removes settings.toml
    save_scope_config(dir, Some(&ParentScopeConfig::default())).expect("clear with default");
    assert!(!dir.join("settings.toml").exists());
    assert_eq!(load_scope_config(dir), None);
}

#[test]
fn test_load_ancestor_scopes_walks_nested_folders() {
    use aura_core::model::{HeaderItem, ParentScopeConfig};
    use aura_sync::workspace_meta::{load_ancestor_scopes, save_scope_config};

    let tmp = tempdir().expect("tempdir");
    let col_root = tmp.path().join("MyAPI");
    let outer = col_root.join("Outer");
    let inner = outer.join("Inner");
    fs::create_dir_all(&inner).unwrap();
    let req_path = inner.join("GetUser.aura");
    fs::write(&req_path, "version = \"1.0\"\nname = \"GetUser\"\n").unwrap();

    let col_cfg = ParentScopeConfig {
        headers: vec![HeaderItem::new("X-Scope", "col")],
        ..Default::default()
    };
    let inner_cfg = ParentScopeConfig {
        headers: vec![HeaderItem::new("X-Scope", "inner")],
        ..Default::default()
    };

    save_scope_config(&col_root, Some(&col_cfg)).unwrap();
    // Outer has no settings.toml; Inner has one
    save_scope_config(&inner, Some(&inner_cfg)).unwrap();

    // Request under Inner sees [Collection, Inner] top-down
    let scopes_for_req = load_ancestor_scopes(&col_root, &req_path);
    assert_eq!(scopes_for_req.len(), 2);
    assert_eq!(scopes_for_req[0].0, "MyAPI");
    assert_eq!(scopes_for_req[0].1, col_root);
    assert_eq!(scopes_for_req[1].0, "Inner");
    assert_eq!(scopes_for_req[1].1, inner);

    // Folder Inner sees only [Collection] (Outer skipped since empty)
    let scopes_for_inner = load_ancestor_scopes(&col_root, &inner);
    assert_eq!(scopes_for_inner.len(), 1);
    assert_eq!(scopes_for_inner[0].0, "MyAPI");

    // Collection root sees none
    let scopes_for_col = load_ancestor_scopes(&col_root, &col_root);
    assert!(scopes_for_col.is_empty());
}

#[test]
fn test_reconcile_filters_mocks_and_non_request_files_keeps_requests_and_empty_folders() {
    let tmp = tempdir().expect("tempdir");
    let root = tmp.path();

    // Create mocks/ dir with a mock profile
    fs::create_dir_all(root.join("mocks")).unwrap();
    fs::write(
        root.join("mocks").join("default.toml"),
        "version = 1\nhost = \"127.0.0.1\"\nport = 18080\n\n[[routes]]\nmethod = \"GET\"\npath = \"/ping\"\nstatus = 200\n",
    )
    .unwrap();

    // Place a mock TOML directly in the collection root and inside a regular folder
    fs::write(
        root.join("stray_mock.toml"),
        "version = 1\nport = 18080\n[[routes]]\nmethod = \"GET\"\npath = \"/health\"\nstatus = 200\n",
    )
    .unwrap();

    // Place non-request files (.md, .json, unknown .toml)
    fs::write(root.join("README.md"), "# API Docs").unwrap();
    fs::write(root.join("extra.json"), "{}").unwrap();
    fs::write(root.join("notes.toml"), "title = \"Notes\"\n").unwrap();

    // Place valid .aura and .toml request files
    fs::write(root.join("Health.aura"), "version = \"1.0\"\nname = \"Health\"\n").unwrap();
    fs::write(
        root.join("GetUsers.toml"),
        "name = \"Get Users\"\nmethod = \"GET\"\nurl = \"https://api.example.com/users\"\n",
    )
    .unwrap();

    // Empty user folder should still be preserved
    fs::create_dir_all(root.join("EmptyFolder")).unwrap();

    // Existing metadata with stale mock entry should be pruned on reconcile
    let stale_existing = WorkspaceMetadata {
        version: 1,
        name: "Test".to_string(),
        order: vec![WorkspaceOrderItem::Request {
            name: "stray_mock.toml".to_string(),
        }],
    };

    let meta = WorkspaceMetadata::reconcile_with_disk(root, Some(stale_existing))
        .expect("reconcile");

    let names: Vec<&str> = meta.order.iter().map(|i| i.name()).collect();
    assert!(names.contains(&"Health.aura"));
    assert!(names.contains(&"GetUsers.toml"));
    assert!(names.contains(&"EmptyFolder"));
    assert!(!names.contains(&"mocks"));
    assert!(!names.contains(&"stray_mock.toml"));
    assert!(!names.contains(&"README.md"));
    assert!(!names.contains(&"extra.json"));
    assert!(!names.contains(&"notes.toml"));
}
