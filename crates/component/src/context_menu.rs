use std::borrow::Cow;

use cadence_font::Font;
use cadence_theme::ThemeConfig;
use iced::widget::{column, container, mouse_area, row, Space, Widget};
use iced::{Alignment, Color, Element, Length, Point, Size};

use crate::{button, icons, styles, text};

const CONTEXT_MENU_WIDTH: f32 = 220.0;
const SUBMENU_WIDTH: f32 = 200.0;
const ITEM_HEIGHT: f32 = 24.0;

/// Declarative entry inside a [`render_context_menu`] menu or submenu.
#[derive(Clone, Debug)]
pub enum MenuEntry<'a, M> {
    Header(Cow<'a, str>),
    Separator,
    Item {
        icon: Option<&'static str>,
        label: Cow<'a, str>,
        on_press: M,
        is_danger: bool,
    },
    Submenu {
        icon: Option<&'static str>,
        label: Cow<'a, str>,
        is_open: bool,
        on_toggle: M,
        entries: Vec<MenuEntry<'a, M>>,
    },
    MutedNote(Cow<'a, str>),
}

impl<'a, M> MenuEntry<'a, M> {
    pub fn header(label: impl Into<Cow<'a, str>>) -> Self {
        Self::Header(label.into())
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    pub fn item(icon: &'static str, label: impl Into<Cow<'a, str>>, on_press: M) -> Self {
        Self::Item {
            icon: Some(icon),
            label: label.into(),
            on_press,
            is_danger: false,
        }
    }

    pub fn danger_item(icon: &'static str, label: impl Into<Cow<'a, str>>, on_press: M) -> Self {
        Self::Item {
            icon: Some(icon),
            label: label.into(),
            on_press,
            is_danger: true,
        }
    }

    pub fn submenu(
        icon: &'static str,
        label: impl Into<Cow<'a, str>>,
        is_open: bool,
        on_toggle: M,
        entries: Vec<MenuEntry<'a, M>>,
    ) -> Self {
        Self::Submenu {
            icon: Some(icon),
            label: label.into(),
            is_open,
            on_toggle,
            entries,
        }
    }

    pub fn muted_note(label: impl Into<Cow<'a, str>>) -> Self {
        Self::MutedNote(label.into())
    }
}

pub fn truncate_label(s: &str, max_len: usize) -> String {
    if s.chars().count() > max_len {
        let truncated: String = s.chars().take(max_len).collect();
        format!("{truncated}…")
    } else {
        s.to_string()
    }
}

fn menu_header<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    label: &str,
) -> Element<'a, M> {
    container(
        text(font, truncate_label(label, 26))
            .size(font.px(11.0))
            .wrapping(iced::widget::text::Wrapping::None)
            .color(theme_cfg.text_muted),
    )
    .padding([3, 8])
    .width(Length::Fill)
    .boxed()
}

fn menu_separator<'a, M: 'a>(theme_cfg: &'a ThemeConfig) -> Element<'a, M> {
    container(crate::border_vert(1.0, theme_cfg.border))
        .padding([2, 0])
        .boxed()
}

fn menu_item<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    icon_svg: Option<&'static str>,
    label: impl Into<Cow<'a, str>>,
    on_press: M,
    is_danger: bool,
    has_submenu: bool,
) -> Element<'a, M> {
    let icon_color = if is_danger {
        Color::from_rgb(0.95, 0.35, 0.35)
    } else {
        theme_cfg.text_muted
    };

    let mut content = row![].align_y(Alignment::Center).width(Length::Fill);

    if let Some(svg) = icon_svg {
        content = content
            .push(icons::icon(svg, 12.0, icon_color).boxed())
            .push(Space::new().width(6).boxed());
    }

    content = content.push(
        text(font, label)
            .size(font.px(12.0))
            .wrapping(iced::widget::text::Wrapping::None)
            .boxed(),
    );

    if has_submenu {
        content = content
            .push(Space::new().width(Length::Fill).boxed())
            .push(icons::icon(icons::CHEVRON_RIGHT_SVG, 11.0, theme_cfg.text_muted).boxed());
    }

    button(content)
        .padding([3, 8])
        .height(Length::Fixed(ITEM_HEIGHT))
        .width(Length::Fill)
        .style(styles::context_menu_item(theme_cfg, is_danger))
        .on_press(on_press)
        .boxed()
}

