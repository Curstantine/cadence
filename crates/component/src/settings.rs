use std::borrow::Cow;

use iced::{
    Alignment, Border, Color, Element, Length, Padding,
    widget::{Space, Widget, column, container, row},
};

use cadence_font::Font;
use cadence_theme::ThemeConfig;

/// Shared layout spacing and sizing tokens used across settings and form views.
pub mod tokens {
    use iced::Padding;

    pub const PAGE_SPACING: f32 = 18.0;
    pub const PAGE_PADDING: Padding = Padding {
        top: 18.0,
        right: 24.0,
        bottom: 38.0,
        left: 24.0,
    };

    pub const SIDEBAR_WIDTH: f32 = 220.0;
    pub const SIDEBAR_PADDING: [f32; 2] = [8.0, 12.0];
    pub const SIDEBAR_HEADER_SPACING: f32 = 2.0;
    pub const SIDEBAR_ITEM_SPACING: f32 = 1.0;

    pub const CARD_SPACING: f32 = 4.0;
    pub const SECTION_SPACING: f32 = 12.0;
    pub const FORM_FIELD_SPACING: f32 = 4.0;
    pub const CHIP_ROW_SPACING: f32 = 4.0;

    pub const BUTTON_PADDING_SM: [f32; 2] = [4.0, 8.0];
    pub const BUTTON_PADDING_MD: [f32; 2] = [6.0, 12.0];
    pub const INPUT_PADDING: [f32; 2] = [5.0, 8.0];
    pub const BANNER_PADDING: [f32; 2] = [6.0, 10.0];
    pub const ROW_ITEM_PADDING: [f32; 2] = [5.0, 8.0];
    pub const EMPTY_STATE_PADDING: f32 = 20.0;
    pub const PREVIEW_BOX_PADDING: f32 = 12.0;

    pub const SPACE_SM: f32 = 4.0;
    pub const SPACE_MD: f32 = 6.0;
    pub const SPACE_LG: f32 = 10.0;

    pub const TOGGLER_SIZE: f32 = 14.0;
    pub const SETTING_DROPDOWN_WIDTH: f32 = 250.0;
    pub const SETTING_SLIDER_WIDTH: f32 = 160.0;
}

/// A section header for settings pages with an optional muted description.
pub fn settings_header<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    description: Option<impl Into<Cow<'a, str>>>,
) -> Element<'a, M> {
    let font = font.into();
    let mut header = column![
        text_widget(font, title)
            .size(font.px(20.0))
            .color(theme_cfg.text)
    ];

    if let Some(desc) = description {
        header = header.push(
            text_widget(font, desc)
                .size(font.px(12.0))
                .color(theme_cfg.text_muted)
                .boxed(),
        );
    }

    header.spacing(4).boxed()
}

/// A card container with a primary colored title header.
pub fn settings_card<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    content: Element<'a, M>,
) -> Element<'a, M> {
    let font = font.into();
    column![
        text_widget(font, title)
            .size(font.px(11.0))
            .color(theme_cfg.primary),
        Space::new().height(4),
        crate::border_vert(1.0, theme_cfg.border),
        Space::new().height(12),
        content
    ]
    .boxed()
}

/// A metric card displaying a prominent value and muted label.
pub fn metric_box<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    label: impl Into<Cow<'a, str>>,
    value: impl Into<Cow<'a, str>>,
) -> Element<'a, M> {
    let font = font.into();
    container(
        column![
            text_widget(font, value)
                .size(font.px(16.0))
                .color(theme_cfg.text),
            text_widget(font, label)
                .size(font.px(11.0))
                .color(theme_cfg.text_muted),
        ]
        .spacing(2)
        .padding(Padding::from([8, 12])),
    )
    .style(move |_theme| container::Style {
        background: Some(iced::Background::Color(theme_cfg.surface)),
        border: Border {
            radius: theme_cfg.border_radius.sm,
            color: theme_cfg.border,
            width: 1.0,
        },
        ..Default::default()
    })
    .width(Length::FillPortion(1))
    .boxed()
}

fn settings_row_with_color<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    title: impl Into<Cow<'a, str>>,
    title_color: Color,
    subtitle: impl Into<Cow<'a, str>>,
    control: impl Widget<M, iced::Theme, iced::Renderer> + 'a,
) -> Element<'a, M> {
    row![
        column![
            text_widget(font, title)
                .size(font.px(12.0))
                .color(title_color),
            text_widget(font, subtitle)
                .size(font.px(11.0))
                .color(theme_cfg.text_muted),
        ]
        .spacing(4)
        .width(Length::Fill),
        control.boxed(),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .boxed()
}

/// A settings row with a title and subtitle on the left and a control widget on the right.
pub fn settings_row<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    subtitle: impl Into<Cow<'a, str>>,
    control: impl Widget<M, iced::Theme, iced::Renderer> + 'a,
) -> Element<'a, M> {
    settings_row_with_color(
        theme_cfg,
        font.into(),
        title,
        theme_cfg.text_muted,
        subtitle,
        control,
    )
}

/// A destructive settings row whose title uses the theme's danger color.
pub fn settings_danger_row<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    title: impl Into<Cow<'a, str>>,
    subtitle: impl Into<Cow<'a, str>>,
    control: impl Widget<M, iced::Theme, iced::Renderer> + 'a,
) -> Element<'a, M> {
    settings_row_with_color(
        theme_cfg,
        font.into(),
        title,
        theme_cfg.danger,
        subtitle,
        control,
    )
}

use crate::text as text_widget;
