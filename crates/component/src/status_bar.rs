use std::borrow::Cow;

use iced::widget::{Space, Widget, column, container, row};
use iced::{Alignment, Element, Length};

use cadence_font::Font;
use cadence_theme::ThemeConfig;

use crate::{Spinner, border_vert, icons, styles, text};

/// Height of the status bar inner content row in logical pixels.
pub const STATUS_BAR_CONTENT_HEIGHT: f32 = 24.0;
/// Total height of the status bar including its 1 px top border.
pub const STATUS_BAR_HEIGHT: f32 = 25.0;

/// Persistent bottom status bar frame with a 1 px top divider and left/right content slots.
pub struct StatusBar;

impl StatusBar {
    pub fn view<'a, M: 'a>(
        theme_cfg: &'a ThemeConfig,
        left: Element<'a, M>,
        right: Option<Element<'a, M>>,
    ) -> Element<'a, M> {
        let mut status_row = row![left, Space::new().width(Length::Fill)];
        if let Some(right_el) = right {
            status_row = status_row.push(right_el);
        }

        let status_row = status_row
            .spacing(8)
            .height(STATUS_BAR_CONTENT_HEIGHT)
            .align_y(Alignment::Center)
            .padding([0, 10]);

        container(column![border_vert(1.0, theme_cfg.border), status_row])
            .style(styles::status_bar_container(theme_cfg))
            .width(Length::Fill)
            .height(STATUS_BAR_HEIGHT)
            .boxed()
    }
}

/// A rotating spinner + muted label indicator suitable for status bars and background tasks.
pub fn activity_indicator<'a, M: 'a>(
    theme_cfg: &'a ThemeConfig,
    font: impl Into<Font>,
    label: impl Into<Cow<'a, str>>,
) -> Element<'a, M> {
    let font = font.into();
    let handle = icons::handle_for_svg(icons::REFRESH_SVG);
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

    #[test]
    fn test_status_bar_renders_with_and_without_right_indicator() {
        let theme_cfg = ThemeConfig::default();
        let left: Element<'_, ()> = text(Font::DEFAULT, "Ready").boxed();
        let right = activity_indicator(&theme_cfg, Font::DEFAULT, "Working...");

        let _with_right = StatusBar::view(&theme_cfg, left, Some(right));
        let left_only: Element<'_, ()> = text(Font::DEFAULT, "Idle").boxed();
        let _without_right = StatusBar::view(&theme_cfg, left_only, None);
    }
}
