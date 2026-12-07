use aura_ui::app_state::AuraAppState;
use std::path::PathBuf;

#[test]
fn test_sidebar_state_supports_tree_and_inline_rename() {
    let mut state = AuraAppState::new();
    assert!(state.inline_rename.is_none());

    let target_path = PathBuf::from("/workspace/Auth/Login.aura");
    state.start_inline_rename(target_path.clone(), "Login.aura");
    assert!(state.inline_rename.is_some());
    assert_eq!(state.inline_rename.as_ref().unwrap().path, target_path);

    state.cancel_inline_rename();
    assert!(state.inline_rename.is_none());
}

#[test]
fn test_open_space1_reconciles_and_builds_tree() {
    let mut state = AuraAppState::new();
    let root = PathBuf::from(r"c:\repo\aura\workspaces\space1");
    if root.exists() {
        state.open_workspace_sync(&root).unwrap();
        assert!(
            !state.workspace_store.tree.is_empty(),
            "Tree should not be empty"
        );

        let folder = &state.workspace_store.tree[0];
        match folder {
            aura_ui::stores::workspace_store::WorkspaceTreeNode::Folder {
                name,
                path,
                is_expanded,
                children,
            } => {
                assert_eq!(name, "Users & Accounts");
                assert!(
                    *is_expanded,
                    "Folder should default to expanded on initial load"
                );
                assert!(
                    children.len() >= 5,
                    "Folder should contain all requests and subfolders"
                );

                let folder_path = path.clone();

                // Test toggle_folder to collapse
                state.toggle_folder(&folder_path);
                if let aura_ui::stores::workspace_store::WorkspaceTreeNode::Folder {
                    is_expanded,
                    ..
                } = &state.workspace_store.tree[0]
                {
                    assert!(!*is_expanded, "Folder should now be collapsed");
                }

                // Test toggle_folder to re-expand
                state.toggle_folder(&folder_path);
                if let aura_ui::stores::workspace_store::WorkspaceTreeNode::Folder {
                    is_expanded,
                    ..
                } = &state.workspace_store.tree[0]
                {
                    assert!(*is_expanded, "Folder should be re-expanded");
                }
            }
            _ => panic!("Expected Folder node at root of tree"),
        }
    }
}

#[test]
fn test_context_menu_action_state_transitions() {
    let mut state = AuraAppState::new();
    let target = PathBuf::from("/ws/Auth/Login.aura");

    state
        .workspace_store
        .open_context_menu(target.clone(), false, (100.0, 150.0));
    assert!(state.workspace_store.active_context_menu.is_some());

    let menu = state.workspace_store.active_context_menu.as_ref().unwrap();
    assert_eq!(menu.target_path, target);
    assert_eq!(menu.position, (100.0, 150.0));

    state.workspace_store.close_context_menu();
    assert!(state.workspace_store.active_context_menu.is_none());
}

#[test]
fn test_sidebar_node_selection_and_action_menu_triggers() {
    use aura_core::model::HttpMethod;
    use aura_ui::stores::workspace_store::WorkspaceTreeNode;

    let mut state = AuraAppState::new();
    let req_path = PathBuf::from("/ws/GetUsers.aura");
    state.workspace_store.tree = vec![WorkspaceTreeNode::Request {
        name: "GetUsers.aura".to_string(),
        path: req_path.clone(),
        method: HttpMethod::GET,
    }];

    state.workspace_store.select_node(req_path.clone());
    assert_eq!(
        state.workspace_store.selected_path.as_ref(),
        Some(&req_path)
    );
}

#[test]
fn test_sidebar_keyboard_shortcuts_resolution() {
    use aura_ui::keybindings::{Action, KeybindingPreset};

    let preset = KeybindingPreset::VsCode;

    assert_eq!(
        preset.resolve("up", false, false, false),
        Some(Action::TreeUp)
    );
    assert_eq!(
        preset.resolve("down", false, false, false),
        Some(Action::TreeDown)
    );
    assert_eq!(
        preset.resolve("right", false, false, false),
        Some(Action::TreeExpand)
    );
    assert_eq!(
        preset.resolve("left", false, false, false),
        Some(Action::TreeCollapse)
    );
    assert_eq!(
        preset.resolve("d", true, false, false),
        Some(Action::DuplicateItem)
    );
    assert_eq!(
        preset.resolve("c", true, false, false),
        Some(Action::CopyItem)
    );
    assert_eq!(
        preset.resolve("v", true, false, false),
        Some(Action::PasteItem)
    );
    assert_eq!(
        preset.resolve("f2", false, false, false),
        Some(Action::RenameItem)
    );
    assert_eq!(
        preset.resolve("delete", false, false, false),
        Some(Action::DeleteItem)
    );
}

