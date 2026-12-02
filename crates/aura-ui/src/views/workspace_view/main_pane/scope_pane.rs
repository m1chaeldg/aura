use crate::stores::WorkspaceTab;
use crate::views::workspace_view::AuraWorkspaceView;
use crate::views::RequestEditorView;
use aura_core::model::HttpMethod;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_scope_header_bar(
        &self,
        tab: &WorkspaceTab,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let is_collection = matches!(tab.kind, crate::stores::TabKind::CollectionScope { .. });
        let scope_dir = tab.scope_dir();
        let rel_path = scope_dir
            .map(|p| self.state.workspace_store.relative_path_for(p))
            .unwrap_or_else(|| tab.title.clone());
        let badge = if is_collection {
            Tag::info().outline().xsmall().child("COL")
        } else {
            Tag::warning().outline().xsmall().child("DIR")
        };
        let subtitle = if is_collection {
            "Collection Settings"
        } else {
            "Folder Settings"
        };
        let save_shortcut = self
            .state
            .keybinding_preset
            .primary_shortcut(crate::keybindings::Action::SaveRequest);
        let save_btn = {
            let btn = Button::new("scope-save-btn")
                .icon(crate::theme::icon(IconName::Save))
                .label(if tab.is_dirty { "Save" } else { "Saved" })
                .small()
                .rounded(ButtonRounded::Medium)
                .tooltip(format!("Save settings.toml ({save_shortcut})"))
                .on_click(cx.listener(|this, _, _window, cx| {
                    this.dispatch_save_active_tab(false, cx);
                }));
            if tab.is_dirty {
                btn.primary()
            } else {
                btn.outline()
            }
        };

        h_flex()
            .id("scope-header-bar")
            .justify_between()
            .gap_3()
            .px_3()
            .py_2()
            .bg(cx.theme().background)
            .border_b_1()
            .border_color(cx.theme().border)
            .flex_shrink_0()
            .child(
                h_flex()
                    .gap_2p5()
                    .min_w_0()
                    .items_center()
                    .child(badge)
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(
                                h_flex()
                                    .gap_2()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(cx.theme().foreground)
                                            .child(tab.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(subtitle),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family("monospace")
                                    .text_color(cx.theme().muted_foreground)
                                    .truncate()
                                    .child(format!("{rel_path}/settings.toml")),
                            ),
                    ),
            )
            .child(save_btn)
    }

    pub(super) fn render_scope_editor_only(
        &self,
        tab: &WorkspaceTab,
        active_title: &str,
        active_method: HttpMethod,
        is_horizontal: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let tpl_ctx = self.state.active_template_context();
        let (resolved_settings, resolved_sources) = self.state.resolve_active_request_settings();
        let inherited_scopes = self
            .state
            .ancestor_scopes_for_tab_or_path(tab.scope_dir().map(|p| p.as_path()));

        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(RequestEditorView::render(
                self.state.split_ratio,
                is_horizontal,
                active_title,
                active_method,
                self.state.active_editor_tab,
                Some(&tab.request),
                tab.variable_rows.as_slice(),
                &tpl_ctx,
                (&resolved_settings, &resolved_sources),
                true,
                &inherited_scopes,
                self.state.setting_timeout_error.as_deref(),
                self.state.setting_max_redirects_error.as_deref(),
                self.state.active_input_target.as_ref(),
                &self.inputs,
                self.state.active_script_sub_tab,
                self.state.show_script_reference,
                self.state.reference_category.as_deref(),
                None,
                tab.spec_buffer.as_deref(),
                tab.spec_error.as_deref(),
                self.state.is_body_format_dropdown_open,
                None,
                false,
                false,
                None,
                false,
                "",
                cx,
                |this, action, window, cx| {
                    this.handle_request_editor_action(action, window, cx);
                },
            ))
    }
}
