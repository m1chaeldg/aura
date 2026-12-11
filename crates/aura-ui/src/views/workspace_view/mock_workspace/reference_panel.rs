use super::AuraWorkspaceView;
use crate::editor_support::{
    extract_mock_route_params, ReferenceEntry, JS_REFERENCE_ENTRIES, MOCK_SCRIPT_REFERENCE_ENTRIES,
    MOCK_TEMPLATE_REFERENCE_ENTRIES,
};
use crate::theme::{icon, subtle_surface};
use aura_core::mock::{MockDatasetSource, MockResponseMode};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

impl AuraWorkspaceView {
    pub(super) fn render_mock_reference_panel(
        &self,
        rule_idx: usize,
        resp_mode: MockResponseMode,
        cx: &mut Context<Self>,
    ) -> Div {
        let is_script = resp_mode == MockResponseMode::Script;
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let primary = cx.theme().primary;
        let card_bg = cx.theme().background;
        let surface = subtle_surface(cx);
        let radius = cx.theme().radius;

        let route_params = extract_mock_route_params(&self.state.mock.rule_path);
        let active_ds_name = self.state.mock.rule_dataset_name.trim().to_string();
        let active_ds = if active_ds_name.is_empty() {
            None
        } else {
            self.state
                .mock
                .config
                .datasets
                .iter()
                .find(|d| d.name == active_ds_name)
        };

        let (ds_preview, ds_stateful, ds_id_field) = match active_ds {
            Some(ds) => match &ds.source {
                MockDatasetSource::InlineJson {
                    rows,
                    stateful_crud,
                    id_field,
                } => (
                    Some(aura_mock::preview_dataset_rows(rows)),
                    *stateful_crud,
                    id_field.clone(),
                ),
                MockDatasetSource::File {
                    path,
                    stateful_crud,
                    id_field,
                } => {
                    let cached = self
                        .state
                        .mock
                        .dataset_preview_cache
                        .get(&active_ds_name)
                        .filter(|(p, _)| p == path)
                        .map(|(_, prev)| prev.clone());
                    (cached, *stateful_crud, id_field.clone())
                }
            },
            None => (None, false, String::new()),
        };

        let tpl_ctx = self.state.active_template_context();
        let mut env_vars: Vec<(String, String)> = tpl_ctx
            .environment_vars
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        env_vars.sort_by(|a, b| a.0.cmp(&b.0));

        let mut all_entries: Vec<&'static ReferenceEntry> = if is_script {
            let mut list: Vec<&'static ReferenceEntry> =
                MOCK_SCRIPT_REFERENCE_ENTRIES.iter().collect();
            for entry in JS_REFERENCE_ENTRIES {
                if entry.category != "Response Object" {
                    list.push(entry);
                }
            }
            list
        } else {
            MOCK_TEMPLATE_REFERENCE_ENTRIES.iter().collect()
        };

        let mut categories: Vec<&'static str> = Vec::new();
        for entry in &all_entries {
            if !categories.contains(&entry.category) {
                categories.push(entry.category);
            }
        }
        let active_cat = self
            .state
            .mock
            .reference_category
            .as_deref()
            .filter(|c| categories.contains(c));
        all_entries.retain(|e| active_cat.is_none_or(|cat| e.category == cat));

