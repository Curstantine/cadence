use std::borrow::Cow;

use iced::border::Radius;
use iced::widget::button::{Status as ButtonStatus, Style as ButtonStyle};
use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{Space, Widget, column, container, image, row};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, Shadow};

use cadence_definitions::{SortDirection, ViewMode};
use cadence_font::Font;
use cadence_theme::ThemeConfig;

use crate::{button, chip_with_icon, hover_stack, icons, styles, text};

/// Fixed pixel height of a single catalog list row.
pub const CATALOG_LIST_ROW_HEIGHT: f32 = 56.0;
/// Size of the leading artwork box in list rows.
pub const CATALOG_LIST_ART_SIZE: f32 = 42.0;
/// Fixed height of the metadata block under a grid tile.
pub const CATALOG_TILE_META_HEIGHT: f32 = 64.0;
/// Vertical and horizontal gap between catalog rows/tiles.
pub const CATALOG_ROW_SPACING: f32 = 14.0;
/// Width of the right-hand details column in list rows.
const DETAILS_WIDTH: f32 = 100.0;

/// Computes how many tiles of `tile_width` fit inside `viewport_width` after `horizontal_padding`.
pub fn columns_for_width(viewport_width: f32, tile_width: u32, horizontal_padding: f32) -> usize {
    let tile = tile_width as f32;
    let usable = (viewport_width - horizontal_padding).max(tile);
    (((usable + CATALOG_ROW_SPACING) / (tile + CATALOG_ROW_SPACING)).floor() as usize).max(1)
}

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

/// A unified sort chip list with a `"Sort:"` label and multiple sort chips.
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

/// A single catalog list row with leading artwork, title/subtitle, optional details,
/// and a hover-revealed play button centered over the cover artwork.
pub struct CatalogRow<'a, M> {
    pub theme: &'a ThemeConfig,
    pub font: Font,
    pub leading: Element<'a, M>,
    pub title: Cow<'a, str>,
    pub subtitle_left: Cow<'a, str>,
    pub subtitle_right: Cow<'a, str>,
    pub details: Option<(Cow<'a, str>, Cow<'a, str>)>,
    pub on_select: M,
    pub on_play: M,
    pub on_right_press: Option<M>,
    pub width: Length,
    pub height: Length,
}

impl<'a, M: Clone + 'static> CatalogRow<'a, M> {
    pub fn view(self) -> Element<'a, M> {
        let Self {
            theme: theme_cfg,
            font,
            leading,
            title,
            subtitle_left,
            subtitle_right,
            details,
            on_select,
            on_play,
            on_right_press,
            width,
            height,
        } = self;

        let play_overlay = button(
            container(icons::icon(icons::PLAY_SVG, 16.0, Color::WHITE))
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .width(CATALOG_LIST_ART_SIZE)
        .height(CATALOG_LIST_ART_SIZE)
        .padding(0)
        .interaction(iced::mouse::Interaction::Pointer)
        .style(move |_theme, status| {
            let bg = match status {
                ButtonStatus::Pressed => Color::from_rgba(0.0, 0.0, 0.0, 0.65),
                ButtonStatus::Hovered => Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                _ => Color::TRANSPARENT,
            };
            ButtonStyle {
                background: Some(Background::Color(bg)),
                border: Border {
                    radius: theme_cfg.border_radius.sm,
                    ..Default::default()
                },
                shadow: Shadow::default(),
                snap: false,
                text_color: Color::WHITE,
            }
        })
        .on_press(on_play);

        let cover_with_play = hover_stack(leading, play_overlay).reveal_on_hover(true);

        let mut subtitle = row![
            text(font, subtitle_left)
                .size(font.px(11.0))
                .color(theme_cfg.text_muted)
        ];
        if !subtitle_right.is_empty() {
            subtitle = subtitle
                .push(
                    text(font, " • ")
                        .size(font.px(11.0))
                        .color(theme_cfg.text_muted)
                        .boxed(),
                )
                .push(
                    text(font, subtitle_right)
                        .size(font.px(11.0))
                        .color(theme_cfg.text_muted)
                        .boxed(),
                );
        }

        let title_block = column![
            text(font, title)
                .size(font.px(13.0))
                .color(theme_cfg.text)
                .wrapping(Wrapping::None)
                .ellipsis(Ellipsis::End),
            subtitle,
        ]
        .spacing(2)
        .width(Length::Fill);

        let mut row_content = row![cover_with_play, Space::new().width(12), title_block].spacing(4);

        if let Some((top, bottom)) = details {
            let details_col = column![
                text(font, top)
                    .size(font.px(12.0))
                    .color(theme_cfg.text_muted),
                text(font, bottom)
                    .size(font.px(11.0))
                    .color(theme_cfg.text_muted),
            ]
            .spacing(2)
            .align_x(Alignment::End)
            .width(DETAILS_WIDTH);
            row_content = row_content.push(details_col.boxed());
        }

        let row_content = row_content
            .align_y(Alignment::Center)
            .height(Length::Fill)
            .padding(Padding {
                left: 16.0,
                right: 20.0,
                ..Default::default()
            });

        let select_btn = button(row_content)
            .style(styles::list_row(theme_cfg))
            .padding(0)
            .width(width)
            .height(height)
            .on_press(on_select);

        match on_right_press {
            Some(msg) => iced::widget::mouse_area(select_btn)
                .on_right_press(msg)
                .boxed(),
            None => select_btn.boxed(),
        }
    }
}

