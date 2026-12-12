use super::AuraWorkspaceView;
use crate::app_state::{MockDropdownKind, MockSampleKind};
use crate::input_registry::InputKey;
use crate::theme::{method_color, subtle_surface};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::input::Input;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable, ThemeStyled as _};

impl AuraWorkspaceView {
    pub(super) fn render_mock_rules_list(&self, cx: &mut Context<Self>) -> Div {
        let border = cx.theme().border;
        let muted = cx.theme().muted_foreground;
        let fg = cx.theme().foreground;
        let selected_idx = self.state.mock.selected_rule_idx;
        let filter = self.state.mock.search_query.trim().to_lowercase();
        let routes = &self.state.mock.config.routes;

        let is_samples_open = self.state.mock.open_dropdown == Some(MockDropdownKind::Samples);
        let radius = cx.theme().radius;

        v_flex()
            .w(px(310.0))
            .min_w(px(260.0))
            .h_full()
            .min_h_0()
            .border_r_1()
            .border_color(border)
            .p_2()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(format!("Rules ({})", routes.len())),
                    )
                    .child(
                        Button::new("mock-add-rule-btn")
                            .label("+ New Rule")
                            .xsmall()
                            .primary()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.add_new_mock_rule();
                                cx.notify();
                            })),
                    ),
            )
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(
                        div()
                            .relative()
                            .child(
                                Button::new("mock-samples-dropdown-btn")
                                    .label("Samples")
                                    .dropdown_caret(true)
                                    .xsmall()
                                    .outline()
                                    .rounded(ButtonRounded::Small)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.toggle_mock_dropdown(MockDropdownKind::Samples);
                                        cx.notify();
                                    })),
                            )
                            .when(is_samples_open, |el| {
                                let sample_items: [(&str, &str, MockSampleKind); 9] = [
                                    (
                                        "+ Add All Examples",
                                        "Template, Faker, Datasets, Script & Binary",
                                        MockSampleKind::AllExamples,
                                    ),
                                    (
                                        "Template (Request Echo)",
                                        "GET/POST /api/template/:id",
                                        MockSampleKind::Template,
                                    ),
                                    (
                                        "Faker (Dynamic Data)",
                                        "GET /api/faker/profile",
                                        MockSampleKind::Faker,
                                    ),
                                    (
                                        "User Dataset: Stateful CRUD",
                                        "GET/POST/PUT/DELETE /api/users",
                                        MockSampleKind::DatasetCrud,
                                    ),
                                    (
                                        "User Dataset: CSV Round-Robin",
                                        "GET /api/products/next (sample-products.csv)",
                                        MockSampleKind::DatasetCsv,
                                    ),
                                    (
                                        "JS Script (Conditional Logic)",
                                        "POST /api/script/orders",
                                        MockSampleKind::ScriptLogic,
                                    ),
                                    (
                                        "Binary File (PNG)",
                                        "GET /assets/avatar.png",
                                        MockSampleKind::BinaryFile,
                                    ),
                                    (
                                        "Postman Echo (JS)",
                                        "ANY /echo/**",
                                        MockSampleKind::PostmanEcho,
                                    ),
                                    (
                                        "Standard Echo (JS)",
                                        "ANY /echo-body/**",
                                        MockSampleKind::StandardEcho,
                                    ),
                                ];
                                let menu = div()
                                    .id("mock-samples-dropdown-menu")
                                    .popover_style(cx)
                                    .absolute()
                                    .top_full()
                                    .left_0()
                                    .mt_1()
                                    .w(px(270.0))
                                    .max_h(px(320.0))
                                    .overflow_y_scroll()
                                    .p_1()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                        this.state.close_mock_dropdown();
                                        cx.notify();
                                    }))
                                    .children(sample_items.into_iter().enumerate().map(
                                        |(opt_idx, (title, subtitle, kind))| {
                                            ListItem::new(("mock-sample-opt", opt_idx))
                                                .px_2()
                                                .py_1()
                                                .rounded(radius)
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.trigger_mock_sample(kind, cx);
                                                }))
                                                .child(
                                                    v_flex()
                                                        .gap_0p5()
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .font_weight(if kind == MockSampleKind::AllExamples {
                                                                    FontWeight::SEMIBOLD
                                                                } else {
                                                                    FontWeight::MEDIUM
                                                                })
                                                                .text_color(fg)
                                                                .child(title),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(muted)
                                                                .child(subtitle),
                                                        ),
                                                )
                                        },
                                    ));
                                el.child(deferred(menu).with_priority(10))
                            }),
                    )
                    .child(
                        Button::new("mock-add-all-examples-btn")
                            .label("+ All Examples")
                            .xsmall()
                            .outline()
                            .rounded(ButtonRounded::Small)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.trigger_mock_sample(MockSampleKind::AllExamples, cx);
                            })),
                    ),
            )
            .child(div().when_some(
                self.inputs.get_input(&InputKey::MockSearch),
                |d, inp| d.child(Input::new(inp).xsmall().w_full()),
            ))
            .child(
                v_flex()
                    .id("mock-rules-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap_1p5()
                    .children(routes.iter().enumerate().filter_map(|(idx, r)| {
                        let path = r.rule.path.display_value();
                        if !filter.is_empty()
                            && !r.name.to_lowercase().contains(&filter)
                            && !path.to_lowercase().contains(&filter)
                        {
                            return None;
                        }
                        let is_selected = selected_idx == Some(idx);
                        let method = if r.rule.methods.is_empty() {
                            "*".to_string()
                        } else {
                            r.rule.methods.join(",")
                        };
                        let when_count = r
                            .rule
                            .when
                            .as_ref()
                            .map(|w| w.conditions.len())
                            .unwrap_or(0);
                        let http_method = match method
                            .split(',')
                            .next()
                            .unwrap_or("GET")
                            .trim()
                            .to_uppercase()
                            .as_str()
                        {
                            "POST" => aura_core::model::HttpMethod::POST,
                            "PUT" => aura_core::model::HttpMethod::PUT,
                            "PATCH" => aura_core::model::HttpMethod::PATCH,
                            "DELETE" => aura_core::model::HttpMethod::DELETE,
                            "HEAD" => aura_core::model::HttpMethod::HEAD,
                            "OPTIONS" => aura_core::model::HttpMethod::OPTIONS,
                            _ => aura_core::model::HttpMethod::GET,
                        };
                        let badge_color = method_color(&http_method, cx);
                        let status = r.response.status;
                        let enabled = r.enabled;
                        let stop = r.stop_processing;

                        Some(
                            v_flex()
                                .id(("mock-rule-item", idx))
                                .gap_1()
                                .p_1p5()
                                .rounded(px(6.0))
                                .border_1()
                                .border_color(if is_selected {
                                    cx.theme().primary
                                } else {
                                    border
                                })
                                .bg(if is_selected {
                                    subtle_surface(cx)
                                } else {
                                    cx.theme().background
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state.select_mock_rule(Some(idx));
                                    cx.notify();
                                }))
                                .child(
                                    h_flex()
                                        .gap_1p5()
                                        .items_center()
                                        .child(
                                            div()
                                                .px_1()
                                                .py_0p5()
                                                .rounded(px(3.0))
                                                .bg(badge_color)
                                                .text_color(gpui::white())
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .child(method),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(fg)
                                                .truncate()
                                                .child(r.name.clone()),
                                        )
                                        .child(
                                            Tag::secondary()
                                                .xsmall()
                                                .child(format!("{status}")),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .flex_1()
                                                .text_xs()
                                                .text_color(muted)
                                                .truncate()
                                                .child(format!(
                                                    "{path}{}",
                                                    if when_count > 0 {
                                                        format!(" · {when_count} WHEN")
                                                    } else {
                                                        String::new()
                                                    }
                                                )),
                                        )
                                        .when(!stop, |el| {
                                            el.child(Tag::secondary().xsmall().child("Flow"))
                                        }),
                                )
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .items_center()
                                        .child(
                                            Button::new(("mock-rule-up", idx))
                                                .label("↑")
                                                .xsmall()
                                                .ghost()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.state.move_mock_rule(idx, -1);
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new(("mock-rule-dn", idx))
                                                .label("↓")
                                                .xsmall()
                                                .ghost()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.state.move_mock_rule(idx, 1);
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new(("mock-rule-on", idx))
                                                .label(if enabled { "On" } else { "Off" })
                                                .xsmall()
                                                .outline()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.state.toggle_mock_route(idx);
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new(("mock-rule-dup", idx))
                                                .label("Dup")
                                                .xsmall()
                                                .outline()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.state.duplicate_mock_rule(idx);
                                                    cx.notify();
                                                })),
                                        )
                                        .child(
                                            Button::new(("mock-rule-del", idx))
                                                .label("Del")
                                                .xsmall()
                                                .danger()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.state.remove_mock_route(idx);
                                                    cx.notify();
                                                })),
                                        ),
                                ),
                        )
                    })),
            )
    }

    fn trigger_mock_sample(&mut self, kind: MockSampleKind, cx: &mut Context<Self>) {
        let needs_csv = matches!(
            kind,
            MockSampleKind::DatasetCsv | MockSampleKind::AllExamples
        );
        let needs_png = matches!(
            kind,
            MockSampleKind::BinaryFile | MockSampleKind::AllExamples
        );

        if !needs_csv && !needs_png {
            self.state.insert_mock_sample(kind);
            cx.notify();
            return;
        }

        let csv_path = self.state.sample_products_csv_path();
        let png_path = self.state.sample_avatar_png_path();
        self.state.close_mock_dropdown();
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .spawn(async move {
                    if needs_csv {
                        if let Some(parent) = csv_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if !csv_path.exists() {
                            let _ = std::fs::write(
                                &csv_path,
                                aura_core::mock::SAMPLE_PRODUCTS_CSV,
                            );
                        }
                    }
                    if needs_png {
                        if let Some(parent) = png_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if !png_path.exists() {
                            let _ = std::fs::write(&png_path, aura_core::mock::SAMPLE_PNG_BYTES);
                        }
                    }
                })
                .await;

            this.update(cx, |this, cx| {
                this.state.insert_mock_sample(kind);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
