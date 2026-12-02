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

        type MenuGroup<'a> = (TopMenuKind, &'a str, Vec<(&'a str, String)>);
        let menus: Vec<MenuGroup<'_>> = vec![
            (TopMenuKind::File, "File", file_items),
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
                .map(|(id, l)| (id, l.to_string()))
                .collect(),
            ),
            (TopMenuKind::View, "View", view_items),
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
                .map(|(id, l)| (id, l.to_string()))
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
                .map(|(id, l)| (id, l.to_string()))
                .collect(),
            ),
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
                .map(|(id, l)| (id, l.to_string()))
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
                                |(idx, (cmd_id, label))| {
                                    let cmd = cmd_id.to_string();
                                    ListItem::new(ElementId::NamedInteger(
                                        format!("menu-item-{title}").into(),
                                        idx as u64,
                                    ))
                                    .px_2()
                                    .py_1()
                                    .rounded(cx.theme().radius)
                                    .on_click(cx.listener(move |this, _, _window, cx| {
                                        this.execute_app_command(&cmd, cx);
                                    }))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().foreground)
                                            .child(label),
                                    )
                                },
                            ));
                        el.child(deferred(dropdown).with_priority(2))
                    }),
            );
        }
        bar
    }
}