        v_flex()
            .gap_2()
            .p_2p5()
            .rounded(radius)
            .border_1()
            .border_color(border)
            .bg(surface)
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap_2()
                            .items_center()
                            .child(icon(IconName::BookOpen).size(px(13.0)).text_color(primary))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child("Mock Reference & Live Context"),
                            )
                            .child(Tag::info().xsmall().outline().child(resp_mode.label())),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("Click any chip or Insert to add to body/script"),
                    ),
            )
            // Route Params
            .when(!route_params.is_empty(), |el| {
                el.child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(muted)
                                .child("Route Parameters"),
                        )
                        .child(h_flex().flex_wrap().gap_1p5().children(
                            route_params.into_iter().enumerate().map(|(i, param)| {
                                let insert = if is_script {
                                    format!("req.params.{param}")
                                } else {
                                    format!("{{{{req.params.{param}}}}}")
                                };
                                let label = insert.clone();
                                Button::new(ElementId::NamedInteger("mock-ref-param".into(), i as u64))
                                    .label(label)
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.insert_mock_body_snippet(rule_idx, &insert);
                                        cx.notify();
                                    }))
                            }),
                        )),
                )
            })
            // Active User Dataset Preview & Columns
            .when(active_ds.is_some(), |el| {
                let row_count = ds_preview.as_ref().map(|p| p.row_count).unwrap_or(0);
                let cols = ds_preview
                    .as_ref()
                    .map(|p| p.columns.clone())
                    .unwrap_or_default();
                let sample = ds_preview.as_ref().and_then(|p| p.sample_row_json.clone());
                let mode_badge = if ds_stateful {
                    format!("CRUD (id: {ds_id_field})")
                } else {
                    "Read-only".to_string()
                };

                el.child(
                    v_flex()
                        .gap_1p5()
                        .p_2()
                        .rounded(radius)
                        .border_1()
                        .border_color(border)
                        .bg(card_bg)
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(fg)
                                        .child(format!("Dataset: {active_ds_name}")),
                                )
                                .child(Tag::secondary().xsmall().child(format!("{row_count} rows")))
                                .child(Tag::info().xsmall().outline().child(mode_badge)),
                        )
                        .when(ds_stateful && !is_script, |el2| {
                            el2.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child("CRUD: GET list or /:id, POST (201), PUT/PATCH /:id, DELETE /:id"),
                            )
                        })
                        .when_some(sample, |el2, s| {
                            let truncated = if s.chars().count() > 140 {
                                let head: String = s.chars().take(137).collect();
                                format!("{head}...")
                            } else {
                                s
                            };
                            el2.child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!("Sample row: {truncated}")),
                            )
                        })
                        .when(!cols.is_empty(), |el2| {
                            el2.child(h_flex().flex_wrap().gap_1p5().children(
                                cols.into_iter().enumerate().map(|(i, col)| {
                                    let insert = if is_script {
                                        format!("dataset[0].{col}")
                                    } else {
                                        format!("{{{{data.{col}}}}}")
                                    };
                                    let label = insert.clone();
                                    Button::new(ElementId::NamedInteger(
                                        "mock-ref-ds-col".into(),
                                        i as u64,
                                    ))
                                    .label(label)
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.state.insert_mock_body_snippet(rule_idx, &insert);
                                        cx.notify();
                                    }))
                                }),
                            ))
                        }),
                )
            })
            // Active Environment Variables
            .when(!env_vars.is_empty(), |el| {
                el.child(
                    v_flex()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(muted)
                                .child("Active Environment Variables"),
                        )
                        .child(h_flex().flex_wrap().gap_1p5().children(
                            env_vars.into_iter().take(12).enumerate().map(|(i, (k, _))| {
                                let insert = if is_script {
                                    format!("aura.variables.get(\"{k}\")")
                                } else {
                                    format!("{{{{{k}}}}}")
                                };
                                Button::new(ElementId::NamedInteger(
                                    "mock-ref-env".into(),
                                    i as u64,
                                ))
                                .label(format!("[env] {k}"))
                                .xsmall()
                                .outline()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.insert_mock_body_snippet(rule_idx, &insert);
                                    cx.notify();
                                }))
                            }),
                        )),
                )
            })
            // Category filter pills
            .child(
                h_flex()
                    .flex_wrap()
                    .gap_1()
                    .child(
                        Button::new("mock-ref-cat-all")
                            .label("All")
                            .xsmall()
                            .rounded(ButtonRounded::Small)
                            .when(active_cat.is_none(), |b| b.primary())
                            .when(active_cat.is_some(), |b| b.outline())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.mock.reference_category = None;
                                cx.notify();
                            })),
                    )
                    .children(categories.into_iter().enumerate().map(|(i, cat)| {
                        let is_selected = active_cat == Some(cat);
                        Button::new(ElementId::NamedInteger("mock-ref-cat".into(), i as u64))
                            .label(cat)
                            .xsmall()
                            .rounded(ButtonRounded::Small)
                            .when(is_selected, |b| b.primary())
                            .when(!is_selected, |b| b.outline())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.state.mock.reference_category = Some(cat.to_string());
                                cx.notify();
                            }))
                    })),
            )
            // Reference Entries List
            .child(
                v_flex()
                    .id("mock-reference-entries-scroll")
                    .max_h(px(220.0))
                    .overflow_y_scrollbar()
                    .gap_1p5()
                    .children(all_entries.into_iter().enumerate().map(|(i, entry)| {
                        let snippet = entry.insert_text;
                        h_flex()
                            .justify_between()
                            .items_center()
                            .gap_2()
                            .p_2()
                            .rounded(radius)
                            .border_1()
                            .border_color(border)
                            .bg(card_bg)
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap_0p5()
                                    .child(
                                        h_flex()
                                            .gap_1p5()
                                            .items_center()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(fg)
                                                    .child(entry.label),
                                            )
                                            .child(
                                                Tag::secondary()
                                                    .xsmall()
                                                    .child(entry.detail),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted)
                                            .child(entry.description),
                                    ),
                            )
                            .child(
                                Button::new(ElementId::NamedInteger(
                                    "mock-ref-insert".into(),
                                    i as u64,
                                ))
                                .label("Insert")
                                .xsmall()
                                .outline()
                                .rounded(ButtonRounded::Small)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.insert_mock_body_snippet(rule_idx, snippet);
                                    cx.notify();
                                })),
                            )
                    })),
            )
    }
}
