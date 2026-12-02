use super::clamp_menu_pos;
use crate::stores::workspace_store::{DragPlacement, SidebarDragState};
use crate::theme::icon;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::Sizable;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_folder_item<V: 'static>(
    ix: usize,
    padding_left: Pixels,
    name: String,
    path: PathBuf,
    is_expanded: bool,
    is_selected: bool,
    selected_path: &Option<PathBuf>,
    rename_path: &Option<PathBuf>,
    rename_input_cloned: &Option<Entity<InputState>>,
    drag_state: &Option<SidebarDragState>,
    collection_roots: &HashSet<PathBuf>,
    view_entity: &Entity<V>,
    primary_color: Hsla,
    text_muted: Hsla,
    on_toggle_folder: impl Fn(&mut V, &Path, &mut Window, &mut Context<V>) + 'static + Copy,
    on_context_menu: impl Fn(&mut V, &Path, bool, (f32, f32), &mut Window, &mut Context<V>)
        + 'static
        + Copy,
    on_new_in_folder: impl Fn(&mut V, &Path, &mut Window, &mut Context<V>) + 'static + Copy,
    on_drop_item: impl Fn(&mut V, &Path, &Path, DragPlacement, &mut Window, &mut Context<V>)
        + 'static
        + Copy,
) -> ListItem {
    let is_node_selected = is_selected || selected_path.as_deref() == Some(path.as_path());
    let is_rename = rename_path.as_deref() == Some(path.as_path());
    let is_inside_drop = drag_state
        .as_ref()
        .map(|d| d.hover_target_path == path && d.placement == DragPlacement::Inside)
        .unwrap_or(false);

    let is_col_root = collection_roots.contains(&path);
    let path_click = path.clone();
    let path_ctx = path.clone();
    let path_add = path.clone();
    let path_drop = path.clone();
    let view_click = view_entity.clone();
    let view_ctx = view_entity.clone();
    let view_add = view_entity.clone();
    let view_more = view_entity.clone();
    let view_drop = view_entity.clone();

    let mut item = ListItem::new(ElementId::NamedInteger("tree-folder".into(), ix as u64))
        .selected(is_node_selected)
        .pl(padding_left)
        .pr_2()
        .py_1()
        .text_xs()
        .on_drag(
            crate::app_state::DragItemPayload {
                path: path.clone(),
                is_folder: true,
            },
            |payload, _, _, cx| cx.new(|_| payload.clone()),
        )
        .on_drop(
            move |payload: &crate::app_state::DragItemPayload, window, app| {
                if payload.path != path_drop && !path_drop.starts_with(&payload.path) {
                    view_drop.update(app, |this, cx| {
                        on_drop_item(
                            this,
                            &payload.path,
                            &path_drop,
                            DragPlacement::Inside,
                            window,
                            cx,
                        );
                    });
                }
            },
        )
        .on_click(move |_, window, app| {
            if !is_rename {
                view_click.update(app, |this, cx| {
                    on_toggle_folder(this, &path_click, window, cx);
                });
            }
        })
        .on_mouse_down(MouseButton::Right, move |event, window, app| {
            let clamped = clamp_menu_pos(event.position, window);
            view_ctx.update(app, |this, cx| {
                on_context_menu(this, &path_ctx, true, clamped, window, cx);
            });
        })
        .suffix(move |_, _| {
            let p_add = path_add.clone();
            let p_more = path.clone();
            let v_add = view_add.clone();
            let v_more = view_more.clone();
            div()
                .flex()
                .items_center()
                .gap_0p5()
                .child(
                    Button::new(ElementId::NamedInteger("folder-add".into(), ix as u64))
                        .label("+")
                        .xsmall()
                        .ghost()
                        .on_click(move |_, window, app| {
                            v_add.update(app, |this, cx| {
                                on_new_in_folder(this, &p_add, window, cx);
                            });
                        }),
                )
                .child(
                    Button::new(ElementId::NamedInteger("folder-more".into(), ix as u64))
                        .label("⋯")
                        .xsmall()
                        .ghost()
                        .on_mouse_down(MouseButton::Left, |_, _, app| {
                            app.stop_propagation();
                        })
                        .on_click(move |event, window, app| {
                            app.stop_propagation();
                            let clamped = clamp_menu_pos(event.position(), window);
                            v_more.update(app, |this, cx| {
                                on_context_menu(this, &p_more, true, clamped, window, cx);
                            });
                        }),
                )
                .into_any_element()
        });

    if is_inside_drop {
        item = item.border_1().border_color(primary_color);
    }

    let chevron_icon = if is_expanded {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };
    let folder_icon = if is_expanded {
        IconName::FolderOpen
    } else {
        IconName::Folder
    };

    item.child(
        div()
            .flex()
            .items_center()
            .gap_2()
            .overflow_hidden()
            .child(icon(chevron_icon).xsmall().text_color(text_muted))
            .child(
                icon(folder_icon)
                    .xsmall()
                    .text_color(if is_col_root || is_expanded {
                        primary_color
                    } else {
                        text_muted
                    }),
            )
            .child(if is_rename {
                if let Some(ref input) = rename_input_cloned {
                    Input::new(input)
                        .id("sidebar-inline-rename-folder")
                        .xsmall()
                        .w_full()
                        .into_any_element()
                } else {
                    div().child(name).into_any_element()
                }
            } else if is_col_root {
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(name)
                    .into_any_element()
            } else {
                div().child(name).into_any_element()
            }),
    )
}
