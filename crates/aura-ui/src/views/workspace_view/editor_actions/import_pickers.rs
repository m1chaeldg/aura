use crate::views::workspace_view::AuraWorkspaceView;
use gpui::*;

impl AuraWorkspaceView {
    pub(in crate::views::workspace_view) fn spawn_pick_wsdl_file(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let handle = rfd::AsyncFileDialog::new()
                    .set_title("Open WSDL Specification")
                    .add_filter("WSDL / XML", &["wsdl", "xml"])
                    .pick_file()
                    .await;
                if let Some(file) = handle {
                    if let Ok(xml) = tokio::fs::read_to_string(file.path()).await {
                        let _ = this.update(&mut cx, |this, cx| {
                            if let Some(ref mut dlg) = this.state.wsdl_import_dialog {
                                dlg.wsdl_text = xml;
                                dlg.error = None;
                            }
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn spawn_pick_import_folder(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        let workspace_root = self.state.workspace_store.workspace_root.clone();
        let existing_env_names: Vec<String> = self
            .state
            .environments
            .iter()
            .map(|(_, e)| e.name.clone())
            .collect();

        if let Some(ref mut dlg) = self.state.import_dialog {
            dlg.is_importing = true;
            dlg.error = None;
        }
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let handle = rfd::AsyncFileDialog::new()
                    .set_title("Open Bruno Collection Folder")
                    .pick_folder()
                    .await;
                let Some(folder) = handle else {
                    let _ = this.update(&mut cx, |this, cx| {
                        if let Some(ref mut dlg) = this.state.import_dialog {
                            dlg.is_importing = false;
                        }
                        cx.notify();
                    });
                    return;
                };

                let folder_path = folder.path().to_path_buf();
                let res: anyhow::Result<(
                    crate::app_state::ImportPreparedBundle,
                    Option<crate::app_state::ImportDiskSummary>,
                )> = cx
                    .background_executor()
                    .spawn(async move {
                        let bruno = aura_sync::importers::import_bruno_directory(&folder_path)?;
                        let bundle = crate::app_state::ImportPreparedBundle {
                            source_label: "Bruno".to_string(),
                            collection: Some(bruno.collection),
                            environments: bruno.environments,
                            single_request: None,
                        };
                        let summary = if let Some(root) = workspace_root.as_deref() {
                            Some(crate::app_state::persist_imported_bundle_to_disk(
                                root,
                                &existing_env_names,
                                &bundle,
                            )?)
                        } else {
                            None
                        };
                        Ok((bundle, summary))
                    })
                    .await;

                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok((bundle, summary)) => {
                            this.state.apply_imported_bundle_ui(bundle, summary);
                        }
                        Err(e) => {
                            if let Some(ref mut dlg) = this.state.import_dialog {
                                dlg.is_importing = false;
                                dlg.error = Some(format!("{e}"));
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn spawn_pick_import_file(
        &mut self,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let handle = rfd::AsyncFileDialog::new()
                    .set_title("Open Postman, Insomnia, Bruno, or cURL File")
                    .add_filter(
                        "API Collections & Requests",
                        &["json", "bru", "yml", "yaml", "txt", "sh"],
                    )
                    .pick_file()
                    .await;
                if let Some(file) = handle {
                    if let Ok(content) = tokio::fs::read_to_string(file.path()).await {
                        let _ = this.update(&mut cx, |this, cx| {
                            if let Some(ref mut dlg) = this.state.import_dialog {
                                dlg.text_input = content;
                                dlg.error = None;
                            }
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();
    }

    pub(in crate::views::workspace_view) fn spawn_import_from_text(
        &mut self,
        text: String,
        format: crate::app_state::ImportFormatTab,
        cx: &mut Context<Self>,
    ) {
        let workspace_root = self.state.workspace_store.workspace_root.clone();
        let existing_env_names: Vec<String> = self
            .state
            .environments
            .iter()
            .map(|(_, e)| e.name.clone())
            .collect();

        if let Some(ref mut dlg) = self.state.import_dialog {
            dlg.is_importing = true;
            dlg.error = None;
        }
        cx.notify();

        cx.spawn(move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let mut cx = cx.clone();
            async move {
                let res: anyhow::Result<(
                    crate::app_state::ImportPreparedBundle,
                    Option<crate::app_state::ImportDiskSummary>,
                )> = cx
                    .background_executor()
                    .spawn(async move {
                        let bundle =
                            crate::app_state::AuraAppState::parse_import_text(&text, format)?;
                        let summary = if bundle.single_request.is_none() {
                            if let Some(root) = workspace_root.as_deref() {
                                Some(crate::app_state::persist_imported_bundle_to_disk(
                                    root,
                                    &existing_env_names,
                                    &bundle,
                                )?)
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        Ok((bundle, summary))
                    })
                    .await;

                let _ = this.update(&mut cx, |this, cx| {
                    match res {
                        Ok((bundle, summary)) => {
                            this.state.apply_imported_bundle_ui(bundle, summary);
                        }
                        Err(e) => {
                            if let Some(ref mut dlg) = this.state.import_dialog {
                                dlg.is_importing = false;
                                dlg.error = Some(format!("{e}"));
                            }
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
