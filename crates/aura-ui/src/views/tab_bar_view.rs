//! TabBar View: Renders open request document tabs, badges, dirty dots, and close buttons using gpui_kit.

use crate::app_state::AuraAppState;
use crate::keybindings::Action;
use crate::theme::{icon, method_tag_variant};
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::badge::Badge;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, ActiveTheme as _, Selectable, Sizable};

pub struct TabBarView;

impl TabBarView {
    pub fn render<V: 'static>(
        state: &AuraAppState,
        cx: &mut Context<V>,
        on_select_tab: impl Fn(&mut V, usize, &mut Window, &mut Context<V>) + 'static + Copy,
        on_close_tab: impl Fn(&mut V, &str, &mut Window, &mut Context<V>) + 'static + Copy,
        on_toggle_pin: impl Fn(&mut V, &str, &mut Window, &mut Context<V>) + 'static + Copy,
        on_context_menu: impl Fn(&mut V, &str, (f32, f32), &mut Window, &mut Context<V>)
            + 'static
            + Copy,
        on_new_request: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static + Copy,
    ) -> impl IntoElement {
        let new_req_shortcut = state.keybinding_preset.primary_shortcut(Action::NewRequest);
        let close_tab_shortcut = state
            .keybinding_preset
            .primary_shortcut(Action::CloseActiveTab);
        let mut tab_bar = TabBar::new("workspace-tab-bar").small().menu(true).suffix(
            Button::new("new-request-btn")
                .icon(icon(IconName::Plus))
                .xsmall()
                .ghost()
                .tooltip(format!("New Request ({new_req_shortcut})"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_new_request(this, window, cx);
                })),
        );

        for (idx, tab) in state.tabs.iter().enumerate() {
            let is_active = idx == state.active_tab_index;
            let tag_variant = method_tag_variant(&tab.method);
            let tab_id_close = tab.id.clone();
            let tab_id_pin = tab.id.clone();
            let tab_id_ctx = tab.id.clone();

            let prefix_badge = match &tab.kind {
                crate::stores::TabKind::CollectionScope { .. } => {
                    Tag::info().outline().xsmall().child("COL")
                }
                crate::stores::TabKind::FolderScope { .. } => {
                    Tag::warning().outline().xsmall().child("DIR")
                }
                crate::stores::TabKind::MockServer => {
                    Tag::info().outline().xsmall().child("MOCK")
                }
                crate::stores::TabKind::Request => Tag::new()
                    .with_variant(tag_variant)
                    .outline()
                    .xsmall()
                    .child(tab.method.as_str()),
            };

            let mut suffix_area = h_flex().gap_1();
            if tab.is_mock_server_tab() && state.mock.server_handle.is_some() {
                suffix_area = suffix_area.child(Badge::new().dot().color(cx.theme().success));
            } else if tab.is_dirty {
                suffix_area = suffix_area.child(Badge::new().dot().color(cx.theme().warning));
            }
            if tab.is_pinned {
                suffix_area = suffix_area.child(
                    Button::new(ElementId::Name(format!("pin-tab-{}", tab.id).into()))
                        .icon(icon(IconName::Pin))
                        .xsmall()
                        .ghost()
                        .tooltip("Unpin tab")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            on_toggle_pin(this, &tab_id_pin, window, cx);
                        })),
                );
            } else {
                suffix_area = suffix_area.child(
                    Button::new(ElementId::Name(format!("close-tab-{}", tab.id).into()))
                        .icon(icon(IconName::X))
                        .xsmall()
                        .ghost()
                        .tooltip(format!("Close tab ({close_tab_shortcut})"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            on_close_tab(this, &tab_id_close, window, cx);
                        })),
                );
            }

            let tab_item = Tab::new()
                .label(tab.title.clone())
                .selected(is_active)
                .prefix(prefix_badge)
                .suffix(suffix_area)
                .on_click(cx.listener(move |this, _, window, cx| {
                    on_select_tab(this, idx, window, cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                        let pos: (f32, f32) = (ev.position.x.into(), ev.position.y.into());
                        on_context_menu(this, &tab_id_ctx, pos, window, cx);
                    }),
                );

            tab_bar = tab_bar.child(tab_item);
        }

        h_flex()
            .w_full()
            .bg(cx.theme().tab_bar)
            .border_b_1()
            .border_color(cx.theme().border)
            .child(div().flex_1().min_w_0().child(tab_bar))
    }
}
