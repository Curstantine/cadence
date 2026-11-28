use std::borrow::Cow;

use iced::widget::{Space, Widget, column, container, mouse_area, row};
use iced::{Alignment, Color, Element, Length, Point, Size};

use crate::{border_vert, button, font::Font, icons, styles, text, theme::ThemeConfig};

pub const DEFAULT_MENU_WIDTH: f32 = 220.0;
pub const DEFAULT_SUBMENU_WIDTH: f32 = 200.0;
pub const DEFAULT_ITEM_HEIGHT: f32 = 24.0;
const DEFAULT_ESTIMATED_HEIGHT: f32 = 300.0;

/// A single entry in a [`ContextMenu`] or its submenu.
#[derive(Clone, Debug)]
pub enum MenuEntry<'a, M> {
    Header(Cow<'a, str>),
    Separator,
    Item {
        icon: Option<&'static str>,
        label: Cow<'a, str>,
        on_press: M,
        is_danger: bool,
        has_submenu: bool,
    },
    Info(Cow<'a, str>),
}

impl<'a, M> MenuEntry<'a, M> {
    pub fn header(label: impl Into<Cow<'a, str>>) -> Self {
        Self::Header(label.into())
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    pub fn item(label: impl Into<Cow<'a, str>>, on_press: M) -> Self {
        Self::Item {
            icon: None,
            label: label.into(),
            on_press,
            is_danger: false,
            has_submenu: false,
        }
    }

    pub fn item_with_icon(icon: &'static str, label: impl Into<Cow<'a, str>>, on_press: M) -> Self {
        Self::Item {
            icon: Some(icon),
            label: label.into(),
            on_press,
            is_danger: false,
            has_submenu: false,
        }
    }

    pub fn danger_item(icon: &'static str, label: impl Into<Cow<'a, str>>, on_press: M) -> Self {
        Self::Item {
            icon: Some(icon),
            label: label.into(),
            on_press,
            is_danger: true,
            has_submenu: false,
        }
    }

    pub fn submenu_item(icon: &'static str, label: impl Into<Cow<'a, str>>, on_press: M) -> Self {
        Self::Item {
            icon: Some(icon),
            label: label.into(),
            on_press,
            is_danger: false,
            has_submenu: true,
        }
    }

    pub fn info(label: impl Into<Cow<'a, str>>) -> Self {
        Self::Info(label.into())
    }
}

/// A themed floating context menu overlay with optional submenu and viewport clamping.
pub struct ContextMenu<'a, M> {
    theme: &'a ThemeConfig,
    font: Font,
    position: Point,
    window_size: Size,
    on_close: M,
    items: Vec<MenuEntry<'a, M>>,
    submenu: Option<Vec<MenuEntry<'a, M>>>,
    width: f32,
    submenu_width: f32,
    item_height: f32,
    estimated_height: f32,
}

impl<'a, M: Clone + 'static> ContextMenu<'a, M> {
    pub fn new(
        theme: &'a ThemeConfig,
        font: impl Into<Font>,
        position: Point,
        window_size: Size,
        on_close: M,
    ) -> Self {
        Self {
            theme,
            font: font.into(),
            position,
            window_size,
            on_close,
            items: Vec::new(),
            submenu: None,
            width: DEFAULT_MENU_WIDTH,
            submenu_width: DEFAULT_SUBMENU_WIDTH,
            item_height: DEFAULT_ITEM_HEIGHT,
            estimated_height: DEFAULT_ESTIMATED_HEIGHT,
        }
    }

    pub fn items(mut self, items: Vec<MenuEntry<'a, M>>) -> Self {
        self.items = items;
        self
    }

    pub fn push(mut self, entry: MenuEntry<'a, M>) -> Self {
        self.items.push(entry);
        self
    }

    pub fn submenu(mut self, entries: Vec<MenuEntry<'a, M>>) -> Self {
        self.submenu = Some(entries);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn submenu_width(mut self, width: f32) -> Self {
        self.submenu_width = width;
        self
    }

    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = height;
        self
    }

    pub fn estimated_height(mut self, height: f32) -> Self {
        self.estimated_height = height;
        self
    }

    pub fn view(self) -> Element<'a, M> {
        let backdrop = mouse_area(
            container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(self.on_close.clone())
        .on_right_press(self.on_close);

        let main_box = render_menu_column(
            self.theme,
            self.font,
            self.width,
            self.item_height,
            self.items,
        );

        let submenu_box = self.submenu.map(|entries| {
            render_menu_column(
                self.theme,
                self.font,
                self.submenu_width,
                self.item_height,
                entries,
            )
        });

        let (render_sub_left, clamped_x, clamped_y) = clamp_menu_position(
            self.position,
            self.window_size,
            self.width,
            self.submenu_width,
            self.estimated_height,
            submenu_box.is_some(),
        );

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
}

fn clamp_menu_position(
    position: Point,
    window_size: Size,
    menu_width: f32,
    submenu_width: f32,
    estimated_height: f32,
    has_sub: bool,
) -> (bool, f32, f32) {
    let total_width = if has_sub {
        menu_width + submenu_width + 6.0
    } else {
        menu_width
    };

    let px = position.x;
    let py = position.y;

    let (render_sub_left, clamped_x) = if has_sub {
        if px + total_width > window_size.width - 16.0 {
            if px - submenu_width - 6.0 >= 8.0 {
                (true, (px - menu_width).max(8.0))
            } else {
                (false, (window_size.width - total_width - 16.0).max(8.0))
            }
        } else {
            (false, px.max(8.0))
        }
    } else {
        (
            false,
            px.min((window_size.width - menu_width - 16.0).max(8.0))
                .max(8.0),
        )
    };

    let clamped_y = py
        .min((window_size.height - estimated_height).max(8.0))
        .max(8.0);

    (render_sub_left, clamped_x, clamped_y)
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.chars().count() > max_len {
        let truncated: String = s.chars().take(max_len).collect();
        format!("{truncated}…")
    } else {
        s.to_string()
    }
}

fn render_menu_column<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    width: f32,
    item_height: f32,
    entries: Vec<MenuEntry<'a, M>>,
) -> Element<'a, M> {
    let mut col = column![].spacing(1).width(Length::Fixed(width));
    for entry in entries {
        col = col.push(render_entry(theme_cfg, font, item_height, entry));
    }
    container(col)
        .padding([4, 4])
        .style(styles::context_menu_container(theme_cfg))
        .boxed()
}

