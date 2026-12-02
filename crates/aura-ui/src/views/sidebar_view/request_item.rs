use super::clamp_menu_pos;
use crate::stores::workspace_store::DragPlacement;
use aura_core::model::HttpMethod;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::list::ListItem;
use gpui_kit::component::tag::{Tag, TagVariant};
use gpui_kit::component::Sizable;
use std::path::{Path, PathBuf};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_request_item<V: 'static>(
    ix: usize,
    padding_left: Pixels,
    name: String,
    method: HttpMethod,
    col_id: String,
    req_id_or_path: String,
    disk_path: Option<PathBuf>,
    is_selected: bool,
    selected_path: &Option<PathBuf>,
    rename_path: &Option<PathBuf>,
    rename_input_cloned: &Option<Entity<InputState>>,
    view_entity: &Entity<V>,
    on_select: impl Fn(&mut V, &str, &str, &mut Window, &mut Context<V>) + 'static + Copy,
    on_context_menu: impl Fn(&mut V, &Path, bool, (f32, f32), &mut Window, &mut Context<V>)
        + 'static
        + Copy,
    on_duplicate: impl Fn(&mut V, &Path, &mut Window, &mut Context<V>) + 'static + Copy,
    on_drop_item: impl Fn(&mut V, &Path, &Path, DragPlacement, &mut Window, &mut Context<V>)
        + 'static
        + Copy,
) -> ListItem {
    let is_node_selected = is_selected
        || disk_path
            .as_deref()
            .map(|p| selected_path.as_deref() == Some(p))
            .unwrap_or(false);
    let is_rename = disk_path
        .as_deref()
        .map(|p| rename_path.as_deref() == Some(p))
        .unwrap_or(false);

    let c_id = col_id.clone();
    let r_id = req_id_or_path.clone();
    let view_click = view_entity.clone();
    let disk_for_ctx = disk_path.clone();
    let disk_for_dup = disk_path.clone();
    let disk_for_more = disk_path.clone();
    let disk_for_drag = disk_path.clone();
    let disk_for_drop = disk_path.clone();
    let view_ctx = view_entity.clone();
    let view_dup = view_entity.clone();
    let view_more = view_entity.clone();
    let view_drop = view_entity.clone();

    let mut item = ListItem::new(ElementId::NamedInteger("tree-req".into(), ix as u64))
        .selected(is_node_selected)
        .pl(padding_left)
        .pr_2()
        .py_1()
        .text_xs()
        .on_click(move |_, window, app| {
            if !is_rename {
                view_click.update(app, |this, cx| {
                    on_select(this, &c_id, &r_id, window, cx);
                });
            }
        });

    if let Some(dp) = disk_for_drag {
        item = item.on_drag(
            crate::app_state::DragItemPayload {
                path: dp,
                is_folder: false,
            },
            |payload, _, _, cx| cx.new(|_| payload.clone()),
        );
    }

    if let Some(dp) = disk_for_drop {
        item = item.on_drop(
            move |payload: &crate::app_state::DragItemPayload, window, app| {
                if payload.path != dp {
                    if let Some(parent_dir) = dp.parent() {
                        let target_dir = parent_dir.to_path_buf();
                        view_drop.update(app, |this, cx| {
                            on_drop_item(
                                this,
                                &payload.path,
                                &target_dir,
                                DragPlacement::Above,
                                window,
                                cx,
                            );
                        });
                    }
                }
            },
        );
    }

    if let Some(dp) = disk_for_ctx {
        item = item.on_mouse_down(MouseButton::Right, move |event, window, app| {
            let clamped = clamp_menu_pos(event.position, window);
            view_ctx.update(app, |this, cx| {
                on_context_menu(this, &dp, false, clamped, window, cx);
            });
        });
    }

    if let (Some(dp_dup), Some(dp_more)) = (disk_for_dup, disk_for_more) {
        item = item.suffix(move |_, _| {
            let d1 = dp_dup.clone();
            let d2 = dp_more.clone();
            let v1 = view_dup.clone();
            let v2 = view_more.clone();
            div()
                .flex()
                .items_center()
                .gap_0p5()
                .child(
                    Button::new(ElementId::NamedInteger("req-dup".into(), ix as u64))
                        .label("❐")
                        .xsmall()
                        .ghost()
                        .on_click(move |_, window, app| {
                            v1.update(app, |this, cx| {
                                on_duplicate(this, &d1, window, cx);
                            });
                        }),
                )
                .child(
                    Button::new(ElementId::NamedInteger("req-more".into(), ix as u64))
                        .label("⋯")
                        .xsmall()
                        .ghost()
                        .on_mouse_down(MouseButton::Left, |_, _, app| {
                            app.stop_propagation();
                        })
                        .on_click(move |event, window, app| {
                            app.stop_propagation();
                            let clamped = clamp_menu_pos(event.position(), window);
                            v2.update(app, |this, cx| {
                                on_context_menu(this, &d2, false, clamped, window, cx);
                            });
                        }),
                )
                .into_any_element()
        });
    }

    item.child(
        div()
            .flex()
            .items_center()
            .gap_2()
            .overflow_hidden()
            .child(method_tag(method))
            .child(if is_rename {
                if let Some(ref input) = rename_input_cloned {
                    Input::new(input)
                        .id("sidebar-inline-rename-file")
                        .xsmall()
                        .w_full()
                        .into_any_element()
                } else {
                    div().child(name).into_any_element()
                }
            } else {
                div().child(name).into_any_element()
            }),
    )
}

fn method_tag(method: HttpMethod) -> Tag {
    let variant = match method {
        HttpMethod::GET => TagVariant::Primary,
        HttpMethod::POST => TagVariant::Success,
        HttpMethod::PUT => TagVariant::Warning,
        HttpMethod::PATCH => TagVariant::Info,
        HttpMethod::DELETE => TagVariant::Danger,
        _ => TagVariant::Secondary,
    };
    Tag::new()
        .with_variant(variant)
        .outline()
        .xsmall()
        .child(method.as_str())
}
