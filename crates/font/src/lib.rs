use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;

#[cfg(feature = "serde")]
use serde::{Deserialize, Deserializer, Serialize};

pub const DEFAULT_FONT_SIZE: u16 = 12;
pub const MIN_FONT_SIZE: u16 = 10;
pub const MAX_FONT_SIZE: u16 = 18;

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

/// Bundled font family and base font size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Font {
    pub family: iced::Font,
    pub size: u16,
}

impl Font {
    pub const DEFAULT: Self = Self {
        family: iced::Font::DEFAULT,
        size: DEFAULT_FONT_SIZE,
    };

    pub const fn new(family: iced::Font, size: u16) -> Self {
        Self { family, size }
    }

    /// Multiplier relative to [`DEFAULT_FONT_SIZE`] (`12` px).
    pub fn scale(self) -> f32 {
        f32::from(self.size) / f32::from(DEFAULT_FONT_SIZE)
    }

    /// Scales a base point size (designed for 12 px UI) by the active font size.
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
        Self::new(family, DEFAULT_FONT_SIZE)
    }
}

impl From<Font> for iced::Font {
    fn from(font: Font) -> Self {
        font.family
    }
}

/// A reusable font preference slot with clamped point size and a cached [`iced::Font`] handle.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct FontSlot<
    const DEFAULT: u16 = DEFAULT_FONT_SIZE,
    const MIN: u16 = MIN_FONT_SIZE,
    const MAX: u16 = MAX_FONT_SIZE,
> {
    pub family: Option<String>,
    pub size: u16,
    #[cfg_attr(feature = "serde", serde(skip))]
    cached: Option<iced::Font>,
}

impl<const DEFAULT: u16, const MIN: u16, const MAX: u16> Default for FontSlot<DEFAULT, MIN, MAX> {
    fn default() -> Self {
        Self::new(None, DEFAULT)
    }
}

impl<const DEFAULT: u16, const MIN: u16, const MAX: u16> FontSlot<DEFAULT, MIN, MAX> {
    pub fn new(family: Option<String>, size: u16) -> Self {
        const {
            assert!(MIN <= MAX, "MIN must be <= MAX");
        }
        let cached = family
            .as_deref()
            .map(|name| font_from_family_name(Some(name)));
        Self {
            family,
            size: size.clamp(MIN, MAX),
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
        const {
            assert!(MIN <= MAX, "MIN must be <= MAX");
        }
        self.size = size.clamp(MIN, MAX);
    }

    /// Returns the cached [`iced::Font`], falling back to [`iced::Font::DEFAULT`].
    pub fn iced_font(&self) -> iced::Font {
        self.iced_font_or(iced::Font::DEFAULT)
    }

    /// Returns the cached [`iced::Font`], or `fallback` if no family is configured.
    pub fn iced_font_or(&self, fallback: iced::Font) -> iced::Font {
        self.cached.unwrap_or(fallback)
    }

    /// Returns a bundled [`Font`], falling back to [`iced::Font::DEFAULT`] when no family is set.
    pub fn font(&self) -> Font {
        self.font_or(iced::Font::DEFAULT)
    }

    /// Returns a bundled [`Font`] using `fallback` when no family is set.
    pub fn font_or(&self, fallback: iced::Font) -> Font {
        Font::new(self.iced_font_or(fallback), self.size)
    }
}

impl<const DEFAULT: u16, const MIN: u16, const MAX: u16> From<&FontSlot<DEFAULT, MIN, MAX>>
    for Font
{
    fn from(slot: &FontSlot<DEFAULT, MIN, MAX>) -> Self {
        slot.font()
    }
}

#[cfg(feature = "serde")]
#[derive(Deserialize)]
struct RawFontSlot {
    #[serde(default)]
    family: Option<String>,
    #[serde(default)]
    size: Option<u16>,
}

#[cfg(feature = "serde")]
impl<'de, const DEFAULT: u16, const MIN: u16, const MAX: u16> Deserialize<'de>
    for FontSlot<DEFAULT, MIN, MAX>
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawFontSlot::deserialize(deserializer)?;
        Ok(Self::new(raw.family, raw.size.unwrap_or(DEFAULT)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_slot_defaults_and_updates() {
        let mut slot: FontSlot = FontSlot::default();
        assert_eq!(slot.family, None);
        assert_eq!(slot.size, DEFAULT_FONT_SIZE);
        assert_eq!(slot.font(), Font::DEFAULT);

        slot.set_family(Some("Inter".to_string()));
        assert_eq!(slot.family.as_deref(), Some("Inter"));
        assert_eq!(slot.font().family, font_from_family_name(Some("Inter")));

        slot.set_size(50);
        assert_eq!(slot.size, MAX_FONT_SIZE);
        slot.set_size(4);
        assert_eq!(slot.size, MIN_FONT_SIZE);
        slot.set_size(14);
        assert_eq!(slot.font().size, 14);
        assert_eq!(slot.font().px(12.0), 14.0);
    }

    #[test]
    fn test_font_slot_custom_bounds_and_fallback() {
        let mut slot = FontSlot::<16, 11, 28>::new(None, 30);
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

    #[cfg(feature = "serde")]
    #[test]
    fn test_font_slot_serde_roundtrip_and_clamping() {
        #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
        struct AppConfig {
            #[serde(default)]
            ui: FontSlot,
            #[serde(default)]
            lyrics: FontSlot<16, 11, 28>,
        }

        let cfg = toml::from_str::<AppConfig>("").unwrap();
        assert_eq!(cfg.ui, FontSlot::default());
        assert_eq!(cfg.lyrics, FontSlot::<16, 11, 28>::default());

        let parsed: AppConfig = toml::from_str(
            r#"
            [ui]
            family = "Inter"
            size = 99

            [lyrics]
            family = "Noto Serif"
            size = 24
            "#,
        )
        .unwrap();
        assert_eq!(parsed.ui.size, MAX_FONT_SIZE);
        assert_eq!(parsed.ui.iced_font(), font_from_family_name(Some("Inter")));
        assert_eq!(parsed.lyrics.size, 24);
        assert_eq!(
            parsed.lyrics.iced_font(),
            font_from_family_name(Some("Noto Serif"))
        );

        let serialized = toml::to_string(&parsed).unwrap();
        let reparsed: AppConfig = toml::from_str(&serialized).unwrap();
        assert_eq!(reparsed, parsed);
    }
}