fn build_menu_column<'a, M: Clone + 'static>(
    entries: Vec<MenuEntry<'a, M>>,
    theme_cfg: &'a ThemeConfig,
    font: Font,
    width: f32,
) -> (Element<'a, M>, Option<Vec<MenuEntry<'a, M>>>) {
    let mut items = column![].spacing(1).width(Length::Fixed(width));
    let mut open_submenu: Option<Vec<MenuEntry<'a, M>>> = None;

    for entry in entries {
        match entry {
            MenuEntry::Header(label) => {
                items = items.push(menu_header(theme_cfg, font, &label));
            }
            MenuEntry::Separator => {
                items = items.push(menu_separator(theme_cfg));
            }
            MenuEntry::Item {
                icon,
                label,
                on_press,
                is_danger,
            } => {
                items = items.push(menu_item(
                    theme_cfg,
                    font,
                    icon,
                    label,
                    on_press,
                    is_danger,
                    false,
                ));
            }
            MenuEntry::Submenu {
                icon,
                label,
                is_open,
                on_toggle,
                entries,
            } => {
                items = items.push(menu_item(
                    theme_cfg,
                    font,
                    icon,
                    label,
                    on_toggle,
                    false,
                    true,
                ));
                if is_open && open_submenu.is_none() {
                    open_submenu = Some(entries);
                }
            }
            MenuEntry::MutedNote(note) => {
                items = items.push(
                    container(
                        text(font, note)
                            .size(font.px(11.0))
                            .wrapping(iced::widget::text::Wrapping::None)
                            .color(theme_cfg.text_muted),
                    )
                    .padding([5, 8])
                    .boxed(),
                );
            }
        }
    }

    let boxed = container(items)
        .padding([4, 4])
        .style(styles::context_menu_container(theme_cfg))
        .boxed();

    (boxed, open_submenu)
}

/// Renders a positioned context menu overlay with click-outside backdrop dismissal,
/// viewport edge clamping, and automatic left/right submenu placement.
pub fn render_context_menu<'a, M: Clone + 'static>(
    position: Point,
    entries: Vec<MenuEntry<'a, M>>,
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    window_size: Size,
    on_close: M,
) -> Element<'a, M> {
    let font = font.into();

    let backdrop = mouse_area(
        container(Space::new())
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(on_close.clone())
    .on_right_press(on_close);

    let (main_box, open_submenu) = build_menu_column(entries, theme_cfg, font, CONTEXT_MENU_WIDTH);
    let submenu_box = open_submenu.map(|sub_entries| {
        let (sub_el, _) = build_menu_column(sub_entries, theme_cfg, font, SUBMENU_WIDTH);
        sub_el
    });

    let has_sub = submenu_box.is_some();
    let total_width = if has_sub {
        CONTEXT_MENU_WIDTH + SUBMENU_WIDTH + 6.0
    } else {
        CONTEXT_MENU_WIDTH
    };

    let px = position.x;
    let py = position.y;

    let (render_sub_left, clamped_x) = if has_sub {
        if px + total_width > window_size.width - 16.0 {
            if px - SUBMENU_WIDTH - 6.0 >= 8.0 {
                (true, (px - CONTEXT_MENU_WIDTH).max(8.0))
            } else {
                (false, (window_size.width - total_width - 16.0).max(8.0))
            }
        } else {
            (false, px.max(8.0))
        }
    } else {
        (
            false,
            px.min(window_size.width - CONTEXT_MENU_WIDTH - 16.0)
                .max(8.0),
        )
    };

    let estimated_height = 300.0;
    let clamped_y = py.min(window_size.height - estimated_height).max(8.0);

    let menu_cluster = match submenu_box {
        Some(sub) => if render_sub_left {
            row![sub, Space::new().width(4), main_box]
        } else {
            row![main_box, Space::new().width(4), sub]
        }
        .align_y(Alignment::Start),
        None => row![main_box],
    };

    let positioned_menu = column![
        Space::new().height(clamped_y),
        row![Space::new().width(clamped_x), menu_cluster],
    ];

    iced::widget::stack([backdrop.boxed(), positioned_menu.boxed()]).boxed()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    enum Msg {
        Close,
        Action,
        ToggleSub,
    }

    #[test]
    fn test_generic_context_menu_renders() {
        let theme_cfg = ThemeConfig::default();
        let entries = vec![
            MenuEntry::header("Track Actions"),
            MenuEntry::separator(),
            MenuEntry::item(icons::PLAY_SVG, "Play", Msg::Action),
            MenuEntry::submenu(
                icons::PLAYLIST_SVG,
                "Add to",
                true,
                Msg::ToggleSub,
                vec![
                    MenuEntry::header("Targets"),
                    MenuEntry::separator(),
                    MenuEntry::item(icons::PLUS_SVG, "New item", Msg::Action),
                ],
            ),
            MenuEntry::danger_item(icons::TRASH_SVG, "Delete", Msg::Action),
        ];

        let _el = render_context_menu(
            Point::new(100.0, 120.0),
            entries,
            &theme_cfg,
            Font::DEFAULT,
            Size::new(1280.0, 720.0),
            Msg::Close,
        );
    }
}
