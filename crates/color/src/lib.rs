#[cfg(feature = "iced")]
use iced::Color;

/// Converts an sRGB channel (`0.0..=1.0`) to linear-light space per IEC 61966-2-1.
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts a linear-light channel (`0.0..=1.0`) to sRGB per IEC 61966-2-1.
pub fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// Computes WCAG 2.1 relative luminance (`0.0..=1.0`) from linear-light RGB channels.
pub fn relative_luminance_linear(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

/// Computes WCAG 2.1 relative luminance (`0.0..=1.0`) from sRGB channels (`0.0..=1.0`).
pub fn relative_luminance_rgb(rgb: [f32; 3]) -> f32 {
    relative_luminance_linear([
        srgb_to_linear(rgb[0]),
        srgb_to_linear(rgb[1]),
        srgb_to_linear(rgb[2]),
    ])
}

/// Computes the WCAG contrast ratio (`1.0..=21.0`) between two relative luminances.
pub fn contrast_ratio(l1: f32, l2: f32) -> f32 {
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

/// Models linear-space alpha blending of an sRGB RGBA foreground over a backdrop of luminance `bg_lum`.
pub fn effective_fg_luminance_rgba(rgba: [f32; 4], bg_lum: f32) -> f32 {
    rgba[3] * relative_luminance_rgb([rgba[0], rgba[1], rgba[2]]) + (1.0 - rgba[3]) * bg_lum
}

/// Computes the WCAG contrast ratio of a (possibly semi-transparent) sRGB RGBA foreground over `bg_lum`.
pub fn effective_contrast_rgba(rgba: [f32; 4], bg_lum: f32) -> f32 {
    contrast_ratio(effective_fg_luminance_rgba(rgba, bg_lum), bg_lum)
}

/// Constructs an opaque [`Color`] from a `0xRRGGBB` integer literal at compile time.
#[cfg(feature = "iced")]
pub const fn rgb_hex(hex: u32) -> Color {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    Color::from_rgb(r, g, b)
}

/// Computes WCAG 2.1 relative luminance (`0.0..=1.0`) for an sRGB [`Color`].
#[cfg(feature = "iced")]
pub fn relative_luminance(c: Color) -> f32 {
    relative_luminance_rgb([c.r, c.g, c.b])
}

/// Models linear-space alpha blending of a foreground [`Color`] over a backdrop of luminance `bg_lum`.
#[cfg(feature = "iced")]
pub fn effective_fg_luminance(fg: Color, bg_lum: f32) -> f32 {
    effective_fg_luminance_rgba([fg.r, fg.g, fg.b, fg.a], bg_lum)
}

/// Linearly interpolates two RGBA colors by `t` (clamped to `0.0..=1.0`).
pub fn lerp_rgba(from: [f32; 4], to: [f32; 4], t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    [
        from[0] + (to[0] - from[0]) * t,
        from[1] + (to[1] - from[1]) * t,
        from[2] + (to[2] - from[2]) * t,
        from[3] + (to[3] - from[3]) * t,
    ]
}

/// Computes the WCAG contrast ratio of a (possibly semi-transparent) foreground [`Color`] over `bg_lum`.
#[cfg(feature = "iced")]
pub fn effective_contrast(fg: Color, bg_lum: f32) -> f32 {
    effective_contrast_rgba([fg.r, fg.g, fg.b, fg.a], bg_lum)
}

/// Linearly interpolates two [`Color`] values by `t` (clamped to `0.0..=1.0`).
#[cfg(feature = "iced")]
pub fn lerp_color(from: Color, to: Color, t: f32) -> Color {
    let [r, g, b, a] = lerp_rgba([from.r, from.g, from.b, from.a], [to.r, to.g, to.b, to.a], t);
    Color { r, g, b, a }
}

#[cfg(feature = "serde")]
pub mod hex_color {
    use super::*;
    use serde::{Deserialize, Deserializer, Serializer, de::Error as _};

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Color, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse::<Color>()
            .map_err(|_| D::Error::custom(format!("invalid hex color: {s}")))
    }

    pub fn serialize<S>(color: &Color, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let [r, g, b, a] = color.into_rgba8();
        let hex = if a == 255 {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        };
        serializer.serialize_str(&hex)
    }
}

#[cfg(feature = "serde")]
pub mod opt_hex_color {
    use super::*;
    use serde::{Deserialize, Deserializer, Serializer, de::Error as _};

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Color>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<String>::deserialize(deserializer)?;
        match opt {
            Some(s) => s
                .parse::<Color>()
                .map(Some)
                .map_err(|_| D::Error::custom(format!("invalid hex color: {s}"))),
            None => Ok(None),
        }
    }

    pub fn serialize<S>(color: &Option<Color>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match color {
            Some(c) => super::hex_color::serialize(c, serializer),
            None => serializer.serialize_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_srgb_linear_roundtrip() {
        for &v in &[0.0_f32, 0.02, 0.04045, 0.25, 0.5, 0.85, 1.0] {
            let rt = linear_to_srgb(srgb_to_linear(v));
            assert!((rt - v).abs() < 1e-5, "roundtrip mismatch for {v}: {rt}");
        }
    }

    #[test]
    fn test_relative_luminance_rgb_extremes() {
        assert!((relative_luminance_rgb([0.0, 0.0, 0.0]) - 0.0).abs() < 1e-6);
        assert!((relative_luminance_rgb([1.0, 1.0, 1.0]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_contrast_ratio_extremes() {
        let max_contrast = contrast_ratio(0.0, 1.0);
        assert!((max_contrast - 21.0).abs() < 1e-4);

        let min_contrast = contrast_ratio(0.42, 0.42);
        assert!((min_contrast - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_effective_contrast_rgba_alpha_blending() {
        let opaque_white = [1.0, 1.0, 1.0, 1.0];
        assert!((effective_contrast_rgba(opaque_white, 0.0) - 21.0).abs() < 1e-4);

        let semi_white = [1.0, 1.0, 1.0, 0.5];
        let blended = effective_fg_luminance_rgba(semi_white, 0.0);
        assert!((blended - 0.5).abs() < 1e-6);
        assert!(effective_contrast_rgba(semi_white, 0.0) < 21.0);
        assert!(effective_contrast_rgba(semi_white, 0.0) > 10.0);
    }

    #[cfg(feature = "iced")]
    #[test]
    fn test_iced_color_helpers() {
        let white = rgb_hex(0xffffff);
        assert_eq!(white, Color::WHITE);
        assert!((effective_contrast(white, 0.0) - 21.0).abs() < 1e-4);

        let mid = lerp_color(
            Color::from_rgba(0.0, 0.0, 0.0, 1.0),
            Color::from_rgba(1.0, 1.0, 1.0, 0.0),
            0.5,
        );
        assert!((mid.r - 0.5).abs() < 1e-6);
        assert!((mid.g - 0.5).abs() < 1e-6);
        assert!((mid.b - 0.5).abs() < 1e-6);
        assert!((mid.a - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_lerp_rgba_clamps() {
        let a = [0.0, 0.2, 0.4, 1.0];
        let b = [1.0, 0.8, 0.6, 0.0];
        assert_eq!(lerp_rgba(a, b, -1.0), a);
        assert_eq!(lerp_rgba(a, b, 2.0), b);
    }
}
