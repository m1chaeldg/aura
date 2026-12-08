//! Shared GPUI Kit Design Guide theme helpers and semantic mappings for Aura.

use aura_core::model::{HttpMethod, RequestProtocol};
use gpui::{App, Hsla, Image, ImageFormat};
use gpui_kit::assets::IconName;
use gpui_kit::component::tag::TagVariant;
use gpui_kit::component::{ActiveTheme as _, ColorName, Icon};
use std::sync::{Arc, OnceLock};

/// Returns the embedded Aura application icon image, cached across renders.
pub fn app_icon() -> Arc<Image> {
    static APP_ICON: OnceLock<Arc<Image>> = OnceLock::new();
    APP_ICON
        .get_or_init(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../../assets/aura.png").to_vec(),
            ))
        })
        .clone()
}

/// Builds a GPUI Kit `Icon` from the full bundled Lucide icon catalog.
pub fn icon(name: IconName) -> Icon {
    Icon::from(name)
}

/// Maps an HTTP method to a semantic theme accent color from `cx.theme()`.
pub fn method_color(method: &HttpMethod, cx: &App) -> Hsla {
    match method {
        HttpMethod::GET => cx.theme().blue,
        HttpMethod::POST => cx.theme().green,
        HttpMethod::PUT => cx.theme().yellow,
        HttpMethod::PATCH => cx.theme().magenta,
        HttpMethod::DELETE => cx.theme().red,
        HttpMethod::HEAD | HttpMethod::OPTIONS => cx.theme().cyan,
    }
}

/// Maps an HTTP method to a semantic GPUI Kit `TagVariant`.
pub fn method_tag_variant(method: &HttpMethod) -> TagVariant {
    match method {
        HttpMethod::GET => TagVariant::Info,
        HttpMethod::POST => TagVariant::Success,
        HttpMethod::PUT => TagVariant::Warning,
        HttpMethod::PATCH => TagVariant::Color(ColorName::Purple),
        HttpMethod::DELETE => TagVariant::Danger,
        HttpMethod::HEAD | HttpMethod::OPTIONS => TagVariant::Color(ColorName::Cyan),
    }
}

/// Maps a request protocol to a semantic GPUI Kit `TagVariant`.
pub fn protocol_tag_variant(proto: RequestProtocol) -> TagVariant {
    match proto {
        RequestProtocol::Http => TagVariant::Secondary,
        RequestProtocol::Graphql => TagVariant::Color(ColorName::Pink),
        RequestProtocol::Websocket => TagVariant::Success,
        RequestProtocol::Sse => TagVariant::Info,
        RequestProtocol::Grpc => TagVariant::Color(ColorName::Purple),
        RequestProtocol::Soap => TagVariant::Warning,
    }
}

/// Maps a request protocol to a semantic theme accent color.
pub fn protocol_color(proto: RequestProtocol, cx: &App) -> Hsla {
    match proto {
        RequestProtocol::Http => cx.theme().muted_foreground,
        RequestProtocol::Graphql => cx.theme().magenta,
        RequestProtocol::Websocket => cx.theme().green,
        RequestProtocol::Sse => cx.theme().blue,
        RequestProtocol::Grpc => cx.theme().cyan,
        RequestProtocol::Soap => cx.theme().yellow,
    }
}

/// Maps an HTTP status code to a semantic theme color from `cx.theme()`.
pub fn status_color(status: u16, cx: &App) -> Hsla {
    match status {
        200..=299 => cx.theme().green,
        300..=399 => cx.theme().blue,
        400..=499 => cx.theme().yellow,
        _ => cx.theme().red,
    }
}

/// Maps an HTTP status code to a semantic GPUI Kit `TagVariant`.
pub fn status_tag_variant(status: u16) -> TagVariant {
    match status {
        200..=299 => TagVariant::Success,
        300..=399 => TagVariant::Info,
        400..=499 => TagVariant::Warning,
        _ => TagVariant::Danger,
    }
}

/// Subtle elevated panel surface for grouped headers, filter bars, and banners.
pub fn subtle_surface(cx: &App) -> Hsla {
    cx.theme().secondary.opacity(0.35)
}

/// Table header background surface derived cleanly from the active theme.
pub fn table_header_bg(cx: &App) -> Hsla {
    cx.theme().list_head
}

/// Color used to highlight resolved `{{...}}` template expressions.
pub fn template_resolved_color(cx: &App) -> Hsla {
    cx.theme().green
}

/// Color used to highlight unresolved `{{...}}` template expressions.
pub fn template_unresolved_color(cx: &App) -> Hsla {
    cx.theme().red
}