/// A single catalog grid tile with square artwork on top, three-line metadata
/// block below, and play/shuffle overlay buttons anchored to the artwork.
pub struct CatalogTile<'a, M> {
    pub theme: &'a ThemeConfig,
    pub font: Font,
    pub tile_width: f32,
    pub leading: Element<'a, M>,
    pub title: Cow<'a, str>,
    pub mid_left: Cow<'a, str>,
    pub mid_right: Cow<'a, str>,
    pub bottom_left: Cow<'a, str>,
    pub bottom_right: Cow<'a, str>,
    pub on_select: M,
    pub on_play: M,
    pub on_shuffle: M,
    pub on_right_press: Option<M>,
}

impl<'a, M: Clone + 'static> CatalogTile<'a, M> {
    pub fn view(self) -> Element<'a, M> {
        let Self {
            theme: theme_cfg,
            font,
            tile_width: tile_w,
            leading,
            title,
            mid_left,
            mid_right,
            bottom_left,
            bottom_right,
            on_select,
            on_play,
            on_shuffle,
            on_right_press,
        } = self;

        let meta = container(
            column![
                text(font, title)
                    .size(font.px(13.0))
                    .width(Length::Fill)
                    .wrapping(Wrapping::None)
                    .ellipsis(Ellipsis::End),
                row![
                    text(font, mid_left)
                        .size(font.px(11.0))
                        .color(theme_cfg.text_muted)
                        .width(Length::Fill)
                        .wrapping(Wrapping::None)
                        .ellipsis(Ellipsis::End),
                    text(font, mid_right)
                        .size(font.px(11.0))
                        .color(theme_cfg.text_muted),
                ]
                .align_y(Alignment::Center),
                if bottom_right.is_empty() {
                    row![
                        text(font, bottom_left)
                            .size(font.px(10.0))
                            .color(theme_cfg.text_muted)
                            .width(Length::Fill)
                            .wrapping(Wrapping::None)
                            .ellipsis(Ellipsis::End),
                    ]
                    .align_y(Alignment::Center)
                } else {
                    row![
                        text(font, bottom_left)
                            .size(font.px(10.0))
                            .color(theme_cfg.text_muted),
                        Space::new().width(Length::Fill),
                        text(font, bottom_right)
                            .size(font.px(10.0))
                            .color(theme_cfg.text_muted),
                    ]
                    .align_y(Alignment::Center)
                },
            ]
            .spacing(3)
            .padding(8),
        )
        .width(tile_w)
        .height(CATALOG_TILE_META_HEIGHT);

        let meta_btn = button(meta)
            .style(styles::tile(theme_cfg))
            .padding(0)
            .on_press(on_select);

        let play_btn = button(icons::icon(icons::PLAY_SVG, 14.0, theme_cfg.text))
            .style(styles::icon_control_button(theme_cfg))
            .padding(4)
            .interaction(iced::mouse::Interaction::Pointer)
            .on_press(on_play);

        let shuffle_btn = button(icons::icon(icons::SHUFFLE_SVG, 14.0, theme_cfg.text))
            .style(styles::icon_control_button(theme_cfg))
            .padding(4)
            .interaction(iced::mouse::Interaction::Pointer)
            .on_press(on_shuffle);

        let actions = container(row![play_btn, shuffle_btn].spacing(4))
            .width(tile_w)
            .height(tile_w)
            .align_x(Alignment::End)
            .align_y(Alignment::End)
            .padding(6);

        let cover_block = hover_stack(leading, actions.boxed());

        let card_content = column![cover_block, meta_btn]
            .width(tile_w)
            .height(tile_w + CATALOG_TILE_META_HEIGHT);

        match on_right_press {
            Some(msg) => iced::widget::mouse_area(card_content)
                .on_right_press(msg)
                .boxed(),
            None => card_content.boxed(),
        }
    }
}

