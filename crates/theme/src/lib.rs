pub mod colors;
mod config;
mod radius;

pub use crate::colors::rgb_hex;
#[cfg(feature = "serde")]
pub use crate::colors::{hex_color, opt_hex_color};
pub use crate::config::{DEFAULT_THEME_NAME, LIGHT_THEME_NAME, ThemeConfig};
pub use crate::radius::BorderRadiusConfig;

use std::collections::HashMap;
#[cfg(feature = "toml")]
use std::{fs, path::Path};

use iced::Theme;
use tracing::info;
#[cfg(feature = "toml")]
use tracing::warn;

/// Trait for types that provide access to an active [`ThemeConfig`].
pub trait ThemeProvider {
    fn theme_config(&self) -> &ThemeConfig;
}

impl ThemeProvider for ThemeConfig {
    fn theme_config(&self) -> &ThemeConfig {
        self
    }
}

#[derive(Debug, Clone)]
pub struct ThemeManager {
    themes: HashMap<String, ThemeConfig>,
    pub active_theme_name: String,
    pub current_config: ThemeConfig,
    cached_theme_names: Vec<String>,
    /// Pre-built iced theme for the active config. Rebuilt only on theme
    /// changes so `App::theme()` does not allocate on every frame.
    cached_theme: Theme,
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeProvider for ThemeManager {
    fn theme_config(&self) -> &ThemeConfig {
        &self.current_config
    }
}

impl ThemeManager {
    /// Creates a [`ThemeManager`] pre-populated with the built-in [`ThemeConfig::dark`]
    /// and [`ThemeConfig::light`] presets.
    pub fn new() -> Self {
        let default_config = ThemeConfig::dark();
        let mut manager = Self {
            themes: HashMap::new(),
            active_theme_name: DEFAULT_THEME_NAME.to_string(),
            current_config: default_config.clone(),
            cached_theme_names: Vec::new(),
            cached_theme: default_config.to_iced_theme(),
        };

        manager.register_builtin_themes();
        manager
    }

    /// Registers the built-in dark and light presets and refreshes cached state.
    pub fn register_builtin_themes(&mut self) {
        self.themes
            .insert(DEFAULT_THEME_NAME.to_string(), ThemeConfig::dark());
        self.themes
            .insert(LIGHT_THEME_NAME.to_string(), ThemeConfig::light());
        self.refresh_active_and_names();
    }

    /// Registers or replaces a theme in memory.
    pub fn register_theme(&mut self, theme: ThemeConfig) {
        self.themes.insert(theme.name.clone(), theme);
        self.refresh_active_and_names();
    }

    /// Loads TOML themes from the provided directories in order (later directories
    /// override earlier ones on name collisions), preserving built-in presets.
    #[cfg(feature = "toml")]
    pub fn load_from_dirs(&mut self, dirs: &[&Path]) {
        self.register_builtin_themes();
        for dir in dirs {
            self.load_from_folder(dir);
        }
        self.refresh_active_and_names();
    }

    /// Loads all `*.toml` theme files directly inside `folder`.
    #[cfg(feature = "toml")]
    pub fn load_from_folder(&mut self, folder: &Path) {
        if !folder.is_dir() {
            return;
        }

        for entry in walkdir::WalkDir::new(folder)
            .max_depth(1)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("toml")
                && let Ok(content) = fs::read_to_string(path)
            {
                match toml::from_str::<ThemeConfig>(&content) {
                    Ok(theme) => {
                        info!("Loaded theme '{}' from {:?}", theme.name, path);
                        self.themes.insert(theme.name.clone(), theme);
                    }
                    Err(e) => {
                        warn!("Failed to parse theme file {:?}: {}", path, e);
                    }
                }
            }
        }

        self.refresh_active_and_names();
    }

    fn refresh_active_and_names(&mut self) {
        if let Some(active) = self.themes.get(&self.active_theme_name) {
            self.current_config = active.clone();
        } else {
            self.active_theme_name = DEFAULT_THEME_NAME.to_string();
            self.current_config = self
                .themes
                .get(DEFAULT_THEME_NAME)
                .cloned()
                .unwrap_or_default();
        }
        self.cached_theme = self.current_config.to_iced_theme();

        let mut names: Vec<String> = self.themes.keys().cloned().collect();
        names.sort();
        self.cached_theme_names = names;
    }

    pub fn set_theme(&mut self, name: &str) -> bool {
        if let Some(theme) = self.themes.get(name) {
            self.active_theme_name = name.to_string();
            self.current_config = theme.clone();
            self.cached_theme = self.current_config.to_iced_theme();
            info!("Switched theme to '{}'", name);
            true
        } else {
            false
        }
    }

    /// Returns a theme by name if registered.
    pub fn get(&self, name: &str) -> Option<&ThemeConfig> {
        self.themes.get(name)
    }

    /// Returns the cached iced theme. Cheap (`Arc` clone) and allocation-free
    /// compared to rebuilding via `to_iced_theme` every frame.
    pub fn theme(&self) -> Theme {
        self.cached_theme.clone()
    }

    pub fn theme_names(&self) -> &[String] {
        &self.cached_theme_names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_theme_manager() {
        let mut manager = ThemeManager::new();
        let names = manager.theme_names();

        assert!(names.contains(&DEFAULT_THEME_NAME.to_string()));
        assert!(names.contains(&LIGHT_THEME_NAME.to_string()));
        assert_eq!(manager.active_theme_name, DEFAULT_THEME_NAME);
        assert_eq!(manager.current_config.name, DEFAULT_THEME_NAME);

        assert!(manager.set_theme(LIGHT_THEME_NAME));
        assert_eq!(manager.active_theme_name, LIGHT_THEME_NAME);

        let switched = manager.set_theme(DEFAULT_THEME_NAME);
        assert!(switched);
        assert_eq!(manager.active_theme_name, DEFAULT_THEME_NAME);
        assert_eq!(manager.current_config.name, DEFAULT_THEME_NAME);

        let invalid = manager.set_theme("NonExistentTheme");
        assert!(!invalid);
    }

    #[cfg(feature = "toml")]
    #[test]
    fn test_load_from_folder() {
        let dir = std::env::temp_dir().join(format!("cadence_theme_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        fs::write(
            dir.join("custom.toml"),
            r##"
name = "Custom Test"
background = "#101010"
surface = "#181818"
surface_hover = "#242424"
border = "#303030"
primary = "#ff5500"
accent = "#999999"
text = "#eeeeee"
text_muted = "#888888"
success = "#00cc66"
warning = "#ffaa00"
danger = "#ee4444"
"##,
        )
        .unwrap();

        let mut manager = ThemeManager::new();
        manager.load_from_dirs(&[&dir]);
        assert!(manager.theme_names().contains(&"Custom Test".to_string()));
        assert!(manager.set_theme("Custom Test"));
        assert_eq!(manager.current_config.name, "Custom Test");

        let _ = fs::remove_dir_all(&dir);
    }
}
