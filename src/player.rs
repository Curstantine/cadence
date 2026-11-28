use iced::widget::{button, container, slider};
use iced::{Background, Border, Color, Shadow, Theme};

use crate::styles;
use crate::theme::{ThemeConfig, blend_color};

pub fn player_bar_container(cfg: &ThemeConfig) -> impl Fn(&Theme) -> container::Style + '_ {
    move |_theme| container::Style {
        background: Some(Background::Color(Color::TRANSPARENT)),
        text_color: Some(cfg.player_bar_text_color()),
        ..Default::default()
    }
}

pub fn player_bar_button(
    cfg: &ThemeConfig,
    is_active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style + '_ {
    move |_theme, status| {
        let bar_bg = cfg.player_bar_bg_color();
        let bar_fg = cfg.player_bar_text_color();
        let hover_bg = blend_color(bar_bg, bar_fg, 0.12);
        let active_bg = blend_color(bar_bg, bar_fg, 0.22);
        let normal_fg = cfg.player_bar_text_color();
        let highlight_fg = if is_active {
            cfg.primary
        } else {
            cfg.player_bar_text_color()
        };

        let (bg, text) = match status {
            button::Status::Active => {
                if is_active {
                    (active_bg, cfg.primary)
                } else {
                    (Color::TRANSPARENT, normal_fg)
                }
            }
            button::Status::Hovered => (hover_bg, highlight_fg),
            button::Status::Pressed => (active_bg, highlight_fg),
            button::Status::Disabled => (
                Color::TRANSPARENT,
                blend_color(normal_fg, Color::TRANSPARENT, 0.5),
            ),
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color: text,
            border: Border {
                radius: cfg.border_radius.xl,
                ..Border::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn player_bar_play_button(
    cfg: &ThemeConfig,
) -> impl Fn(&Theme, button::Status) -> button::Style + '_ {
    move |_theme, status| {
        let primary = cfg.primary;
        let bar_bg = cfg.player_bar_bg_color();
        let bg = match status {
            button::Status::Active => primary,
            button::Status::Hovered => blend_color(primary, bar_bg, 0.15),
            button::Status::Pressed => blend_color(primary, bar_bg, 0.35),
            button::Status::Disabled => blend_color(primary, Color::TRANSPARENT, 0.5),
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color: bar_bg,
            border: Border {
                radius: cfg.border_radius.xl,
                ..Border::default()
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub fn seek_slider_style(
    cfg: &ThemeConfig,
) -> impl Fn(&Theme, slider::Status) -> slider::Style + '_ {
    move |_theme, status| {
        let is_hovered = matches!(status, slider::Status::Hovered | slider::Status::Dragged);

        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(cfg.slider_active_color()),
                    Background::Color(cfg.slider_rail_color()),
                ),
                width: if is_hovered { 3.0 } else { 2.0 },
                border: Border {
                    radius: cfg.border_radius.xs,
                    ..Border::default()
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: if is_hovered { 6.0 } else { 0.0 },
                },
                background: Background::Color(cfg.slider_active_color()),
                border_width: if is_hovered { 1.5 } else { 0.0 },
                border_color: cfg.player_bar_bg_color(),
            },
        }
    }
}

pub fn volume_slider_style(
    cfg: &ThemeConfig,
) -> impl Fn(&Theme, slider::Status) -> slider::Style + '_ {
    move |_theme, status| {
        let handle_radius = match status {
            slider::Status::Hovered | slider::Status::Dragged => 6.0,
            _ => 5.0,
        };
        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(cfg.slider_active_color()),
                    Background::Color(cfg.slider_rail_color()),
                ),
                width: 4.0,
                border: Border {
                    radius: cfg.border_radius.xs,
                    ..Border::default()
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: handle_radius,
                },
                background: Background::Color(cfg.slider_active_color()),
                border_width: 1.0,
                border_color: cfg.player_bar_bg_color(),
            },
        }
    }
}

pub fn queue_row_container(
    cfg: &ThemeConfig,
    is_selected: bool,
    is_dragging: bool,
) -> impl Fn(&Theme) -> container::Style + '_ {
    styles::draggable_row_container(cfg, is_selected, is_dragging)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_styles_across_statuses() {
        let cfg = ThemeConfig::default();
        let iced_theme = cfg.to_iced_theme();

        let _bar = player_bar_container(&cfg)(&iced_theme);
        let _queue = queue_row_container(&cfg, true, false)(&iced_theme);
        let _queue_drag = queue_row_container(&cfg, false, true)(&iced_theme);

        for status in [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
            button::Status::Disabled,
        ] {
            let _btn = player_bar_button(&cfg, true)(&iced_theme, status);
            let _play = player_bar_play_button(&cfg)(&iced_theme, status);
        }

        for status in [
            slider::Status::Active,
            slider::Status::Hovered,
            slider::Status::Dragged,
        ] {
            let _seek = seek_slider_style(&cfg)(&iced_theme, status);
            let _vol = volume_slider_style(&cfg)(&iced_theme, status);
        }
    }
}
