pub mod button;
#[cfg(feature = "catalog")]
pub mod catalog;
#[cfg(feature = "context-menu")]
pub mod context_menu;
#[cfg(feature = "shader")]
pub mod fade;
pub mod hover_stack;
pub mod icons;
pub mod marquee;
pub mod modal;
pub mod offset;
#[cfg(feature = "player")]
pub mod player;
pub mod settings;
#[cfg(feature = "canvas")]
pub mod sparkline;
pub mod spinner;
pub mod status_bar;
pub mod styles;
pub mod transition;
pub mod util;

pub use crate::{
    button::{Button, button},
    hover_stack::{HoverStack, hover_stack},
    marquee::Marquee,
    modal::modal,
    offset::{VerticalOffset, offset_y},
    settings::{
        metric_box, settings_card, settings_danger_row, settings_header, settings_row, tokens,
    },
    spinner::Spinner,
    status_bar::{STATUS_BAR_CONTENT_HEIGHT, STATUS_BAR_HEIGHT, StatusBar, activity_indicator},
    transition::{FadeTransition, ease_out_cubic},
    util::{ScrollOffset, cmp_case_insensitive_fast, collapsible_size},
};

use std::borrow::Cow;

use iced::{
    Alignment, Border, Color, ContentFit, Element, Length,
    border::Radius,
    widget::{Widget, column, container, image, rule},
};

use cadence_theme::ThemeConfig;

#[cfg(feature = "catalog")]
pub use crate::catalog::{
    CATALOG_LIST_ART_SIZE, CATALOG_LIST_ROW_HEIGHT, CATALOG_ROW_SPACING, CATALOG_TILE_META_HEIGHT,
    CatalogRow, CatalogTile, catalog_cover_art, columns_for_width, sort_chip_list,
    view_mode_toggle,
};

#[cfg(feature = "context-menu")]
pub use crate::context_menu::{MenuEntry, render_context_menu, truncate_label};

#[cfg(feature = "player")]
pub use crate::player::{
    DurationStr, PlayerBar, PlayerBarActions, PlayerPlaybackState, PlayerTrackInfo,
    TRACK_ROW_HEIGHT, TrackRow, format_duration,
};

#[cfg(feature = "canvas")]
pub use crate::sparkline::Sparkline;

#[cfg(feature = "shader")]
pub use crate::fade::{
    SCROLL_BOTTOM_FADE_HEIGHT, SCROLLBAR_WIDTH, dithered_fade, scroll_edge_fade,
    with_floating_header_fade,
};

pub use cadence_font::Font;

/// A text widget configured with the given font and default UI size.
pub fn text<'a>(font: impl Into<Font>, content: impl Into<Cow<'a, str>>) -> iced::widget::Text<'a> {
    let ui_font = font.into();
    iced::widget::text(content.into())
        .font(ui_font.family)
        .size(f32::from(ui_font.size))
}

/// Horizontal 1px/Npx divider rule (vertical border separator between stacked elements).
pub fn border_vert<'a, M: 'a>(width: f32, color: Color) -> Element<'a, M> {
    rule::horizontal(width)
        .style(styles::border_rule(color))
        .boxed()
}

/// Vertical 1px/Npx divider rule (horizontal border separator between side-by-side elements).
pub fn border_hori<'a, M: 'a>(width: f32, color: Color) -> Element<'a, M> {
    rule::vertical(width)
        .style(styles::border_rule(color))
        .boxed()
}

/// Alias for [`border_vert`] (a horizontal rule line).
pub fn divider_h<'a, M: 'a>(thickness: f32, color: Color) -> Element<'a, M> {
    border_vert(thickness, color)
}

/// Alias for [`border_hori`] (a vertical rule line).
pub fn divider_v<'a, M: 'a>(thickness: f32, color: Color) -> Element<'a, M> {
    border_hori(thickness, color)
}

/// A reusable chip button with active state styling.
pub fn chip<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    label: impl Into<Cow<'a, str>>,
    is_active: bool,
    on_press: M,
) -> Element<'a, M> {
    let font = font.into();
    button(text(font, label).size(font.px(11.0)).color(if is_active {
        theme_cfg.primary
    } else {
        theme_cfg.text_muted
    }))
    .padding([3, 6])
    .style(styles::ghost_button(theme_cfg, is_active))
    .on_press(on_press)
    .boxed()
}