/// An interactive catalog cover displaying artwork or a fallback placeholder icon.
#[allow(clippy::too_many_arguments)]
pub fn catalog_cover_art<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    cover: Option<&image::Handle>,
    size: f32,
    radius: impl Into<Radius>,
    fallback_icon_svg: &'static str,
    fallback_icon_size: f32,
    fallback_icon_color: Color,
    on_press: M,
) -> Element<'a, M> {
    let radius: Radius = radius.into();
    let border_color = theme_cfg.border;

    match cover {
        Some(handle) => {
            let inner_radius = Radius {
                top_left: (radius.top_left - 1.0).max(0.0),
                top_right: (radius.top_right - 1.0).max(0.0),
                bottom_right: (radius.bottom_right - 1.0).max(0.0),
                bottom_left: (radius.bottom_left - 1.0).max(0.0),
            };

            let image_layer = container(
                image(handle.clone())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .content_fit(ContentFit::Cover)
                    .border_radius(inner_radius),
            )
            .width(size)
            .height(size)
            .padding(1)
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
            });

            let overlay_btn = button(Space::new().width(Length::Fill).height(Length::Fill))
                .width(size)
                .height(size)
                .style(move |_theme, status| {
                    let bg = match status {
                        ButtonStatus::Active => Color::TRANSPARENT,
                        ButtonStatus::Hovered => Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                        ButtonStatus::Pressed => Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                        ButtonStatus::Disabled => Color::TRANSPARENT,
                    };
                    ButtonStyle {
                        background: Some(Background::Color(bg)),
                        border: Border {
                            radius,
                            color: border_color,
                            width: 1.0,
                        },
                        snap: false,
                        ..Default::default()
                    }
                })
                .on_press(on_press);

            iced::widget::stack([image_layer.boxed(), overlay_btn.boxed()]).boxed()
        }
        None => {
            let placeholder_bg = theme_cfg.surface;
            let placeholder_hover_bg = theme_cfg.surface_hover;

            let placeholder_content = container(icons::icon(
                fallback_icon_svg,
                fallback_icon_size,
                fallback_icon_color,
            ))
            .width(size)
            .height(size)
            .center_x(size)
            .center_y(size);

            button(placeholder_content)
                .width(size)
                .height(size)
                .padding(0)
                .style(move |_theme, status| {
                    let bg = match status {
                        ButtonStatus::Active => placeholder_bg,
                        ButtonStatus::Hovered => placeholder_hover_bg,
                        ButtonStatus::Pressed => placeholder_hover_bg,
                        ButtonStatus::Disabled => placeholder_bg,
                    };
                    ButtonStyle {
                        background: Some(Background::Color(bg)),
                        border: Border {
                            radius,
                            color: border_color,
                            width: 1.0,
                        },
                        shadow: Shadow::default(),
                        snap: true,
                        text_color: Color::TRANSPARENT,
                    }
                })
                .on_press(on_press)
                .boxed()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Msg {
        Noop,
        Sort(u8),
        Mode(ViewMode),
    }

    #[test]
    fn test_catalog_tile_and_row_render() {
        let theme_cfg = ThemeConfig::default();
        let tile = CatalogTile {
            theme: &theme_cfg,
            font: Font::DEFAULT,
            tile_width: 180.0,
            leading: Space::new().boxed(),
            title: "Very Long Album Title That Exceeds Normal Card Boundaries".into(),
            mid_left: "Very Long Artist Name".into(),
            mid_right: "2024".into(),
            bottom_left: "12 tracks".into(),
            bottom_right: "45:00".into(),
            on_select: Msg::Noop,
            on_play: Msg::Noop,
            on_shuffle: Msg::Noop,
            on_right_press: None,
        };
        let _rendered = tile.view();

        let row = CatalogRow {
            theme: &theme_cfg,
            font: Font::DEFAULT,
            leading: Space::new().boxed(),
            title: "Very Long Album Title".into(),
            subtitle_left: "Very Long Artist Name".into(),
            subtitle_right: "2024".into(),
            details: Some(("12 tracks".into(), "45:00".into())),
            on_select: Msg::Noop,
            on_play: Msg::Noop,
            on_right_press: None,
            width: Length::Fill,
            height: Length::Fixed(CATALOG_LIST_ROW_HEIGHT),
        };
        let _rendered_row = row.view();
    }

    #[test]
    fn test_catalog_cover_art_and_toggles() {
        let theme_cfg = ThemeConfig::default();
        let _cover = catalog_cover_art(
            &theme_cfg,
            None,
            160.0,
            theme_cfg.border_radius.md,
            icons::DISC_SVG,
            50.0,
            theme_cfg.primary,
            Msg::Noop,
        );
        let _mode = view_mode_toggle(&theme_cfg, Font::DEFAULT, ViewMode::Tile, Msg::Mode);
        let _sort = sort_chip_list(
            &theme_cfg,
            Font::DEFAULT,
            &[("Title", 0u8), ("Year", 1u8)],
            0u8,
            SortDirection::Ascending,
            Msg::Sort,
        );
        assert_eq!(columns_for_width(800.0, 140, 32.0), 5);
    }
}
