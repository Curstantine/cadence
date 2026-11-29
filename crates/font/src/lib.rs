use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize};

pub const DEFAULT_UI_FONT_SIZE: u16 = 12;
pub const MIN_UI_FONT_SIZE: u16 = 10;
pub const MAX_UI_FONT_SIZE: u16 = 18;

fn intern_str(s: &str) -> &'static str {
    static INTERNED: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut guard = INTERNED.lock().unwrap();
    let set = guard.get_or_insert_with(HashSet::new);
    if let Some(&existing) = set.get(s) {
        existing
    } else {
        let leaked: &'static str = Box::leak(s.to_string().into_boxed_str());
        set.insert(leaked);
        leaked
    }
}

/// Resolves an optional font family name to an [`iced::Font`].
pub fn font_from_family_name(name: Option<&str>) -> iced::Font {
    if let Some(name) = name {
        let family_static = intern_str(name);
        iced::Font::new(family_static)
    } else {
        iced::Font::DEFAULT
    }
}

/// Sorted, de-duplicated family names for a system font picker.
/// Uses `fontdb` (memory-mapped, parses name tables only).
pub fn list_font_families() -> Vec<String> {
    use iced::advanced::graphics::text::cosmic_text::fontdb;

    let mut db = fontdb::Database::new();
    db.load_system_fonts();

    let mut families = BTreeSet::new();
    for face in db.faces() {
        if let Some((name, _)) = face.families.first() {
            families.insert(name.clone());
        }
    }

    families.into_iter().collect()
}

/// Resolves the native Windows icon font (`Segoe Fluent Icons` on Windows 11,
/// falling back to `Segoe MDL2 Assets` on Windows 10), cached after the first lookup.
/// Returns `None` on non-Windows platforms or if neither font is installed.
#[cfg(windows)]
pub fn windows_icon_font() -> Option<iced::Font> {
    use std::sync::OnceLock;
    static FONT: OnceLock<Option<iced::Font>> = OnceLock::new();
    *FONT.get_or_init(|| {
        use iced::advanced::graphics::text::cosmic_text::fontdb;
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        for name in ["Segoe Fluent Icons", "Segoe MDL2 Assets"] {
            if db
                .faces()
                .any(|f| f.families.iter().any(|(fam, _)| fam == name))
            {
                return Some(iced::Font::new(name));
            }
        }
        None
    })
}

/// Bundled UI font family and base UI font size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub family: iced::Font,
    pub size: u16,
}

impl Font {
    pub const DEFAULT: Self = Self {
        family: iced::Font::DEFAULT,
        size: DEFAULT_UI_FONT_SIZE,
    };

    pub const fn new(family: iced::Font, size: u16) -> Self {
        Self { family, size }
    }

    /// Multiplier relative to [`DEFAULT_UI_FONT_SIZE`] (`12` px).
    pub fn scale(self) -> f32 {
        f32::from(self.size) / f32::from(DEFAULT_UI_FONT_SIZE)
    }

    /// Scales a base point size (designed for 12 px UI) by the active UI font size.
    pub fn px(self, base: f32) -> f32 {
        (base * self.scale()).round()
    }
}

impl Default for Font {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<iced::Font> for Font {
    fn from(family: iced::Font) -> Self {
        Self::new(family, DEFAULT_UI_FONT_SIZE)
    }
}

impl From<Font> for iced::Font {
    fn from(ui: Font) -> Self {
        ui.family
    }
}

/// A reusable font preference slot with clamped point size and a cached [`iced::Font`] handle.
#[derive(Debug, Clone, PartialEq)]
pub struct FontSlot {
    pub family: Option<String>,
    pub size: u16,
    min_size: u16,
    max_size: u16,
    cached: Option<iced::Font>,
}

impl FontSlot {
    pub fn new(family: Option<String>, size: u16, min_size: u16, max_size: u16) -> Self {
        let cached = family
            .as_deref()
            .map(|name| font_from_family_name(Some(name)));
        Self {
            family,
            size: size.clamp(min_size, max_size),
            min_size,
            max_size,
            cached,
        }
    }

    pub fn set_family(&mut self, family: Option<String>) {
        self.cached = family
            .as_deref()
            .map(|name| font_from_family_name(Some(name)));
        self.family = family;
    }

