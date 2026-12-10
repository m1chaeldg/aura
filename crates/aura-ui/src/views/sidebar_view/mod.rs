//! Sidebar View: Displays workspace collections, folders, and request items using gpui_kit TreeView.

mod environments;
mod folder_item;
mod history_panel;
mod request_item;
mod tree_builder;

pub use history_panel::SidebarHistoryAction;

use crate::app_state::{AuraAppState, SidebarMode};
use gpui::prelude::FluentBuilder;
use crate::stores::workspace_store::DragPlacement;
use crate::theme::icon;
use aura_core::model::HttpMethod;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::collapsible::Collapsible;
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::input::InputState;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::sidebar::{SidebarFooter, SidebarHeader};
use gpui_kit::component::tree::{tree, TreeEntry, TreeItem, TreeState};
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone)]
pub enum SidebarNodeMeta {
    Folder {
        name: String,
        path: std::path::PathBuf,
        is_expanded: bool,
    },
    Request {
        name: String,
        method: HttpMethod,
        col_id: String,
        req_id_or_path: String,
        disk_path: Option<std::path::PathBuf>,
    },
}

#[derive(Debug, Clone)]
pub enum SidebarEnvAction {
    New,
    Paste,
    Edit(String),
    Activate(String),
    Duplicate(String),
    Copy(String),
    Delete(String),
}

pub struct SidebarView;