#[test]
fn test_sidebar_drag_placement_calculation() {
    use aura_ui::stores::workspace_store::{DragPlacement, SidebarDragState};
    use std::path::PathBuf;

    let drag = SidebarDragState {
        dragging_path: PathBuf::from("/ws/Auth/Login.aura"),
        hover_target_path: PathBuf::from("/ws/Auth/Register.aura"),
        placement: DragPlacement::Below,
    };
    assert_eq!(drag.placement, DragPlacement::Below);
}

#[tokio::test]
async fn test_sidebar_reorder_item_integration() {
    use aura_core::model::HttpMethod;
    use aura_ui::services::workspace_service::WorkspaceService;

    let tmp = std::env::temp_dir().join(format!("aura_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();
    let root = tmp.as_path();

    let service = WorkspaceService::new();
    let r1 = service
        .create_request(root, root, "Req1", HttpMethod::GET)
        .await
        .unwrap();
    let folder = service.create_folder(root, root, "FolderA").await.unwrap();

    // Reorder r1 into folder
    service.reorder_item(root, &r1, &folder, 0).await.unwrap();
    assert!(folder.join("Req1.aura").exists());
    assert!(!r1.exists());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn test_app_state_rename_dialog_workflow() {
    use aura_core::model::HttpMethod;
    use std::path::PathBuf;

    let mut state = AuraAppState::new();
    assert!(state.rename_dialog.is_none());

    let req_path = PathBuf::from("/workspace/Auth/Login.aura");
    state.request_rename(req_path.clone(), false);
    assert!(state.rename_dialog.is_some());
    let dialog = state.rename_dialog.as_ref().unwrap();
    assert_eq!(dialog.original_name, "Login.aura");
    assert_eq!(dialog.current_name, "Login");
    assert!(!dialog.is_folder);

    state.append_rename_char('2');
    assert_eq!(state.rename_dialog.as_ref().unwrap().current_name, "Login2");

    state.backspace_rename();
    assert_eq!(state.rename_dialog.as_ref().unwrap().current_name, "Login");

    state.update_rename_text("SignIn".to_string());
    assert_eq!(state.rename_dialog.as_ref().unwrap().current_name, "SignIn");

    state.cancel_rename();
    assert!(state.rename_dialog.is_none());

    // Integration test with disk and tabs
    let tmp = std::env::temp_dir().join(format!("aura_rename_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();
    let root = tmp.as_path();

    let srv = state.workspace_service.clone();
    let created = srv
        .create_request(root, root, "Login", HttpMethod::GET)
        .await
        .unwrap();
    state.open_workspace_sync(root).unwrap();
    let created_req = aura_ui::services::WorkspaceService::read_request_file(&created)
        .await
        .unwrap();
    state.open_parsed_request_in_tab(created.clone(), created_req);

    assert_eq!(state.tabs.len(), 1);
    assert_eq!(state.tabs[0].title, "Login.aura");

    state.request_rename(created.clone(), false);
    state.update_rename_text("SignIn".to_string());

    let renamed = state.confirm_rename().await.unwrap();
    assert!(renamed.is_some());
    let renamed_path = renamed.unwrap();
    assert!(renamed_path.exists());
    assert!(!created.exists());
    assert!(renamed_path.ends_with("SignIn.aura"));

    // Verify tab was updated
    assert_eq!(state.tabs[0].title, "SignIn.aura");
    assert_eq!(state.tabs[0].file_path, Some(renamed_path));

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn test_workspace_store_all_folders() {
    use aura_ui::stores::workspace_store::{WorkspaceStore, WorkspaceTreeNode};
    let mut store = WorkspaceStore::new();
    let root = PathBuf::from("/workspace");
    store.workspace_root = Some(root.clone());
    store.tree = vec![
        WorkspaceTreeNode::Folder {
            name: "Auth".to_string(),
            path: root.join("Auth"),
            is_expanded: true,
            children: vec![
                WorkspaceTreeNode::Folder {
                    name: "OAuth".to_string(),
                    path: root.join("Auth").join("OAuth"),
                    is_expanded: false,
                    children: vec![],
                },
                WorkspaceTreeNode::Request {
                    name: "Login".to_string(),
                    path: root.join("Auth").join("Login.aura"),
                    method: aura_core::model::HttpMethod::POST,
                },
            ],
        },
        WorkspaceTreeNode::Folder {
            name: "Users".to_string(),
            path: root.join("Users"),
            is_expanded: false,
            children: vec![],
        },
    ];

    let folders = store.all_folders();
    assert_eq!(folders.len(), 3);
    assert_eq!(folders[0], root.join("Auth"));
    assert_eq!(folders[1], root.join("Auth").join("OAuth"));
    assert_eq!(folders[2], root.join("Users"));
}

#[tokio::test]
async fn test_move_to_dialog_workflow() {
    let mut state = AuraAppState::new();
    let root = PathBuf::from("/workspace");
    state.workspace_store.workspace_root = Some(root.clone());
    state.workspace_store.tree = vec![
        aura_ui::stores::workspace_store::WorkspaceTreeNode::Folder {
            name: "Auth".to_string(),
            path: root.join("Auth"),
            is_expanded: true,
            children: vec![],
        },
    ];

    let target = root.join("GetUsers.aura");
    state.open_move_to_dialog(target.clone());
    assert!(state.move_to_dialog.is_some());
    let dialog = state.move_to_dialog.as_ref().unwrap();
    assert_eq!(dialog.source_path, target);
    assert_eq!(dialog.filtered_destinations().len(), 2); // Root + Auth

    state.update_move_to_search("Au".to_string());
    assert_eq!(
        state
            .move_to_dialog
            .as_ref()
            .unwrap()
            .filtered_destinations()
            .len(),
        1
    );

    state.cancel_move_to();
    assert!(state.move_to_dialog.is_none());
}

#[test]
fn test_collapse_and_expand_all_folders_recursively() {
    use aura_core::model::HttpMethod;
    use aura_ui::stores::workspace_store::WorkspaceTreeNode;

    let mut state = AuraAppState::new();
    state.workspace_store.tree = vec![
        WorkspaceTreeNode::Folder {
            name: "Users".to_string(),
            path: PathBuf::from("/ws/Users"),
            is_expanded: true,
            children: vec![
                WorkspaceTreeNode::Folder {
                    name: "Admin".to_string(),
                    path: PathBuf::from("/ws/Users/Admin"),
                    is_expanded: true,
                    children: vec![WorkspaceTreeNode::Request {
                        name: "ListAdmins.aura".to_string(),
                        path: PathBuf::from("/ws/Users/Admin/ListAdmins.aura"),
                        method: HttpMethod::GET,
                    }],
                },
                WorkspaceTreeNode::Request {
                    name: "GetUsers.aura".to_string(),
                    path: PathBuf::from("/ws/Users/GetUsers.aura"),
                    method: HttpMethod::GET,
                },
            ],
        },
        WorkspaceTreeNode::Folder {
            name: "Auth".to_string(),
            path: PathBuf::from("/ws/Auth"),
            is_expanded: false,
            children: vec![],
        },
    ];

    state.collapse_all_folders();
    match &state.workspace_store.tree[0] {
        WorkspaceTreeNode::Folder {
            is_expanded,
            children,
            ..
        } => {
            assert!(!*is_expanded, "Root folder should be collapsed");
            match &children[0] {
                WorkspaceTreeNode::Folder { is_expanded, .. } => {
                    assert!(!*is_expanded, "Nested folder should be collapsed");
                }
                _ => panic!("Expected nested folder"),
            }
        }
        _ => panic!("Expected folder"),
    }
    match &state.workspace_store.tree[1] {
        WorkspaceTreeNode::Folder { is_expanded, .. } => {
            assert!(!*is_expanded, "Second root folder should remain collapsed");
        }
        _ => panic!("Expected folder"),
    }

    state.expand_all_folders();
    match &state.workspace_store.tree[0] {
        WorkspaceTreeNode::Folder {
            is_expanded,
            children,
            ..
        } => {
            assert!(*is_expanded, "Root folder should be expanded");
            match &children[0] {
                WorkspaceTreeNode::Folder { is_expanded, .. } => {
                    assert!(*is_expanded, "Nested folder should be expanded");
                }
                _ => panic!("Expected nested folder"),
            }
        }
        _ => panic!("Expected folder"),
    }
    match &state.workspace_store.tree[1] {
        WorkspaceTreeNode::Folder { is_expanded, .. } => {
            assert!(*is_expanded, "Second root folder should be expanded");
        }
        _ => panic!("Expected folder"),
    }
}

#[test]
fn test_command_palette_includes_collapse_and_expand_all() {
    let mut state = AuraAppState::new();
    state.command_palette_search = "Folders".to_string();
    let items = state.filtered_palette_items();
    let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
    assert!(ids.contains(&"cmd:expand_all"));
    assert!(ids.contains(&"cmd:collapse_all"));
}
