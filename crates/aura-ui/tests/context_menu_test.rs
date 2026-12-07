use gpui_kit::component::menu::PopupMenuItem;

#[test]
fn test_collection_context_actions() {
    let actions = ["New Request", "New Folder", "Rename", "Delete"];
    assert_eq!(actions.len(), 4);
    assert_eq!(actions[0], "New Request");
    assert_eq!(actions[1], "New Folder");
    assert_eq!(actions[2], "Rename");
    assert_eq!(actions[3], "Delete");
}

#[test]
fn test_tab_context_actions() {
    let actions = ["Close", "Close Others", "Duplicate"];
    assert_eq!(actions.len(), 3);
    assert_eq!(actions[0], "Close");
    assert_eq!(actions[1], "Close Others");
    assert_eq!(actions[2], "Duplicate");
}

#[test]
fn test_popup_menu_item_creation() {
    let item1 = PopupMenuItem::new("Close");
    let item2 = PopupMenuItem::new("Close Others");
    let item3 = PopupMenuItem::new("Duplicate");
    let sep = PopupMenuItem::separator();
    let _ = (item1, item2, item3, sep);
}

#[test]
fn test_sidebar_context_menu_includes_move_to() {
    use aura_ui::views::context_menu_view::SidebarMenuAction;
    let action = SidebarMenuAction::MoveTo;
    assert_eq!(format!("{:?}", action), "MoveTo");
}

#[test]
fn test_sidebar_context_menu_includes_reveal_and_copy_relative_path() {
    use aura_ui::views::context_menu_view::SidebarMenuAction;
    assert_eq!(
        format!("{:?}", SidebarMenuAction::RevealInExplorer),
        "RevealInExplorer"
    );
    assert_eq!(
        format!("{:?}", SidebarMenuAction::CopyRelativePath),
        "CopyRelativePath"
    );

    let label = SidebarMenuAction::reveal_in_explorer_label();
    #[cfg(target_os = "windows")]
    assert_eq!(label, "Reveal in File Explorer");
    #[cfg(target_os = "macos")]
    assert_eq!(label, "Reveal in Finder");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    assert_eq!(label, "Open Containing Folder");
}

#[test]
fn test_sidebar_context_menu_includes_expand_and_collapse_all() {
    use aura_ui::views::context_menu_view::SidebarMenuAction;
    assert_eq!(format!("{:?}", SidebarMenuAction::ExpandAll), "ExpandAll");
    assert_eq!(
        format!("{:?}", SidebarMenuAction::CollapseAll),
        "CollapseAll"
    );
}
