use super::super::AuraWorkspaceView;
use crate::input_registry::InputKey;
use crate::theme::icon;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::base::Disableable as _;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::dialog::{Dialog, DialogFooter};
use gpui_kit::component::input::Editor;
use gpui_kit::component::{h_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_import_dialogs(&self, el: Div, cx: &mut Context<Self>) -> Div {
        el
        .when_some(self.state.wsdl_import_dialog.clone(), |el, dlg| {
            let view_close = cx.entity().clone();
            let danger_color = cx.theme().red;
            let muted_color = cx.theme().muted_foreground;
            let border_color = cx.theme().border;
            let wsdl_text = dlg.wsdl_text.clone();
            let err_opt = dlg.error.clone();

            el.child(
                Dialog::new(cx)
                    .w(px(620.0))
                    .title("Import SOAP WSDL")
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.close_wsdl_import_dialog();
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_color)
                                            .child("Paste a WSDL XML definition or choose a .wsdl / .xml file:"),
                                    )
                                    .child(
                                        Button::new("wsdl-pick-file-btn")
                                            .icon(icon(IconName::FolderOpen))
                                            .label("Choose .wsdl File")
                                            .xsmall()
                                            .outline()
                                            .rounded(ButtonRounded::Small)
                                            .on_click(cx.listener(|this, _, _window, cx| {
                                                this.spawn_pick_wsdl_file(cx);
                                            })),
                                    ),
                            )
                            .child(if let Some(editor) = self.inputs.get_editor(&InputKey::WsdlImportText) {
                                div()
                                    .h(px(260.0))
                                    .w_full()
                                    .rounded(cx.theme().radius)
                                    .border_1()
                                    .border_color(border_color)
                                    .overflow_hidden()
                                    .child(Editor::new(editor).h(px(260.0)).w_full())
                                    .into_any_element()
                            } else {
                                div()
                                    .text_xs()
                                    .text_color(muted_color)
                                    .child("WSDL editor initializing...")
                                    .into_any_element()
                            })
                            .when_some(err_opt, |el, err| {
                                el.child(div().text_xs().text_color(danger_color).child(err))
                            }),
                    )
                    .footer(
                        DialogFooter::new()
                            .child(
                                Button::new("wsdl-cancel-btn")
                                    .label("Cancel")
                                    .small()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.close_wsdl_import_dialog();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("wsdl-import-btn")
                                    .label("Import Operations")
                                    .primary()
                                    .small()
                                    .rounded(ButtonRounded::Medium)
                                    .disabled(wsdl_text.trim().is_empty())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        match this.state.prepare_wsdl_import(&wsdl_text) {
                                            Ok((collection, Some(target_dir))) => {
                                                cx.spawn(move |this: gpui::WeakEntity<Self>, cx: &mut gpui::AsyncApp| {
                                                    let mut cx = cx.clone();
                                                    async move {
                                                        match crate::services::WorkspaceService::write_wsdl_collection(&target_dir, &collection).await {
                                                            Ok(()) => {
                                                                let _ = this.update(&mut cx, |this, cx| {
                                                                    this.state.apply_wsdl_collection(collection);
                                                                    cx.notify();
                                                                });
                                                            }
                                                            Err(e) => {
                                                                let _ = this.update(&mut cx, |this, cx| {
                                                                    if let Some(ref mut d) = this.state.wsdl_import_dialog {
                                                                        d.error = Some(format!("{e}"));
                                                                    }
                                                                    cx.notify();
                                                                });
                                                            }
                                                        }
                                                    }
                                                })
                                                .detach();
                                            }
                                            Ok((collection, None)) => {
                                                this.state.apply_wsdl_collection(collection);
                                            }
                                            Err(e) => {
                                                if let Some(ref mut d) = this.state.wsdl_import_dialog {
                                                    d.error = Some(format!("{e}"));
                                                }
                                            }
                                        }
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
        })
        .when_some(self.state.import_dialog.clone(), |el, dlg| {
            let view_close = cx.entity().clone();
            let danger_color = cx.theme().red;
            let muted_color = cx.theme().muted_foreground;
            let border_color = cx.theme().border;
            let active_tab = dlg.active_tab;
            let text_input = dlg.text_input.clone();
            let err_opt = dlg.error.clone();
            let is_importing = dlg.is_importing;

            el.child(
                Dialog::new(cx)
                    .w(px(660.0))
                    .title("Import Bruno, Postman, Insomnia, or cURL")
                    .on_close(move |_, _window, app| {
                        view_close.update(app, |this, cx| {
                            this.state.close_import_dialog();
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .children(
                                                [
                                                    crate::app_state::ImportFormatTab::Auto,
                                                    crate::app_state::ImportFormatTab::Bruno,
                                                    crate::app_state::ImportFormatTab::Postman,
                                                    crate::app_state::ImportFormatTab::Insomnia,
                                                    crate::app_state::ImportFormatTab::Curl,
                                                ]
                                                .into_iter()
                                                .map(|tab| {
                                                    let is_sel = tab == active_tab;
                                                    Button::new(format!("import-tab-{:?}", tab))
                                                        .label(tab.label())
                                                        .xsmall()
                                                        .when(is_sel, |b| b.primary())
                                                        .when(!is_sel, |b| b.outline())
                                                        .rounded(ButtonRounded::Small)
                                                        .on_click(cx.listener(move |this, _, _, cx| {
                                                            if let Some(ref mut d) = this.state.import_dialog {
                                                                d.active_tab = tab;
                                                                d.error = None;
                                                            }
                                                            cx.notify();
                                                        }))
                                                }),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_2()
                                            .child(
                                                Button::new("import-pick-folder-btn")
                                                    .icon(icon(IconName::FolderOpen))
                                                    .label("Bruno Folder...")
                                                    .xsmall()
                                                    .outline()
                                                    .rounded(ButtonRounded::Small)
                                                    .disabled(is_importing)
                                                    .on_click(cx.listener(|this, _, _window, cx| {
                                                        this.spawn_pick_import_folder(cx);
                                                    })),
                                            )
                                            .child(
                                                Button::new("import-pick-file-btn")
                                                    .icon(icon(IconName::FileText))
                                                    .label("Choose File...")
                                                    .xsmall()
                                                    .outline()
                                                    .rounded(ButtonRounded::Small)
                                                    .disabled(is_importing)
                                                    .on_click(cx.listener(|this, _, _window, cx| {
                                                        this.spawn_pick_import_file(cx);
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_color)
                                    .child("Paste a cURL command, Postman Collection/Environment JSON, Insomnia v4/v5 JSON/YAML, Bruno JSON, or .bru request (or pick a Bruno collection folder above):"),
                            )
                            .child(if let Some(editor) = self.inputs.get_editor(&InputKey::ImportText) {
                                div()
                                    .h(px(260.0))
                                    .w_full()
                                    .rounded(cx.theme().radius)
                                    .border_1()
                                    .border_color(border_color)
                                    .overflow_hidden()
                                    .child(Editor::new(editor))
                                    .into_any_element()
                            } else {
                                div().h(px(260.0)).into_any_element()
                            })
                            .when_some(err_opt, |el, err| {
                                el.child(div().text_xs().text_color(danger_color).child(err))
                            }),
                    )
                    .footer(
                        h_flex()
                            .w_full()
                            .justify_end()
                            .gap_2()
                            .child(
                                Button::new("import-cancel-btn")
                                    .label("Cancel")
                                    .outline()
                                    .small()
                                    .rounded(ButtonRounded::Medium)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.close_import_dialog();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("import-confirm-btn")
                                    .label(if is_importing { "Importing..." } else { "Import" })
                                    .primary()
                                    .small()
                                    .rounded(ButtonRounded::Medium)
                                    .disabled(is_importing || text_input.trim().is_empty())
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.spawn_import_from_text(
                                            text_input.clone(),
                                            active_tab,
                                            cx,
                                        );
                                    })),
                            ),
                    ),
            )
        })
    }
}
