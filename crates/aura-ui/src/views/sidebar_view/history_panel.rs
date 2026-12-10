//! Sidebar History Panel: Renders chronological, filterable API request/response history
//! with favorite toggling, quick re-send, and entry deletion.

use crate::app_state::AuraAppState;
use crate::stores::HistoryStatusFilter;
use crate::theme::{icon, method_color, status_color};
use aura_core::model::HistoryEntry;
use chrono::{Local, Utc};
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded, ButtonVariants};
use gpui_kit::component::empty::{Empty, EmptyDescription, EmptyHeader};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, Sizable};

/// Actions emitted by the Sidebar History panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarHistoryAction {
    Open(String),
    Resend(String),
    ToggleFavorite(String),
    Delete(String),
    ToggleFavoritesOnly,
    CycleMethodFilter,
    CycleStatusFilter,
    ClearNonFavorites,
}

pub fn render_history_panel<V: 'static>(
    state: &AuraAppState,
    search_input: Option<&Entity<InputState>>,
    cx: &mut Context<V>,
    on_action: impl Fn(&mut V, SidebarHistoryAction, &mut Window, &mut Context<V>) + 'static + Copy,
) -> Div {
    let border = cx.theme().sidebar_border;
    let text_muted = cx.theme().muted_foreground;
    let primary = cx.theme().primary;
    let hover_bg = cx.theme().list_hover;
    let amber = cx.theme().yellow;
    let red = cx.theme().red;

    let store = &state.history_store;
    let groups = store.grouped_entries(Utc::now());
    let fav_active = store.favorites_only;
    let method_label = store
        .method_filter
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "Method".to_string());
    let status_label = store.status_filter.label();
    let total_count = store.entries.len();
    let non_fav_count = store.entries.iter().filter(|e| !e.is_favorite).count();

    v_flex()
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_hidden()
        .child(
            v_flex()
                .flex_shrink_0()
                .gap_1p5()
                .px_2p5()
                .py_2()
                .border_b_1()
                .border_color(border)
                .when_some(search_input, |el, input| {
                    el.child(
                        Input::new(input)
                            .prefix(icon(IconName::Search).xsmall())
                            .xsmall(),
                    )
                })
                .child(
                    h_flex()
                        .gap_1()
                        .flex_wrap()
                        .child(
                            Button::new("history-filter-fav")
                                .label(if fav_active { "★ Fav" } else { "☆ Fav" })
                                .xsmall()
                                .when(fav_active, |b| b.primary())
                                .when(!fav_active, |b| b.ghost())
                                .rounded(ButtonRounded::Small)
                                .tooltip("Toggle favorites only")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        SidebarHistoryAction::ToggleFavoritesOnly,
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("history-filter-method")
                                .label(method_label)
                                .xsmall()
                                .when(store.method_filter.is_some(), |b| b.primary())
                                .when(store.method_filter.is_none(), |b| b.ghost())
                                .rounded(ButtonRounded::Small)
                                .tooltip("Cycle HTTP method filter")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        SidebarHistoryAction::CycleMethodFilter,
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("history-filter-status")
                                .label(status_label)
                                .xsmall()
                                .when(store.status_filter != HistoryStatusFilter::All, |b| {
                                    b.primary()
                                })
                                .when(store.status_filter == HistoryStatusFilter::All, |b| {
                                    b.ghost()
                                })
                                .rounded(ButtonRounded::Small)
                                .tooltip("Cycle status filter")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_action(
                                        this,
                                        SidebarHistoryAction::CycleStatusFilter,
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .when(non_fav_count > 0, |el| {
                            el.child(
                                Button::new("history-clear-btn")
                                    .icon(icon(IconName::Trash))
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .tooltip("Clear non-favorite history")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        on_action(
                                            this,
                                            SidebarHistoryAction::ClearNonFavorites,
                                            window,
                                            cx,
                                        );
                                    })),
                            )
                        }),
                ),
        )
        .child(if groups.is_empty() {
            let msg = if total_count == 0 {
                "No request history yet. Send a request to record it here."
            } else {
                "No history entries match the current filters."
            };
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .p_3()
                .child(Empty::new().header(
                    EmptyHeader::new().description(EmptyDescription::new().child(msg)),
                ))
                .into_any_element()
        } else {
            let mut list = v_flex()
                .id("sidebar-history-scroll")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scrollbar()
                .px_1p5()
                .py_1()
                .gap_1();

            for (bucket, entries) in groups {
                list = list.child(
                    div()
                        .px_2()
                        .pt_1p5()
                        .pb_0p5()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(text_muted)
                        .child(format!("{} ({})", bucket.label(), entries.len())),
                );
                for entry in entries {
                    list = list.child(render_history_row(
                        entry,
                        text_muted,
                        hover_bg,
                        primary,
                        amber,
                        red,
                        cx,
                        on_action,
                    ));
                }
            }
            list.into_any_element()
        })
}