impl SidebarView {
    /// Converts workspace tree or collections into `gpui_kit` `TreeItem`s and metadata map.
    pub fn build_tree_items(
        state: &AuraAppState,
    ) -> (Vec<TreeItem>, HashMap<String, SidebarNodeMeta>) {
        tree_builder::build_tree_items(state)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render<V: 'static>(
        state: &AuraAppState,
        tree_state: &Entity<TreeState>,
        node_meta: Rc<HashMap<String, SidebarNodeMeta>>,
        inline_rename_input: Option<&Entity<InputState>>,
        history_search_input: Option<&Entity<InputState>>,
        cx: &mut Context<V>,
        on_select: impl Fn(&mut V, &str, &str, &mut Window, &mut Context<V>) + 'static + Copy,
        on_new: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static + Copy,
        on_add_collection: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static + Copy,
        on_toggle_folder: impl Fn(&mut V, &std::path::Path, &mut Window, &mut Context<V>)
            + 'static
            + Copy,
        on_set_all_expanded: impl Fn(&mut V, bool, &mut Window, &mut Context<V>) + 'static + Copy,
        on_context_menu: impl Fn(&mut V, &std::path::Path, bool, (f32, f32), &mut Window, &mut Context<V>)
            + 'static
            + Copy,
        on_new_in_folder: impl Fn(&mut V, &std::path::Path, &mut Window, &mut Context<V>)
            + 'static
            + Copy,
        on_duplicate: impl Fn(&mut V, &std::path::Path, &mut Window, &mut Context<V>) + 'static + Copy,
        on_drop_item: impl Fn(
                &mut V,
                &std::path::Path,
                &std::path::Path,
                DragPlacement,
                &mut Window,
                &mut Context<V>,
            )
            + 'static
            + Copy,
        on_env_action: impl Fn(&mut V, SidebarEnvAction, &mut Window, &mut Context<V>) + 'static + Copy,
        on_set_mode: impl Fn(&mut V, SidebarMode, &mut Window, &mut Context<V>) + 'static + Copy,
        on_history_action: impl Fn(&mut V, SidebarHistoryAction, &mut Window, &mut Context<V>)
            + 'static
            + Copy,
    ) -> impl IntoElement {
        let sidebar_bg = cx.theme().sidebar;
        let sidebar_border = cx.theme().sidebar_border;
        let text_muted = cx.theme().muted_foreground;
        let green_color = cx.theme().success;
        let primary_color = cx.theme().primary;

        let is_empty = state.workspace_store.tree.is_empty() && state.collections.is_empty();

        let workspace_title = if !state.workspace_store.workspace_name.trim().is_empty() {
            state.workspace_store.workspace_name.clone()
        } else {
            state
                .workspace_store
                .metadata
                .as_ref()
                .map(|m| m.name.clone())
                .unwrap_or_else(|| {
                    if !state.collections.is_empty() {
                        format!("COLLECTIONS ({})", state.collections.len())
                    } else {
                        "WORKSPACE".to_string()
                    }
                })
        };

        let root_for_drop = state.workspace_store.workspace_root.clone();

        let mut header_div = div()
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(text_muted)
                    .truncate()
                    .child(workspace_title),
            )
            .child(
                h_flex()
                    .gap_0p5()
                    .child(
                        Button::new("sidebar-add-col-btn")
                            .label("+ Col")
                            .xsmall()
                            .ghost()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_add_collection(this, window, cx);
                            })),
                    )
                    .child(
                        Button::new("sidebar-new-btn")
                            .label("+ Req")
                            .xsmall()
                            .ghost()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                on_new(this, window, cx);
                            })),
                    ),
            );

        if let Some(root_path) = root_for_drop {
            header_div = header_div.on_drop(cx.listener(
                move |this, payload: &crate::app_state::DragItemPayload, window, cx| {
                    if payload.path != root_path {
                        on_drop_item(
                            this,
                            &payload.path,
                            &root_path,
                            DragPlacement::Inside,
                            window,
                            cx,
                        );
                    }
                },
            ));
        }

        let content_el: AnyElement = if is_empty {
            Empty::new()
                .header(EmptyHeader::new().description(
                    EmptyDescription::new().child("No requests or collections in workspace."),
                ))
                .into_any_element()
        } else {
            let view_entity = cx.entity().clone();
            let selected_path = state.workspace_store.selected_path.clone();
            let rename_path = state.inline_rename.as_ref().map(|r| r.path.clone());
            let rename_input_cloned = inline_rename_input.cloned();
            let drag_state = state.workspace_store.drag_state.clone();
            let collection_roots: std::collections::HashSet<std::path::PathBuf> = state
                .workspace_store
                .linked_collections
                .iter()
                .map(|c| c.root_path.clone())
                .collect();

            tree(
                tree_state,
                move |ix, entry: &TreeEntry, is_selected, _window, _app| {
                    let id_str = entry.item().id.as_ref();
                    let depth = entry.depth();
                    let padding_left = px(8.0 + (depth as f32 * 12.0));
                    let meta_entry = node_meta.get(id_str).cloned();

                    match meta_entry {
                        Some(SidebarNodeMeta::Folder {
                            name,
                            path,
                            is_expanded,
                        }) => folder_item::render_folder_item(
                            ix,
                            padding_left,
                            name,
                            path,
                            is_expanded,
                            is_selected,
                            &selected_path,
                            &rename_path,
                            &rename_input_cloned,
                            &drag_state,
                            &collection_roots,
                            &view_entity,
                            primary_color,
                            text_muted,
                            on_toggle_folder,
                            on_context_menu,
                            on_new_in_folder,
                            on_drop_item,
                        ),
                        Some(SidebarNodeMeta::Request {
                            name,
                            method,
                            col_id,
                            req_id_or_path,
                            disk_path,
                        }) => request_item::render_request_item(
                            ix,
                            padding_left,
                            name,
                            method,
                            col_id,
                            req_id_or_path,
                            disk_path,
                            is_selected,
                            &selected_path,
                            &rename_path,
                            &rename_input_cloned,
                            &view_entity,
                            on_select,
                            on_context_menu,
                            on_duplicate,
                            on_drop_item,
                        ),
                        None => {
                            ListItem::new(ElementId::NamedInteger("tree-unknown".into(), ix as u64))
                                .child(entry.item().label.clone())
                        }
                    }
                },
            )
            .size_full()
            .into_any_element()
        };

        if state.is_sidebar_collapsed {
            return div()
                .id("workspace-sidebar")
                .flex()
                .flex_col()
                .items_center()
                .size_full()
                .py_3()
                .bg(sidebar_bg)
                .border_r_1()
                .border_color(sidebar_border)
                .child(
                    Button::new("sidebar-collapsed-new-btn")
                        .icon(icon(IconName::Plus))
                        .xsmall()
                        .ghost()
                        .rounded(ButtonRounded::Small)
                        .tooltip("New Request")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            on_new(this, window, cx);
                        })),
                );
        }

        let is_collections = state.sidebar_mode == SidebarMode::Collections;
        let is_history = state.sidebar_mode == SidebarMode::History;
        let history_count = state.history_store.entries.len();

        let mode_bar = h_flex()
            .flex_shrink_0()
            .gap_1()
            .px_2p5()
            .py_1p5()
            .border_b_1()
            .border_color(sidebar_border)
            .child(
                Button::new("sidebar-mode-collections")
                    .label("Collections")
                    .xsmall()
                    .flex_1()
                    .when(is_collections, |b| b.primary())
                    .when(!is_collections, |b| b.ghost())
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_set_mode(this, SidebarMode::Collections, window, cx);
                    })),
            )
            .child(
                Button::new("sidebar-mode-history")
                    .label(if history_count > 0 {
                        format!("History ({history_count})")
                    } else {
                        "History".to_string()
                    })
                    .xsmall()
                    .flex_1()
                    .when(is_history, |b| b.primary())
                    .when(!is_history, |b| b.ghost())
                    .rounded(ButtonRounded::Small)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_set_mode(this, SidebarMode::History, window, cx);
                    })),
            );

        let base = div()
            .id("workspace-sidebar")
            .flex()
            .flex_col()
            .size_full()
            .bg(sidebar_bg)
            .border_r_1()
            .border_color(sidebar_border)
            .overflow_hidden()
            .child(
                div()
                    .flex_shrink_0()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .border_b_1()
                    .border_color(sidebar_border)
                    .child(SidebarHeader::new().child(header_div)),
            )
            .child(mode_bar);

        let body_el = if is_history {
            base.child(history_panel::render_history_panel(
                state,
                history_search_input,
                cx,
                on_history_action,
            ))
        } else {
            base.child(
                h_flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_between()
                    .px_3()
                    .pt_2()
                    .pb_1()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(text_muted)
                            .child("COLLECTIONS"),
                    )
                    .child(
                        h_flex()
                            .gap_0p5()
                            .child(
                                Button::new("sidebar-expand-all-btn")
                                    .icon(icon(IconName::ChevronsUpDown))
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .tooltip("Expand All")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_set_all_expanded(this, true, window, cx);
                                    })),
                            )
                            .child(
                                Button::new("sidebar-collapse-all-btn")
                                    .icon(icon(IconName::ChevronsDownUp))
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .tooltip("Collapse All")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_set_all_expanded(this, false, window, cx);
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_hidden()
                    .px_1()
                    .child(
                        Collapsible::new()
                            .open(true)
                            .size_full()
                            .content(content_el),
                    ),
            )
            .child(environments::render_environments_section(
                state,
                cx,
                on_env_action,
            ))
        };

        body_el.child(
                div()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(sidebar_border)
                    .child(
                        SidebarFooter::new().child(
                            h_flex()
                                .gap_2()
                                .px_3()
                                .py_2()
                                .text_xs()
                                .text_color(text_muted)
                                .child(icon(IconName::Check).xsmall().text_color(green_color))
                                .child("Workspace Synced"),
                        ),
                    ),
            )
    }
}

pub(super) fn clamp_menu_pos(pos: Point<Pixels>, window: &Window) -> (f32, f32) {
    let vp = window.viewport_size();
    let max_x: f32 = (vp.width - px(200.0)).into();
    let max_y: f32 = (vp.height - px(260.0)).into();
    let px_val: f32 = pos.x.into();
    let py_val: f32 = pos.y.into();
    (
        px_val.clamp(8.0, max_x.max(8.0)),
        py_val.clamp(8.0, max_y.max(8.0)),
    )
}
