use std::borrow::Cow;

use iced::{
    Alignment, Border, Color, ContentFit, Element, Length,
    border::Radius,
    widget::{Space, Widget, column, container, image, row, rule},
};

pub mod button;
pub mod font;
pub mod hover_stack;
pub mod icons;
pub mod marquee;
pub mod offset;
pub mod scroll;
pub mod spinner;
pub mod styles;
pub mod theme;

#[cfg(feature = "catalog")]
pub mod catalog;
#[cfg(feature = "context-menu")]
pub mod context_menu;
#[cfg(feature = "player")]
pub mod player;
#[cfg(feature = "settings")]
pub mod settings;
#[cfg(feature = "titlebar")]
pub mod titlebar;

pub use crate::{
    button::{Button, button},
    font::Font,
    hover_stack::{HoverStack, hover_stack},
    marquee::Marquee,
    offset::{VerticalOffset, offset_y},
    scroll::{ScrollOffset, collapsible_size},
    spinner::Spinner,
    theme::{BorderRadiusConfig, DEFAULT_THEME_NAME, ThemeConfig},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewMode {
    #[default]
    List,
    Tile,
}

/// A text widget configured with the given font and default UI size.
pub fn text<'a>(font: impl Into<Font>, content: impl Into<Cow<'a, str>>) -> iced::widget::Text<'a> {
    let ui_font = font.into();
    iced::widget::text(content.into())
        .font(ui_font.family)
        .size(f32::from(ui_font.size))
}

pub fn border_vert<'a, M: 'a>(width: f32, color: Color) -> Element<'a, M> {
    rule::horizontal(width)
        .style(styles::border_rule(color))
        .boxed()
}

pub fn border_hori<'a, M: 'a>(width: f32, color: Color) -> Element<'a, M> {
    rule::vertical(width)
        .style(styles::border_rule(color))
        .boxed()
}

/// A reusable chip button with active state styling.
pub fn chip<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    label: impl Into<String>,
    is_active: bool,
    on_press: M,
) -> Element<'a, M> {
    let font = font.into();
    button(
        text(font, label.into())
            .size(font.px(11.0))
            .color(if is_active {
                theme_cfg.primary
            } else {
                theme_cfg.text_muted
            }),
    )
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
    label: impl Into<String>,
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
        row![
            icons::icon(icon_svg, 13.0, color),
            Space::new().width(4),
            text(font, label.into()).size(font.px(11.0)).color(color),
        ]
        .align_y(Alignment::Center),
    )
    .padding([3, 6])
    .style(styles::ghost_button(theme_cfg, is_active))
    .on_press(on_press)
    .boxed()
}

/// A chip button representing a view mode (List or Tiles).
fn view_mode_chip<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    mode: ViewMode,
    is_active: bool,
    on_press: M,
) -> Element<'a, M> {
    let (icon_svg, label) = match mode {
        ViewMode::Tile => (icons::GRID_VIEW_SVG, "Tiles"),
        ViewMode::List => (icons::LIST_VIEW_SVG, "List"),
    };
    chip_with_icon(theme_cfg, font, icon_svg, label, is_active, on_press)
}

/// A unified view mode toggle row containing List and Tiles mode chips.
pub fn view_mode_toggle<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    active_mode: ViewMode,
    on_change: impl Fn(ViewMode) -> M,
) -> Element<'a, M> {
    let font = font.into();
    row![
        view_mode_chip(
            theme_cfg,
            font,
            ViewMode::List,
            active_mode == ViewMode::List,
            on_change(ViewMode::List),
        ),
        view_mode_chip(
            theme_cfg,
            font,
            ViewMode::Tile,
            active_mode == ViewMode::Tile,
            on_change(ViewMode::Tile),
        ),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .boxed()
}

/// A sort chip displaying the field label and an active sort direction indicator arrow.
fn sort_chip<'a, T: Copy + PartialEq, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    label: &'a str,
    field: T,
    active_field: T,
    sort_dir: SortDirection,
    on_press: M,
) -> Element<'a, M> {
    let is_active = active_field == field;
    let text_color = if is_active {
        theme_cfg.primary
    } else {
        theme_cfg.text_muted
    };

    let content: Element<'a, M> = if is_active {
        let sort_icon_svg = match sort_dir {
            SortDirection::Ascending => icons::CHEVRON_UP_SVG,
            SortDirection::Descending => icons::CHEVRON_DOWN_SVG,
        };
        row![
            text(font, label).size(font.px(11.0)).color(text_color),
            Space::new().width(3),
            icons::icon(sort_icon_svg, 11.0, text_color),
        ]
        .align_y(Alignment::Center)
        .boxed()
    } else {
        text(font, label)
            .size(font.px(11.0))
            .color(text_color)
            .boxed()
    };

    button(content)
        .padding([3, 6])
        .style(styles::ghost_button(theme_cfg, is_active))
        .on_press(on_press)
        .boxed()
}

/// A unified sort chip list with a "Sort:" label and multiple sort chips.
pub fn sort_chip_list<'a, T: Copy + PartialEq, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    options: &[(&'a str, T)],
    active_field: T,
    sort_dir: SortDirection,
    on_press: impl Fn(T) -> M,
) -> Element<'a, M> {
    let font = font.into();
    let mut sort_row = row![
        text(font, "Sort:")
            .size(font.px(11.0))
            .color(theme_cfg.text_muted),
        Space::new().width(4),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    for &(label, field) in options {
        sort_row = sort_row.push(sort_chip(
            theme_cfg,
            font,
            label,
            field,
            active_field,
            sort_dir,
            on_press(field),
        ));
    }

    sort_row.boxed()
}

/// A centered empty state view with a title and muted description.
pub fn empty_state<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: &'a str,
    subtitle: &'a str,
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

/// A container displaying cover art image or a fallback vector icon placeholder.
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

/// A self-contained rotating spinner and status label powered by [`Spinner`].
pub fn loading_indicator<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    label: impl Into<Cow<'a, str>>,
) -> Element<'a, M> {
    let font = font.into();
    let handle = iced::widget::svg::Handle::from_memory(icons::REFRESH_SVG.as_bytes());
    let spinner = Spinner::new(handle).size(11.0).color(theme_cfg.text_muted);

    row![
        spinner,
        text(font, label)
            .size(font.px(11.0))
            .line_height(1.0)
            .color(theme_cfg.text_muted),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum TestMessage {
        Chip,
        ViewMode(ViewMode),
        Sort(u8),
    }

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
        let font = Font::DEFAULT;

        let _c = chip(&theme_cfg, font, "All", true, TestMessage::Chip);
        let _ci = chip_with_icon(
            &theme_cfg,
            font,
            icons::PALETTE_SVG,
            "Theme",
            false,
            TestMessage::Chip,
        );
        let _vm = view_mode_toggle(&theme_cfg, font, ViewMode::List, TestMessage::ViewMode);
        let _sc = sort_chip_list(
            &theme_cfg,
            font,
            &[("Name", 0u8), ("Date", 1u8)],
            0u8,
            SortDirection::Ascending,
            TestMessage::Sort,
        );
        let _es: Element<'_, TestMessage> =
            empty_state(&theme_cfg, font, "Nothing here", "Try another filter");
        let _ca: Element<'_, TestMessage> = cover_art(
            &theme_cfg,
            None,
            48.0,
            theme_cfg.border_radius.sm,
            icons::DISC_SVG,
            20.0,
            theme_cfg.text_muted,
        );
        let _li: Element<'_, TestMessage> = loading_indicator(&theme_cfg, font, "Loading items...");
    }
}