    pub fn set_size(&mut self, size: u16) {
        self.size = size.clamp(self.min_size, self.max_size);
    }

    /// Returns the cached [`iced::Font`], or `fallback` if no family is configured.
    pub fn iced_font_or(&self, fallback: iced::Font) -> iced::Font {
        self.cached.unwrap_or(fallback)
    }

    /// Returns a bundled [`Font`] using `fallback` when no family is set.
    pub fn font_or(&self, fallback: iced::Font) -> Font {
        Font::new(self.iced_font_or(fallback), self.size)
    }
}

/// Single source of truth for persisted primary UI font preferences and its cached [`iced::Font`].
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct FontConfig {
    #[cfg_attr(feature = "serde", serde(default, rename = "primary_font"))]
    pub ui: Option<String>,
    #[cfg_attr(
        feature = "serde",
        serde(default = "default_ui_font_size", rename = "ui_font_size")
    )]
    pub ui_size: u16,

    #[cfg_attr(feature = "serde", serde(skip))]
    ui_iced: iced::Font,
}

#[cfg(feature = "serde")]
fn default_ui_font_size() -> u16 {
    DEFAULT_UI_FONT_SIZE
}

#[cfg(feature = "serde")]
#[derive(Deserialize)]
struct RawFontConfig {
    #[serde(default, rename = "primary_font")]
    ui: Option<String>,
    #[serde(default = "default_ui_font_size", rename = "ui_font_size")]
    ui_size: u16,
}

#[cfg(feature = "serde")]
impl<'de> Deserialize<'de> for FontConfig {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawFontConfig::deserialize(deserializer)?;
        Ok(Self::new(raw.ui, raw.ui_size))
    }
}

impl Default for FontConfig {
    fn default() -> Self {
        Self::new(None, DEFAULT_UI_FONT_SIZE)
    }
}

impl FontConfig {
    pub fn new(ui: Option<String>, ui_size: u16) -> Self {
        let ui_iced = font_from_family_name(ui.as_deref());
        Self {
            ui,
            ui_size: ui_size.clamp(MIN_UI_FONT_SIZE, MAX_UI_FONT_SIZE),
            ui_iced,
        }
    }

    pub fn set_ui(&mut self, font: Option<String>) {
        self.ui_iced = font_from_family_name(font.as_deref());
        self.ui = font;
    }

    pub fn set_ui_size(&mut self, size: u16) {
        self.ui_size = size.clamp(MIN_UI_FONT_SIZE, MAX_UI_FONT_SIZE);
    }

    /// Bundled UI font family and base UI font size.
    pub fn ui_font(&self) -> Font {
        Font::new(self.ui_iced, self.ui_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_config_defaults_and_updates() {
        let mut cfg = FontConfig::default();
        assert_eq!(cfg.ui, None);
        assert_eq!(cfg.ui_size, DEFAULT_UI_FONT_SIZE);
        assert_eq!(cfg.ui_font(), Font::DEFAULT);

        cfg.set_ui(Some("Inter".to_string()));
        assert_eq!(cfg.ui.as_deref(), Some("Inter"));
        assert_eq!(cfg.ui_font().family, font_from_family_name(Some("Inter")));

        cfg.set_ui_size(50);
        assert_eq!(cfg.ui_size, MAX_UI_FONT_SIZE);
        cfg.set_ui_size(4);
        assert_eq!(cfg.ui_size, MIN_UI_FONT_SIZE);
        cfg.set_ui_size(14);
        assert_eq!(cfg.ui_font().size, 14);
        assert_eq!(cfg.ui_font().px(12.0), 14.0);
    }

    #[test]
    fn test_font_slot_clamping_and_fallback() {
        let mut slot = FontSlot::new(None, 30, 11, 28);
        assert_eq!(slot.size, 28);
        assert_eq!(
            slot.iced_font_or(iced::Font::MONOSPACE),
            iced::Font::MONOSPACE
        );

        slot.set_family(Some("Noto Serif".to_string()));
        assert_eq!(
            slot.iced_font_or(iced::Font::DEFAULT),
            font_from_family_name(Some("Noto Serif"))
        );

        slot.set_size(4);
        assert_eq!(slot.size, 11);
    }
}