#[allow(clippy::too_many_arguments)]
fn render_history_row<V: 'static>(
    entry: &HistoryEntry,
    text_muted: Hsla,
    hover_bg: Hsla,
    _primary: Hsla,
    amber: Hsla,
    red: Hsla,
    cx: &mut Context<V>,
    on_action: impl Fn(&mut V, SidebarHistoryAction, &mut Window, &mut Context<V>) + 'static + Copy,
) -> impl IntoElement {
    let id_open = entry.id.clone();
    let id_fav = entry.id.clone();
    let id_resend = entry.id.clone();
    let id_del = entry.id.clone();

    let method = entry.request.method;
    let m_color = method_color(&method, cx);
    let url_display = entry.display_url().to_string();
    let time_str = entry
        .timestamp
        .with_timezone(&Local)
        .format("%H:%M")
        .to_string();

    let (status_text, s_color) = match entry.status_code() {
        Some(code) => (format!("{code}"), status_color(code, cx)),
        None => (
            if entry.error.is_some() { "ERR" } else { "-" }.to_string(),
            red,
        ),
    };

    let fav_star = if entry.is_favorite { "★" } else { "☆" };
    let fav_color = if entry.is_favorite { amber } else { text_muted };
    let is_fav = entry.is_favorite;

    div()
        .id(SharedString::from(format!("history-row-{}", entry.id)))
        .group("history-row")
        .flex()
        .flex_col()
        .gap_0p5()
        .px_2()
        .py_1p5()
        .rounded(px(6.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(cx.listener(move |this, _, window, cx| {
            on_action(
                this,
                SidebarHistoryAction::Open(id_open.clone()),
                window,
                cx,
            );
        }))
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .gap_1()
                .child(
                    h_flex()
                        .items_center()
                        .gap_1p5()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(m_color)
                                .flex_shrink_0()
                                .child(method.as_str()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(s_color)
                                .flex_shrink_0()
                                .child(status_text),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(text_muted)
                                .flex_shrink_0()
                                .child(format!("{}ms", entry.duration_ms)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(text_muted)
                                .flex_shrink_0()
                                .child(time_str),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_0p5()
                        .flex_shrink_0()
                        .child(
                            Button::new(SharedString::from(format!(
                                "hist-fav-{}",
                                entry.id
                            )))
                            .label(fav_star)
                            .xsmall()
                            .ghost()
                            .rounded(ButtonRounded::Small)
                            .tooltip(if is_fav {
                                "Remove from favorites"
                            } else {
                                "Add to favorites"
                            })
                            .text_color(fav_color)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                on_action(
                                    this,
                                    SidebarHistoryAction::ToggleFavorite(id_fav.clone()),
                                    window,
                                    cx,
                                );
                            })),
                        )
                        .child(
                            div()
                                .invisible()
                                .group_hover("history-row", |s| s.visible())
                                .child(
                                    Button::new(SharedString::from(format!(
                                        "hist-resend-{}",
                                        entry.id
                                    )))
                                    .icon(icon(IconName::Send))
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .tooltip("Re-send request")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        on_action(
                                            this,
                                            SidebarHistoryAction::Resend(id_resend.clone()),
                                            window,
                                            cx,
                                        );
                                    })),
                                ),
                        )
                        .child(
                            div()
                                .invisible()
                                .group_hover("history-row", |s| s.visible())
                                .child(
                                    Button::new(SharedString::from(format!(
                                        "hist-del-{}",
                                        entry.id
                                    )))
                                    .icon(icon(IconName::X))
                                    .xsmall()
                                    .ghost()
                                    .rounded(ButtonRounded::Small)
                                    .tooltip("Delete entry")
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        cx.stop_propagation();
                                        on_action(
                                            this,
                                            SidebarHistoryAction::Delete(id_del.clone()),
                                            window,
                                            cx,
                                        );
                                    })),
                                ),
                        ),
                ),
        )
        .child(
            div()
                .text_xs()
                .truncate()
                .child(url_display),
        )
}
