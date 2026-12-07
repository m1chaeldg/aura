use super::super::AuraWorkspaceView;
use crate::app_state::TopMenuKind;
use crate::keybindings::Action;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable, ThemeStyled as _};

impl AuraWorkspaceView {
    pub(in super::super) fn render_top_menu_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let preset = self.state.keybinding_preset;
        let file_items = vec![
            (
                "cmd:new_request",
                format!(
                    "New Request ({})",
                    preset.primary_shortcut(Action::NewRequest)
                ),
            ),
            (
                "cmd:save_request",
                format!(
                    "Save Request ({})",
                    preset.primary_shortcut(Action::SaveRequest)
                ),
            ),
            (
                "cmd:close_tab",
                format!(
                    "Close Active Tab ({})",
                    preset.primary_shortcut(Action::CloseActiveTab)
                ),
            ),
            ("cmd:export_code", "Export Code...".to_string()),
        ];
        let view_items = vec![
            ("cmd:toggle_sidebar", "Toggle Sidebar".to_string()),
            ("cmd:expand_all", "Expand All Folders".to_string()),
            ("cmd:collapse_all", "Collapse All Folders".to_string()),
            (
                "cmd:toggle_layout",
                format!(
                    "Toggle Split Orientation ({})",
                    preset.primary_shortcut(Action::ToggleLayout)
                ),
            ),
            (
                "cmd:reset_divider",
                format!(
                    "Reset Split 50/50 ({})",
                    preset.primary_shortcut(Action::ResetDivider)
                ),
            ),
            (
                "cmd:toggle_logs",
                format!(
                    "Toggle Diagnostic Logs ({})",
                    preset.primary_shortcut(Action::ToggleLogViewer)
                ),
            ),
        ];

        let active_tab = self.state.tabs.get(self.state.active_tab_index);
        let has_active_tab = active_tab.is_some();
        let is_active_pinned = active_tab.is_some_and(|t| t.is_pinned);
        let has_active_path = active_tab.is_some_and(|t| t.resolved_disk_path().is_some());
        let window_items: Vec<(&str, String, bool)> = vec![
            (
                "cmd:window_close",
                format!(
                    "Close ({})",
                    preset.primary_shortcut(Action::CloseActiveTab)
                ),
                !has_active_tab,
            ),
            (
                "cmd:window_close_other",
                "Close Other".to_string(),
                !has_active_tab,
            ),
            (
                "cmd:window_close_all",
                "Close All".to_string(),
                !has_active_tab,
            ),
            (
                "cmd:window_toggle_pin",
                if is_active_pinned {
                    "Unpin".to_string()
                } else {
                    "Pin".to_string()
                },
                !has_active_tab,
            ),
            (
                "cmd:window_copy_path",
                "Copy Path".to_string(),
                !has_active_path,
            ),
            (
                "cmd:window_copy_relative_path",
                "Copy Relative Path".to_string(),
                !has_active_path,
            ),
            (
                "cmd:window_reveal_in_explorer",
                crate::views::SidebarMenuAction::reveal_in_explorer_label().to_string(),
                !has_active_path,
            ),
        ];

