mod request_pane;
mod scope_pane;

use super::AuraWorkspaceView;
use crate::stores::WorkspaceTab;
use crate::views::TabBarView;
use aura_core::model::HttpMethod;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::resizable::{resizable_panel, ResizablePanel};
use gpui_kit::component::Sizable;

impl AuraWorkspaceView {
    pub(super) fn render_main_pane(
        &self,
        active_tab: Option<&WorkspaceTab>,
        active_title: &str,
        active_method: HttpMethod,
        is_horizontal: bool,
        is_in_flight: bool,
        cx: &mut Context<Self>,
    ) -> ResizablePanel {
        resizable_panel().child(
            div()
                .flex()
                .flex_col()
                .size_full()
                .min_h_0()
                .min_w_0()
                .overflow_hidden()
                .child(TabBarView::render(
                    &self.state,
                    cx,
                    |this, idx, _window, cx| {
                        this.state.select_tab(idx);
                        cx.notify();
                    },
                    |this, tab_id, _window, cx| {
                        this.state.close_tab(tab_id);
                        cx.notify();
                    },
                    |this, tab_id, _window, cx| {
                        this.state.toggle_pin_tab(tab_id);
                        cx.notify();
                    },
                    |this, tab_id, pos, _window, cx| {
                        this.state.open_tab_context_menu(tab_id.to_string(), pos);
                        cx.notify();
                    },
                    |this, _window, cx| {
                        this.spawn_create_new_request(cx);
                    },
                ))
                .when(active_tab.is_none(), |el| {
                    el.child(Self::render_empty_tabs_state(cx))
                })
                .when_some(active_tab, |el, tab| {
                    if tab.is_mock_server_tab() {
                        el.child(self.render_mock_workspace(cx))
                    } else if tab.is_scope_tab() {
                        el.child(self.render_scope_header_bar(tab, cx)).child(
                            self.render_scope_editor_only(
                                tab,
                                active_title,
                                active_method,
                                is_horizontal,
                                cx,
                            ),
                        )
                    } else {
                        el.child(self.render_active_header(active_method, is_in_flight, cx))
                            .child(self.render_editor_response_split(
                                active_tab,
                                active_title,
                                active_method,
                                is_horizontal,
                                cx,
                            ))
                    }
                }),
        )
    }

    fn render_empty_tabs_state(cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::component::ActiveTheme as _;
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .bg(cx.theme().background)
            .child(Empty::new().header(
                EmptyHeader::new().description(EmptyDescription::new().child("No open requests")),
            ))
            .child(
                Button::new("empty-new-request-btn")
                    .icon(crate::theme::icon(IconName::Plus))
                    .label("New Request")
                    .small()
                    .primary()
                    .rounded(ButtonRounded::Medium)
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.spawn_create_new_request(cx);
                    })),
            )
    }
}
