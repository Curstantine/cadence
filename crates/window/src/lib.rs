pub mod decorations;
pub mod settings;
pub mod single_instance;
pub mod titlebar;

pub use crate::{
    settings::{WindowSettingsOptions, build_window_settings},
    titlebar::{
        RESIZE_CORNER_PX, RESIZE_EDGE_PX, STANDALONE_TITLEBAR_HEIGHT, Titlebar, TitlebarMessages,
        TitlebarPressOutcome, TitlebarPressTracker, WindowControlMessages, resize_handles_overlay,
        unmaximized_window_frame, window_controls_row,
    },
};

#[cfg(windows)]
pub use decorations::{snap_layouts, sync_titlebar_theme};

#[cfg(test)]
mod tests {
    use iced::window::Direction;

    use cadence_font::Font;
    use cadence_theme::ThemeConfig;

    use super::*;

    #[allow(dead_code)]
    #[derive(Clone)]
    enum Msg {
        Drag,
        Menu,
        Min,
        Max,
        Close,
        Resize(Direction),
    }

    #[test]
    fn test_titlebar_and_resize_overlay_render() {
        let theme_cfg = ThemeConfig::default();
        let _titlebar = Titlebar::view(
            &theme_cfg,
            Font::DEFAULT,
            "Cadence Demo",
            false,
            true,
            TitlebarMessages {
                on_drag_press: Msg::Drag,
                on_system_menu: Some(Msg::Menu),
                controls: WindowControlMessages {
                    on_minimize: Msg::Min,
                    on_toggle_maximize: Msg::Max,
                    on_close: Msg::Close,
                },
            },
        );
        let _overlay = resize_handles_overlay(Msg::Resize);
    }

    #[test]
    fn test_window_settings_builder() {
        let settings = build_window_settings(WindowSettingsOptions {
            custom_titlebar: true,
            application_id: Some("moe.curstantine.test".into()),
            ..Default::default()
        });
        assert!(!settings.decorations);
    }

    #[test]
    fn test_titlebar_press_tracker() {
        let mut tracker = TitlebarPressTracker::new();
        assert_eq!(tracker.record_press(), TitlebarPressOutcome::DragStarted);
        assert_eq!(
            tracker.record_press(),
            TitlebarPressOutcome::ToggleMaximized
        );
        assert_eq!(tracker.record_press(), TitlebarPressOutcome::DragStarted);
    }
}
