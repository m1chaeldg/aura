use super::RequestEditorView;
use crate::theme::subtle_surface;
use aura_core::templating::{resolve_builtin_dynamic, TemplateContext};
use gpui::*;
use gpui_kit::component::tag::Tag;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

const BUILTIN_DYNAMIC_DOCS: &[(&str, &str)] = &[
    ("{{$uuid}}", "Fresh UUID v4"),
    ("{{$timestamp}}", "Unix epoch seconds"),
    ("{{$isoTimestamp}}", "ISO-8601 UTC timestamp"),
    ("{{$randomInt}}", "Random integer (0..9999)"),
    ("{{$randomFloat}}", "Random float (0.00..100.00)"),
    ("{{$randomBool}}", "Random boolean"),
    ("{{$randomEmail}}", "Offline generated email"),
    ("{{$randomFullName}}", "Offline full name"),
    ("{{$faker.internet.email}}", "Faker email address"),
    ("{{$faker.person.fullName}}", "Faker full name"),
    ("{{$faker.location.city}}", "Faker city name"),
    ("{{$faker.company.name}}", "Faker company name"),
    ("{{$faker.commerce.price}}", "Faker price string"),
    ("{{$faker.lorem.sentence}}", "Faker placeholder sentence"),
];

impl RequestEditorView {
    pub(super) fn render_active_scope_vars_section(
        template_ctx: &TemplateContext,
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &App,
    ) -> Div {
        let field_bg = cx.theme().background;
        let surface = subtle_surface(cx);
        let radius = cx.theme().radius;

        let mut env_vars: Vec<(String, String)> = template_ctx
            .environment_vars
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        env_vars.sort_by(|a, b| a.0.cmp(&b.0));

        let mut col_vars: Vec<(String, String)> = template_ctx
            .collection_vars
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        col_vars.sort_by(|a, b| a.0.cmp(&b.0));

        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(normal)
                            .child("ACTIVE ENVIRONMENT & COLLECTION VARIABLES"),
                    )
                    .child(Tag::secondary().xsmall().child(format!(
                        "{} env · {} col",
                        env_vars.len(),
                        col_vars.len()
                    ))),
            )
            .child(if env_vars.is_empty() && col_vars.is_empty() {
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("No active environment or collection variables in scope.")
                    .into_any_element()
            } else {
                let mut list = v_flex().gap_1();
                for (scope, items) in [("ENV", env_vars), ("COL", col_vars)] {
                    for (k, v) in items {
                        list = list.child(
                            h_flex()
                                .justify_between()
                                .gap_2()
                                .px_2()
                                .py_1()
                                .rounded(radius)
                                .bg(field_bg)
                                .border_1()
                                .border_color(border)
                                .child(
                                    h_flex()
                                        .gap_2()
                                        .child(Tag::info().xsmall().child(scope))
                                        .child(
                                            div()
                                                .font_family("monospace")
                                                .text_xs()
                                                .text_color(normal)
                                                .child(format!("{{{{{k}}}}}")),
                                        ),
                                )
                                .child(
                                    div()
                                        .font_family("monospace")
                                        .text_xs()
                                        .text_color(muted)
                                        .truncate()
                                        .child(
                                            if aura_core::model::VariableItem::is_secret_uri(&v) {
                                                "•••••••• (secret)".to_string()
                                            } else {
                                                v
                                            },
                                        ),
                                ),
                        );
                    }
                }
                list.into_any_element()
            })
    }

    pub(super) fn render_builtin_dynamic_vars_section(
        border: Hsla,
        muted: Hsla,
        normal: Hsla,
        cx: &App,
    ) -> Div {
        let focus_border = cx.theme().primary;
        let field_bg = cx.theme().background;
        let surface = subtle_surface(cx);
        let radius = cx.theme().radius;

        v_flex()
            .gap_2()
            .p_3()
            .rounded(radius)
            .bg(surface)
            .border_1()
            .border_color(border)
            .child(
                h_flex()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(normal)
                            .child("BUILT-IN DYNAMIC & FAKER VARIABLES"),
                    )
                    .child(
                        Tag::secondary()
                            .xsmall()
                            .child(format!("{} built-ins", BUILTIN_DYNAMIC_DOCS.len())),
                    ),
            )
            .child({
                let mut grid = v_flex().gap_1();
                for (token, desc) in BUILTIN_DYNAMIC_DOCS {
                    let inner = token.trim_start_matches("{{").trim_end_matches("}}");
                    let sample = resolve_builtin_dynamic(inner).unwrap_or_default();
                    grid = grid.child(
                        h_flex()
                            .justify_between()
                            .gap_2()
                            .px_2()
                            .py_1()
                            .rounded(radius)
                            .bg(field_bg)
                            .border_1()
                            .border_color(border)
                            .child(
                                h_flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_family("monospace")
                                            .text_xs()
                                            .text_color(focus_border)
                                            .child(*token),
                                    )
                                    .child(div().text_xs().text_color(muted).child(*desc)),
                            )
                            .child(
                                div()
                                    .font_family("monospace")
                                    .text_xs()
                                    .text_color(muted)
                                    .max_w(px(220.))
                                    .truncate()
                                    .child(format!("e.g. {sample}")),
                            ),
                    );
                }
                grid
            })
    }
}
