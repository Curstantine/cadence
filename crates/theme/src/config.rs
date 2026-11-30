use iced::{Color, Theme, theme::palette::Seed};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::colors::rgb_hex;
#[cfg(feature = "serde")]
use crate::colors::{hex_color, opt_hex_color};
use crate::radius::BorderRadiusConfig;

pub const DEFAULT_THEME_NAME: &str = "Dark";
pub const LIGHT_THEME_NAME: &str = "Light";

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ThemeConfig {
    pub name: String,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub background: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub surface: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub surface_hover: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub border: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub primary: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub accent: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub text: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub text_muted: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub success: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub warning: Color,
    #[cfg_attr(feature = "serde", serde(with = "hex_color"))]
    pub danger: Color,
    #[cfg(feature = "player")]
    #[cfg_attr(feature = "serde", serde(default, with = "opt_hex_color"))]
    pub player_bar_bg: Option<Color>,
    #[cfg(feature = "player")]
    #[cfg_attr(feature = "serde", serde(default, with = "opt_hex_color"))]
    pub player_bar_text: Option<Color>,
    #[cfg_attr(feature = "serde", serde(default, with = "opt_hex_color"))]
    pub slider_active: Option<Color>,
    #[cfg_attr(feature = "serde", serde(default, with = "opt_hex_color"))]
    pub slider_rail: Option<Color>,
    #[cfg_attr(feature = "serde", serde(default, alias = "radius"))]
    pub border_radius: BorderRadiusConfig,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self::dark()
    }
}

impl ThemeConfig {
    /// Built-in default dark palette.
    pub fn dark() -> Self {
        Self {
            name: DEFAULT_THEME_NAME.to_string(),
            background: rgb_hex(0x161616),
            surface: rgb_hex(0x191919),
            surface_hover: rgb_hex(0x282828),
            border: rgb_hex(0x282828),
            primary: rgb_hex(0xffffff),
            accent: rgb_hex(0x888888),
            text: rgb_hex(0xf0f0f0),
            text_muted: rgb_hex(0x787878),
            success: rgb_hex(0xffffff),
            warning: rgb_hex(0x888888),
            danger: rgb_hex(0x888888),
            #[cfg(feature = "player")]
            player_bar_bg: Some(rgb_hex(0x191919)),
            #[cfg(feature = "player")]
            player_bar_text: Some(rgb_hex(0xf0f0f0)),
            slider_active: Some(rgb_hex(0xffffff)),
            slider_rail: Some(rgb_hex(0x363636)),
            border_radius: BorderRadiusConfig::default(),
        }
    }

    /// Built-in default light palette.
    pub fn light() -> Self {
        Self {
            name: LIGHT_THEME_NAME.to_string(),
            background: rgb_hex(0xf4f4f4),
            surface: rgb_hex(0xffffff),
            surface_hover: rgb_hex(0xeaeaea),
            border: rgb_hex(0xe0e0e0),
            primary: rgb_hex(0x161616),
            accent: rgb_hex(0x767676),
            text: rgb_hex(0x1a1a1a),
            text_muted: rgb_hex(0x717171),
            success: rgb_hex(0x161616),
            warning: rgb_hex(0x767676),
            danger: rgb_hex(0x767676),
            #[cfg(feature = "player")]
            player_bar_bg: Some(rgb_hex(0xffffff)),
            #[cfg(feature = "player")]
            player_bar_text: Some(rgb_hex(0x1a1a1a)),
            slider_active: Some(rgb_hex(0x161616)),
            slider_rail: Some(rgb_hex(0xd1d1d1)),
            border_radius: BorderRadiusConfig::default(),
        }
    }

    #[cfg(feature = "player")]
    pub fn player_bar_bg_color(&self) -> Color {
        self.player_bar_bg.unwrap_or(self.surface)
    }

    #[cfg(feature = "player")]
    pub fn player_bar_text_color(&self) -> Color {
        self.player_bar_text.unwrap_or(self.text)
    }

    pub fn slider_active_color(&self) -> Color {
        self.slider_active.unwrap_or(self.primary)
    }

    pub fn slider_rail_color(&self) -> Color {
        self.slider_rail.unwrap_or(self.surface)
    }

    pub fn to_seed(&self) -> Seed {
        Seed {
            background: self.background,
            text: self.text,
            primary: self.primary,
            success: self.success,
            warning: self.warning,
            danger: self.danger,
        }
    }

    pub fn to_iced_theme(&self) -> Theme {
        Theme::custom(self.name.clone(), self.to_seed())
    }
}

#[cfg(test)]
mod tests {
    use iced::border::Radius;

    use super::*;

    #[test]
    fn test_border_radius_defaults_and_helpers() {
        let config = BorderRadiusConfig::default();
        assert_eq!(config.xs, Radius::from(2.0));
        assert_eq!(config.sm, Radius::from(4.0));
        assert_eq!(config.md, Radius::from(6.0));
        assert_eq!(config.lg, Radius::from(8.0));
        assert_eq!(config.xl, Radius::from(16.0));

        let theme = ThemeConfig::default();
        assert_eq!(theme.border_radius, config);
        assert_eq!(theme.name, DEFAULT_THEME_NAME);
    }