fn render_entry<'a, M: Clone + 'static>(
    theme_cfg: &'a ThemeConfig,
    font: Font,
    item_height: f32,
    entry: MenuEntry<'a, M>,
) -> Element<'a, M> {
    match entry {
        MenuEntry::Header(label) => container(
            text(font, truncate_str(&label, 26))
                .size(font.px(11.0))
                .wrapping(iced::widget::text::Wrapping::None)
                .color(theme_cfg.text_muted),
        )
        .padding([3, 8])
        .width(Length::Fill)
        .boxed(),
        MenuEntry::Separator => container(border_vert(1.0, theme_cfg.border))
            .padding([2, 0])
            .boxed(),
        MenuEntry::Info(label) => container(
            text(font, label)
                .size(font.px(11.0))
                .wrapping(iced::widget::text::Wrapping::None)
                .color(theme_cfg.text_muted),
        )
        .padding([5, 8])
        .boxed(),
        MenuEntry::Item {
            icon,
            label,
            on_press,
            is_danger,
            has_submenu,
        } => {
            let icon_color = if is_danger {
                Color::from_rgb(0.95, 0.35, 0.35)
            } else {
                theme_cfg.text_muted
            };

            let mut content = row![].align_y(Alignment::Center).width(Length::Fill);
            if let Some(icon_svg) = icon {
                content = content
                    .push(icons::icon(icon_svg, 12.0, icon_color).boxed())
                    .push(Space::new().width(6).boxed());
            }
            content = content.push(
                text(font, label)
                    .size(font.px(12.0))
                    .wrapping(iced::widget::text::Wrapping::None)
                    .boxed(),
            );

            if has_submenu {
                content = content.push(Space::new().width(Length::Fill).boxed()).push(
                    icons::icon(icons::CHEVRON_RIGHT_SVG, 11.0, theme_cfg.text_muted).boxed(),
                );
            }

            button(content)
                .padding([3, 8])
                .height(Length::Fixed(item_height))
                .width(Length::Fill)
                .style(styles::context_menu_item(theme_cfg, is_danger))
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
        Close,
        Action,
    }

    #[test]
    fn test_context_menu_clamping_and_render() {
        let theme_cfg = ThemeConfig::default();

        // Standard menu renders without panic
        let _menu = ContextMenu::new(
            &theme_cfg,
            Font::DEFAULT,
            Point::new(100.0, 120.0),
            Size::new(1280.0, 720.0),
            Msg::Close,
        )
        .push(MenuEntry::header(
            "Very Long Header Title That Should Truncate Cleanly",
        ))
        .push(MenuEntry::separator())
        .push(MenuEntry::item_with_icon(
            icons::PLAY_SVG,
            "Play",
            Msg::Action,
        ))
        .push(MenuEntry::submenu_item(
            icons::PLAYLIST_SVG,
            "Add to...",
            Msg::Action,
        ))
        .push(MenuEntry::danger_item(
            icons::TRASH_SVG,
            "Delete",
            Msg::Action,
        ))
        .submenu(vec![
            MenuEntry::header("Submenu"),
            MenuEntry::separator(),
            MenuEntry::info("No items"),
        ])
        .view();

        // Clamping flips submenu to the left when near the right edge
        let (sub_left, x, y) = clamp_menu_position(
            Point::new(1150.0, 680.0),
            Size::new(1280.0, 720.0),
            DEFAULT_MENU_WIDTH,
            DEFAULT_SUBMENU_WIDTH,
            DEFAULT_ESTIMATED_HEIGHT,
            true,
        );
        assert!(sub_left);
        assert!(x >= 8.0);
        assert!(y <= 720.0 - DEFAULT_ESTIMATED_HEIGHT);
    }
}
