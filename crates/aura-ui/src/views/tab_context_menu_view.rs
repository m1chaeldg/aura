use crate::app_state::AuraAppState;
use crate::theme::icon;
use crate::views::SidebarMenuAction;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::separator::Separator;
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable as _, ThemeStyled as _};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabMenuAction {
    Close,
    CloseOther,
    CloseAll,
    TogglePin,
    CopyPath,
    CopyRelativePath,
    RevealInExplorer,
}

pub struct TabContextMenuView;

impl TabContextMenuView {
    pub fn render<V: 'static>(
        state: &AuraAppState,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, TabMenuAction, &mut Window, &mut Context<V>) + 'static + Copy,
        on_dismiss: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        let menu_state = state.active_tab_context_menu.as_ref();
        let (pos_x, pos_y) = menu_state.map(|m| m.position).unwrap_or((100.0, 100.0));
        let target_tab = menu_state.and_then(|m| state.tabs.iter().find(|t| t.id == m.tab_id));
        let is_pinned = target_tab.is_some_and(|t| t.is_pinned);
        let has_path = target_tab.is_some_and(|t| t.resolved_disk_path().is_some());

        div()
            .id("tab-context-menu-backdrop")
            .absolute()
            .inset_0()
            .on_click(cx.listener(move |this, _, window, cx| {
                on_dismiss(this, window, cx);
            }))
            .child(
                div()
                    .id("tab-context-menu-popup")
                    .popover_style(cx)
                    .absolute()
                    .left(px(pos_x))
                    .top(px(pos_y))
                    .w(px(210.0))
                    .p_1()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(Self::render_menu_item(
                        "Close",
                        IconName::X,
                        false,
                        TabMenuAction::Close,
                        cx,
                        on_action,
                    ))
                    .child(Self::render_menu_item(
                        "Close Other",
                        IconName::X,
                        false,
                        TabMenuAction::CloseOther,
                        cx,
                        on_action,
                    ))
                    .child(Self::render_menu_item(
                        "Close All",
                        IconName::X,
                        false,
                        TabMenuAction::CloseAll,
                        cx,
                        on_action,
                    ))
                    .child(Separator::horizontal().my_1())
                    .child(Self::render_menu_item(
                        if is_pinned { "Unpin" } else { "Pin" },
                        if is_pinned {
                            IconName::PinOff
                        } else {
                            IconName::Pin
                        },
                        false,
                        TabMenuAction::TogglePin,
                        cx,
                        on_action,
                    ))
                    .child(Separator::horizontal().my_1())
                    .child(Self::render_menu_item(
                        "Copy Path",
                        IconName::Copy,
                        !has_path,
                        TabMenuAction::CopyPath,
                        cx,
                        on_action,
                    ))
                    .child(Self::render_menu_item(
                        "Copy Relative Path",
                        IconName::Copy,
                        !has_path,
                        TabMenuAction::CopyRelativePath,
                        cx,
                        on_action,
                    ))
                    .child(Self::render_menu_item(
                        SidebarMenuAction::reveal_in_explorer_label(),
                        IconName::FolderOpen,
                        !has_path,
                        TabMenuAction::RevealInExplorer,
                        cx,
                        on_action,
                    )),
            )
    }

    fn render_menu_item<V: 'static>(
        label: &'static str,
        icon_name: IconName,
        is_disabled: bool,
        action: TabMenuAction,
        cx: &mut Context<V>,
        on_action: impl Fn(&mut V, TabMenuAction, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        let fg = if is_disabled {
            cx.theme().muted_foreground.opacity(0.5)
        } else {
            cx.theme().popover_foreground
        };

        let mut item = ListItem::new(ElementId::Name(format!("tab-menu-{label}").into()))
            .disabled(is_disabled)
            .px_2()
            .py_1()
            .rounded(cx.theme().radius)
            .text_xs()
            .child(
                h_flex()
                    .gap_2()
                    .text_color(fg)
                    .child(icon(icon_name).xsmall())
                    .child(label),
            );

        if !is_disabled {
            item = item.on_click(cx.listener(move |this, _, window, cx| {
                on_action(this, action, window, cx);
            }));
        }

        item
    }
}