        type MenuGroup<'a> = (TopMenuKind, &'a str, Vec<(&'a str, String, bool)>);
        let to_enabled = |items: Vec<(&'static str, String)>| -> Vec<(&'static str, String, bool)> {
            items.into_iter().map(|(id, l)| (id, l, false)).collect()
        };
        let menus: Vec<MenuGroup<'_>> = vec![
            (TopMenuKind::File, "File", to_enabled(file_items)),
            (
                TopMenuKind::Workspace,
                "Workspace",
                [
                    ("cmd:new_workspace", "New Managed Workspace"),
                    ("cmd:open_workspace_file", "Open Workspace File..."),
                    ("cmd:save_workspace_as", "Save Workspace As..."),
                    ("cmd:open_workspace", "Open Workspace Folder..."),
                    ("cmd:add_collection", "Add Existing Collection Folder..."),
                    ("cmd:create_collection", "Create New Collection Folder..."),
                    ("cmd:new_environment", "New Environment..."),
                    ("cmd:import", "Import Bruno / Postman / cURL..."),
                    ("cmd:import_wsdl", "Import WSDL..."),
                    ("cmd:git_sync", "Git Status & Sync"),
                ]
                .into_iter()
                .map(|(id, l)| (id, l.to_string(), false))
                .collect(),
            ),
            (TopMenuKind::View, "View", to_enabled(view_items)),
            (
                TopMenuKind::Tools,
                "Tools",
                [
                    ("cmd:cookies", "Cookie Jar Manager"),
                    ("cmd:proxy", "Global Proxy Settings"),
                    ("cmd:capture_proxy", "Capture Proxy & Interceptor"),
                    ("cmd:mock_server", "Mock Server..."),
                    ("cmd:security_vault", "Security Vaults & mTLS"),
                    ("cmd:load_tester", "Load Tester"),
                    ("cmd:settings", "Settings & Auto-Update..."),
                ]
                .into_iter()
                .map(|(id, l)| (id, l.to_string(), false))
                .collect(),
            ),
            (
                TopMenuKind::Ai,
                "AI",
                [
                    ("cmd:ai_toggle", "Toggle AI Assistant"),
                    ("cmd:ai_discover", "Discover Local CLIs..."),
                    ("cmd:ai_settings", "AI & Agent Settings..."),
                ]
                .into_iter()
                .map(|(id, l)| (id, l.to_string(), false))
                .collect(),
            ),
            (TopMenuKind::Window, "Window", window_items),
            (
                TopMenuKind::Help,
                "Help",
                [
                    ("cmd:help", "Help & Quick Reference"),
                    ("cmd:open_docs", "Documentation (GitHub)..."),
                    ("cmd:open_repo", "GitHub Repository..."),
                    ("cmd:check_updates", "Check for Updates..."),
                    ("cmd:about", "About Aura & Version"),
                ]
                .into_iter()
                .map(|(id, l)| (id, l.to_string(), false))
                .collect(),
            ),
        ];

        let mut bar = h_flex().gap_0p5();
        for (kind, title, items) in menus {
            let is_open = self.state.open_top_menu == Some(kind);
            let btn_id = format!("top-menu-{title}");
            let menu_id = format!("top-menu-dropdown-{title}");
            bar = bar.child(
                div()
                    .relative()
                    .child({
                        let btn = Button::new(SharedString::from(btn_id))
                            .label(title)
                            .xsmall()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, _window, cx| {
                                this.state.toggle_top_menu(kind);
                                cx.notify();
                            }));
                        if is_open {
                            btn.primary()
                        } else {
                            btn.ghost()
                        }
                    })
                    .when(is_open, |el| {
                        let dropdown = div()
                            .id(SharedString::from(menu_id))
                            .popover_style(cx)
                            .absolute()
                            .top_full()
                            .left_0()
                            .mt_1()
                            .w(px(260.))
                            .p_1()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .on_mouse_down_out(cx.listener(|this, _, _window, cx| {
                                this.state.close_top_menu();
                                cx.notify();
                            }))
                            .children(items.into_iter().enumerate().map(
                                |(idx, (cmd_id, label, is_disabled))| {
                                    let cmd = cmd_id.to_string();
                                    let fg = if is_disabled {
                                        cx.theme().muted_foreground.opacity(0.5)
                                    } else {
                                        cx.theme().foreground
                                    };
                                    let mut item = ListItem::new(ElementId::NamedInteger(
                                        format!("menu-item-{title}").into(),
                                        idx as u64,
                                    ))
                                    .disabled(is_disabled)
                                    .px_2()
                                    .py_1()
                                    .rounded(cx.theme().radius)
                                    .child(div().text_xs().text_color(fg).child(label));
                                    if !is_disabled {
                                        item = item.on_click(cx.listener(
                                            move |this, _, _window, cx| {
                                                this.execute_app_command(&cmd, cx);
                                            },
                                        ));
                                    }
                                    item
                                },
                            ));
                        el.child(deferred(dropdown).with_priority(2))
                    }),
            );
        }
        bar
    }
}
