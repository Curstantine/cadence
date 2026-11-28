use std::collections::{BTreeSet, HashSet};
use std::sync::Mutex;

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

/// Sorted, de-duplicated family names for the font picker.
/// Uses fontdb (memory-mapped, parses name tables only), so nothing stays in RAM.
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

/// Resolves the native Windows caption icon font (`Segoe Fluent Icons` on Windows 11,
/// falling back to `Segoe MDL2 Assets` on Windows 10), cached after the first lookup.
/// Returns `None` on non-Windows platforms or if neither font is installed.
#[cfg(windows)]
pub fn windows_caption_font() -> Option<iced::Font> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_defaults_and_scaling() {
        let def = Font::DEFAULT;
        assert_eq!(def.size, DEFAULT_UI_FONT_SIZE);
        assert_eq!(def.family, iced::Font::DEFAULT);
        assert_eq!(def.scale(), 1.0);
        assert_eq!(def.px(12.0), 12.0);

        let scaled = Font::new(font_from_family_name(Some("Inter")), 14);
        assert_eq!(scaled.family, font_from_family_name(Some("Inter")));
        assert_eq!(scaled.px(12.0), 14.0);
        assert_eq!(font_from_family_name(None), iced::Font::DEFAULT);
    }
}
