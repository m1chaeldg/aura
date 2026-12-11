use aura_ui::app_state::AuraAppState;
use aura_ui::stores::{EditorTab, ResponseBodyMode, ResponseTab};

#[test]
fn test_app_state_editor_and_response_tab_switching() {
    let mut state = AuraAppState::new();
    assert_eq!(state.active_editor_tab, EditorTab::Params);
    assert_eq!(state.active_response_tab, ResponseTab::Body);
    assert_eq!(state.active_body_mode, ResponseBodyMode::Pretty);

    state.set_editor_tab(EditorTab::Headers);
    assert_eq!(state.active_editor_tab, EditorTab::Headers);

    state.set_editor_tab(EditorTab::Body);
    assert_eq!(state.active_editor_tab, EditorTab::Body);

    state.set_response_tab(ResponseTab::Console);
    assert_eq!(state.active_response_tab, ResponseTab::Console);

    state.toggle_response_body_mode();
    assert_eq!(state.active_body_mode, ResponseBodyMode::Compress);
    state.toggle_response_body_mode();
    assert_eq!(state.active_body_mode, ResponseBodyMode::Raw);
}

#[test]
fn test_tab_close_aborts_in_flight_request() {
    let mut state = AuraAppState::new();
    state.new_request();
    let tab_id = state.tabs[0].id.clone();

    let token = state.execution_service.cancellation_token();
    assert!(!token.is_cancelled());

    // Closing tab cancels the token
    state.close_tab(&tab_id);
    assert!(token.is_cancelled());
}

#[test]
fn test_top_menu_and_env_dropdown_toggles() {
    use aura_ui::app_state::TopMenuKind;

    let mut state = AuraAppState::new();
    assert_eq!(state.open_top_menu, None);
    state.toggle_top_menu(TopMenuKind::Tools);
    assert_eq!(state.open_top_menu, Some(TopMenuKind::Tools));
    state.toggle_top_menu(TopMenuKind::Tools);
    assert_eq!(state.open_top_menu, None);

    state.toggle_top_menu(TopMenuKind::File);
    assert_eq!(state.open_top_menu, Some(TopMenuKind::File));
    state.close_top_menu();
    assert_eq!(state.open_top_menu, None);

    assert!(!state.is_env_dropdown_open);
    state.toggle_env_dropdown();
    assert!(state.is_env_dropdown_open);
    state.close_env_dropdown();
    assert!(!state.is_env_dropdown_open);
}

#[test]
fn test_tab_pin_close_other_and_close_all() {
    let mut state = AuraAppState::new();
    state.tabs.clear();
    state.new_request();
    state.new_request();
    state.new_request();
    assert_eq!(state.tabs.len(), 3);

    let _id0 = state.tabs[0].id.clone();
    let id1 = state.tabs[1].id.clone();
    let id2 = state.tabs[2].id.clone();

    // Pin the third tab: it should move to index 0 (left of unpinned tabs) and stay active
    state.select_tab(2);
    assert_eq!(state.toggle_pin_tab(&id2), Some(true));
    assert_eq!(state.tabs[0].id, id2);
    assert!(state.tabs[0].is_pinned);
    assert_eq!(state.active_tab_index, 0);

    // Close Other keeping id1: id2 (pinned) and id1 (kept) remain; id0 is closed
    state.close_other_tabs(&id1);
    let remaining_ids: Vec<&str> = state.tabs.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(remaining_ids, vec![id2.as_str(), id1.as_str()]);
    assert_eq!(state.tabs[state.active_tab_index].id, id1);

    // Close All: only pinned tab id2 remains
    state.close_all_tabs();
    assert_eq!(state.tabs.len(), 1);
    assert_eq!(state.tabs[0].id, id2);
    assert!(state.tabs[0].is_pinned);

    // Unpin id2 and close it explicitly
    assert_eq!(state.toggle_pin_tab(&id2), Some(false));
    assert!(!state.tabs[0].is_pinned);
    state.close_tab(&id2);
    assert!(state.tabs.is_empty());
}

#[test]
fn test_tab_resolved_disk_path() {
    use aura_core::model::{AuraRequest, HttpMethod, ParentScopeConfig};
    use aura_ui::stores::{TabKind, WorkspaceTab};
    use std::path::PathBuf;

    let mut req_tab = WorkspaceTab::new(AuraRequest::new("Unsaved", HttpMethod::GET, ""));
    assert_eq!(req_tab.resolved_disk_path(), None);

    req_tab.file_path = Some(PathBuf::from("collection/users.aura"));
    assert_eq!(
        req_tab.resolved_disk_path(),
        Some(PathBuf::from("collection/users.aura"))
    );

    let scope_tab = WorkspaceTab::from_scope_config(
        TabKind::FolderScope {
            path: PathBuf::from("collection/auth"),
            collection_root: PathBuf::from("collection"),
        },
        "auth".to_string(),
        &ParentScopeConfig::default(),
    );
    assert_eq!(
        scope_tab.resolved_disk_path(),
        Some(PathBuf::from("collection/auth"))
    );
}

#[test]
fn test_mock_server_tab_singleton_and_close() {
    use aura_ui::stores::{TabKind, WorkspaceTab};

    let mock_tab = WorkspaceTab::new_mock_server();
    assert!(mock_tab.is_mock_server_tab());
    assert!(!mock_tab.is_scope_tab());
    assert_eq!(mock_tab.kind, TabKind::MockServer);
    assert_eq!(mock_tab.resolved_disk_path(), None);

    let mut state = AuraAppState::new();
    state.new_request();
    let initial_tabs = state.tabs.len();
    state.open_mock_workspace();
    assert_eq!(state.tabs.len(), initial_tabs + 1);
    let mock_idx = state.active_tab_index;
    assert!(state.tabs[mock_idx].is_mock_server_tab());

    // Switching back to a request tab and re-opening Mock Server focuses the existing tab
    state.select_tab(0);
    assert!(!state.active_tab().unwrap().is_mock_server_tab());

    state.open_mock_workspace();
    assert_eq!(state.tabs.len(), initial_tabs + 1);
    assert_eq!(state.active_tab_index, mock_idx);
    assert!(state.active_tab().unwrap().is_mock_server_tab());

    // Closing the Mock Server tab leaves existing request tabs intact
    let mock_id = state.tabs[mock_idx].id.clone();
    state.close_tab(&mock_id);
    assert_eq!(state.tabs.len(), initial_tabs);
    assert!(state.tabs.iter().all(|t| !t.is_mock_server_tab()));
}
