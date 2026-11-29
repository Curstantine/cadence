use iced::Size;
use iced::window::{self, Icon, Position};

/// Cross-platform configuration for constructing [`iced::window::Settings`].
#[derive(Debug, Clone)]
pub struct WindowSettingsOptions {
    pub size: Size,
    pub min_size: Option<Size>,
    pub icon: Option<Icon>,
    pub custom_titlebar: bool,
    pub exit_on_close_request: bool,
    pub application_id: Option<String>,
}

impl Default for WindowSettingsOptions {
    fn default() -> Self {
        Self {
            size: Size::new(1080.0, 720.0),
            min_size: Some(Size::new(720.0, 480.0)),
            icon: None,
            custom_titlebar: false,
            exit_on_close_request: true,
            application_id: None,
        }
    }
}

/// Builds platform-tuned [`iced::window::Settings`] with rounded corners / shadow on
/// Windows, `application_id` on Linux, and transparent titlebar on macOS.
pub fn build_window_settings(opts: WindowSettingsOptions) -> window::Settings {
    let window_settings = window::Settings {
        icon: opts.icon,
        size: opts.size,
        min_size: opts.min_size,
        position: Position::Centered,
        decorations: !opts.custom_titlebar,
        exit_on_close_request: opts.exit_on_close_request,
        ..Default::default()
    };

    cfg_select! {
        windows => {
            use iced::window::settings::platform::CornerPreference;
            let mut window_settings = window_settings;
            window_settings.platform_specific.undecorated_shadow = true;
            window_settings.platform_specific.corner_preference = CornerPreference::Round;
            let _ = opts.application_id;
            window_settings
        }
        target_os = "linux" => {
            let mut window_settings = window_settings;
            if let Some(app_id) = opts.application_id {
                window_settings.platform_specific.application_id = app_id;
            }
            window_settings
        }
        target_os = "macos" => {
            let mut window_settings = window_settings;
            if !opts.custom_titlebar {
                window_settings.platform_specific.titlebar_transparent = true;
                window_settings.platform_specific.fullsize_content_view = true;
            }
            let _ = opts.application_id;
            window_settings
        }
        _ => {
            let _ = opts.application_id;
            window_settings
        }
    }
}