    #[cfg(feature = "toml")]
    #[test]
    fn test_theme_toml_roundtrip() {
        let original = ThemeConfig::default();
        let toml_str = toml::to_string(&original).expect("Serialization failed");
        let deserialized: ThemeConfig = toml::from_str(&toml_str).expect("Deserialization failed");

        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.background, deserialized.background);
        assert_eq!(original.primary, deserialized.primary);
        assert_eq!(original.border_radius, deserialized.border_radius);
    }

    #[cfg(feature = "toml")]
    #[test]
    fn test_toml_presets_match_rust_presets() {
        let dark_str = r##"
name = "Dark"
background = "#161616"
surface = "#191919"
surface_hover = "#282828"
border = "#282828"
primary = "#ffffff"
accent = "#888888"
text = "#f0f0f0"
text_muted = "#787878"
success = "#ffffff"
warning = "#888888"
danger = "#888888"
player_bar_bg = "#191919"
player_bar_text = "#f0f0f0"
slider_active = "#ffffff"
slider_rail = "#363636"

[border_radius]
xs = 2.0
sm = 4.0
md = 6.0
lg = 8.0
xl = 16.0
"##;
        let dark_toml: ThemeConfig = toml::from_str(dark_str).expect("dark preset should parse");
        assert_eq!(dark_toml, ThemeConfig::dark());

        let light_str = r##"
name = "Light"
background = "#f4f4f4"
surface = "#ffffff"
surface_hover = "#eaeaea"
border = "#e0e0e0"
primary = "#161616"
accent = "#767676"
text = "#1a1a1a"
text_muted = "#717171"
success = "#161616"
warning = "#767676"
danger = "#767676"
player_bar_bg = "#ffffff"
player_bar_text = "#1a1a1a"
slider_active = "#161616"
slider_rail = "#d1d1d1"
"##;
        let light_toml: ThemeConfig = toml::from_str(light_str).expect("light preset should parse");
        assert_eq!(light_toml, ThemeConfig::light());
    }

    #[cfg(feature = "toml")]
    #[test]
    fn test_border_radius_deserialization_variants() {
        // 1. Explicit [border_radius] table
        let toml_detailed = r##"
name = "Custom Radius"
background = "#161616"
surface = "#191919"
surface_hover = "#282828"
border = "#282828"
primary = "#ffffff"
accent = "#888888"
text = "#f0f0f0"
text_muted = "#787878"
success = "#ffffff"
warning = "#888888"
danger = "#888888"

[border_radius]
xs = 1.0
sm = 3.0
md = 5.0
lg = 7.0
xl = 12.0
"##;
        let theme: ThemeConfig = toml::from_str(toml_detailed).unwrap();
        assert_eq!(theme.border_radius.xs, Radius::from(1.0));
        assert_eq!(theme.border_radius.sm, Radius::from(3.0));
        assert_eq!(theme.border_radius.md, Radius::from(5.0));
        assert_eq!(theme.border_radius.lg, Radius::from(7.0));
        assert_eq!(theme.border_radius.xl, Radius::from(12.0));

        // 2. Aliased [radius] table
        let toml_aliased = r##"
name = "Aliased Radius"
background = "#161616"
surface = "#191919"
surface_hover = "#282828"
border = "#282828"
primary = "#ffffff"
accent = "#888888"
text = "#f0f0f0"
text_muted = "#787878"
success = "#ffffff"
warning = "#888888"
danger = "#888888"

[radius]
xs = 0.0
sm = 2.0
md = 4.0
lg = 6.0
xl = 10.0
"##;
        let theme: ThemeConfig = toml::from_str(toml_aliased).unwrap();
        assert_eq!(theme.border_radius.xs, Radius::from(0.0));
        assert_eq!(theme.border_radius.sm, Radius::from(2.0));
        assert_eq!(theme.border_radius.md, Radius::from(4.0));
        assert_eq!(theme.border_radius.lg, Radius::from(6.0));
        assert_eq!(theme.border_radius.xl, Radius::from(10.0));

        // 3. Partial [border_radius] (defaults for omitted fields)
        let toml_partial = r##"
name = "Partial Radius"
background = "#161616"
surface = "#191919"
surface_hover = "#282828"
border = "#282828"
primary = "#ffffff"
accent = "#888888"
text = "#f0f0f0"
text_muted = "#787878"
success = "#ffffff"
warning = "#888888"
danger = "#888888"

[border_radius]
sm = 10.0
lg = 20.0
"##;
        let theme: ThemeConfig = toml::from_str(toml_partial).unwrap();
        assert_eq!(theme.border_radius.xs, Radius::from(2.0)); // default
        assert_eq!(theme.border_radius.sm, Radius::from(10.0));
        assert_eq!(theme.border_radius.md, Radius::from(6.0)); // default
        assert_eq!(theme.border_radius.lg, Radius::from(20.0));
        assert_eq!(theme.border_radius.xl, Radius::from(16.0)); // default

        // 4. Uniform zero radius (e.g. brutalist / sharp square theme)
        let toml_zero = r##"
name = "Square Theme"
background = "#161616"
surface = "#191919"
surface_hover = "#282828"
border = "#282828"
primary = "#ffffff"
accent = "#888888"
text = "#f0f0f0"
text_muted = "#787878"
success = "#ffffff"
warning = "#888888"
danger = "#888888"
border_radius = 0.0
"##;
        let theme: ThemeConfig = toml::from_str(toml_zero).unwrap();
        assert_eq!(theme.border_radius.xs, Radius::from(0.0));
        assert_eq!(theme.border_radius.sm, Radius::from(0.0));
        assert_eq!(theme.border_radius.md, Radius::from(0.0));
        assert_eq!(theme.border_radius.lg, Radius::from(0.0));
        assert_eq!(theme.border_radius.xl, Radius::from(0.0));
    }
}