/// A reusable chip button with an icon and label.
pub fn chip_with_icon<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    icon_svg: &'static str,
    label: impl Into<Cow<'a, str>>,
    is_active: bool,
    on_press: M,
) -> Element<'a, M> {
    let font = font.into();
    let color = if is_active {
        theme_cfg.primary
    } else {
        theme_cfg.text_muted
    };

    button(
        iced::widget::row![
            icons::icon(icon_svg, 13.0, color),
            iced::widget::Space::new().width(4),
            text(font, label).size(font.px(11.0)).color(color),
        ]
        .align_y(Alignment::Center),
    )
    .padding([3, 6])
    .style(styles::ghost_button(theme_cfg, is_active))
    .on_press(on_press)
    .boxed()
}

/// A centered empty state view with a title and muted description.
pub fn empty_state<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    subtitle: impl Into<Cow<'a, str>>,
) -> Element<'a, M> {
    let font = font.into();
    container(
        column![
            text(font, title).size(font.px(16.0)).color(theme_cfg.text),
            text(font, subtitle)
                .size(font.px(13.0))
                .color(theme_cfg.text_muted),
        ]
        .spacing(8)
        .align_x(Alignment::Center),
    )
    .padding(40)
    .width(Length::Fill)
    .align_x(Alignment::Center)
    .boxed()
}

/// A container displaying a cover/thumbnail image or a fallback vector icon placeholder.
pub fn cover_art<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    cover: Option<&image::Handle>,
    size: f32,
    radius: impl Into<Radius>,
    fallback_icon_svg: &'static str,
    fallback_icon_size: f32,
    fallback_icon_color: Color,
) -> Element<'a, M> {
    let radius: Radius = radius.into();
    let border_color = theme_cfg.border;
    let placeholder_bg = theme_cfg.surface;

    match cover {
        Some(handle) => container(
            image(handle.clone())
                .width(Length::Fixed(size))
                .height(Length::Fixed(size))
                .content_fit(ContentFit::Cover)
                .border_radius(radius),
        )
        .width(size)
        .height(size)
        .center_x(size)
        .center_y(size)
        .clip(true)
        .style(move |_theme| container::Style {
            border: Border {
                radius,
                color: border_color,
                width: 1.0,
            },
            ..Default::default()
        })
        .boxed(),
        None => container(icons::icon(
            fallback_icon_svg,
            fallback_icon_size,
            fallback_icon_color,
        ))
        .width(size)
        .height(size)
        .center_x(size)
        .center_y(size)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::Color(placeholder_bg)),
            border: Border {
                radius,
                color: border_color,
                width: 1.0,
            },
            ..Default::default()
        })
        .boxed(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adaptive_cjk_text_creation() {
        let font = iced::Font::DEFAULT;
        let _ascii = text(font, "The Beatles - Abbey Road");
        let _japanese = text(font, "宇多田ヒカル - First Love");
        let _chinese = text(font, "周杰伦 - 范特西");
        let _korean = text(font, "아이유 - Palette");
    }

    #[test]
    fn test_core_components_render() {
        let theme_cfg = ThemeConfig::default();
        let _chip: Element<'_, ()> = chip(&theme_cfg, Font::DEFAULT, "Chip", true, ());
        let _empty: Element<'_, ()> =
            empty_state(&theme_cfg, Font::DEFAULT, "Empty", "Nothing here");
        let _art: Element<'_, ()> = cover_art(
            &theme_cfg,
            None,
            48.0,
            theme_cfg.border_radius.sm,
            icons::DISC_SVG,
            20.0,
            theme_cfg.text_muted,
        );
        let _bar: Element<'_, ()> = iced::widget::progress_bar(0.0..=1.0, 0.5)
            .style(styles::progress_bar_style(&theme_cfg))
            .boxed();
        let _colored_bar: Element<'_, ()> = iced::widget::progress_bar(0.0..=1.0, 0.75)
            .style(styles::progress_bar_style_with_color(
                &theme_cfg,
                theme_cfg.success,
            ))
            .boxed();
    }
}
