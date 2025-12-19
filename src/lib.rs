//! Polyphonotopic Colors - OKLCH-based color palette
//!
//! Uses the `palette` crate for color math.
//!
//! ```rust
//! use polyphonotopic_colors::{colors, oklch};
//!
//! // Use predefined colors
//! let primary = colors::accent::primary();
//! println!("Primary hex: {}", polyphonotopic_colors::to_hex(primary));
//!
//! // Generate a pastel from any hue
//! let my_pastel = oklch(0.85, 0.05, 180.0);
//! ```

use palette::{Oklch, Srgb, IntoColor, FromColor};

#[cfg(feature = "web")]
mod web;

#[cfg(feature = "web")]
pub use web::*;

/// Convenience constructor for Oklch
pub fn oklch(l: f32, c: f32, h: f32) -> Oklch {
    Oklch::new(l, c, h)
}

/// Generate a pastel from a hue (L:85%, C:5%)
pub fn pastel(h: f32) -> Oklch {
    oklch(0.85, 0.05, h)
}

/// Convert to CSS oklch() string
pub fn to_css(color: Oklch) -> String {
    format!(
        "oklch({:.1}% {:.3} {:.1})",
        color.l * 100.0,
        color.chroma,
        color.hue.into_positive_degrees()
    )
}

/// Convert to hex string
pub fn to_hex(color: Oklch) -> String {
    let rgb: Srgb<u8> = Srgb::from_color(color).into_format();
    format!("#{:02x}{:02x}{:02x}", rgb.red, rgb.green, rgb.blue)
}

/// Parse hex string to Oklch
pub fn from_hex(hex: &str) -> Option<Oklch> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }

    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;

    let rgb: Srgb<f32> = Srgb::new(r, g, b).into_format();
    Some(rgb.into_color())
}

/// Predefined hue values
pub mod hues {
    pub const SAGE: f32 = 128.0;
    pub const OLIVE: f32 = 114.0;
    pub const SKY: f32 = 237.0;
    pub const MINT: f32 = 153.0;
    pub const LAVENDER: f32 = 283.0;
    pub const MAUVE: f32 = 320.0;
    pub const SAND: f32 = 72.0;
    pub const BLUSH: f32 = 27.0;
}

/// The color palette
pub mod colors {
    use palette::Oklch;
    use crate::oklch;

    pub mod base {
        use super::*;
        pub fn background() -> Oklch { oklch(0.25, 0.02, 128.0) }
        pub fn surface() -> Oklch { oklch(0.30, 0.025, 128.0) }
        pub fn surface_light() -> Oklch { oklch(0.35, 0.03, 128.0) }
    }

    pub mod accent {
        use super::*;
        pub fn primary() -> Oklch { oklch(0.75, 0.12, 128.0) }
        pub fn secondary() -> Oklch { oklch(0.70, 0.08, 237.0) }
        pub fn warm() -> Oklch { oklch(0.80, 0.10, 72.0) }
        pub fn rose() -> Oklch { oklch(0.70, 0.08, 27.0) }
    }

    pub mod pastel {
        use super::*;
        pub fn sage() -> Oklch { oklch(0.85, 0.05, 128.0) }
        pub fn olive() -> Oklch { oklch(0.85, 0.05, 114.0) }
        pub fn sky() -> Oklch { oklch(0.85, 0.05, 237.0) }
        pub fn mint() -> Oklch { oklch(0.85, 0.05, 153.0) }
        pub fn lavender() -> Oklch { oklch(0.85, 0.05, 283.0) }
        pub fn mauve() -> Oklch { oklch(0.85, 0.05, 320.0) }
        pub fn sand() -> Oklch { oklch(0.85, 0.05, 72.0) }
        pub fn blush() -> Oklch { oklch(0.85, 0.05, 27.0) }
    }
}

/// Generate CSS custom properties
pub fn generate_css() -> String {
    use colors::*;

    format!(
        r#"/* Polyphonotopic Colors - Generated */
:root {{
  /* Base */
  --color-background: {};
  --color-surface: {};
  --color-surface-light: {};

  /* Accents */
  --color-primary: {};
  --color-secondary: {};
  --color-warm: {};
  --color-rose: {};

  /* Pastels */
  --color-pastel-sage: {};
  --color-pastel-olive: {};
  --color-pastel-sky: {};
  --color-pastel-mint: {};
  --color-pastel-lavender: {};
  --color-pastel-mauve: {};
  --color-pastel-sand: {};
  --color-pastel-blush: {};
}}
"#,
        to_css(base::background()),
        to_css(base::surface()),
        to_css(base::surface_light()),
        to_css(accent::primary()),
        to_css(accent::secondary()),
        to_css(accent::warm()),
        to_css(accent::rose()),
        to_css(pastel::sage()),
        to_css(pastel::olive()),
        to_css(pastel::sky()),
        to_css(pastel::mint()),
        to_css(pastel::lavender()),
        to_css(pastel::mauve()),
        to_css(pastel::sand()),
        to_css(pastel::blush()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_hex() {
        let sage = colors::accent::primary();
        let hex = to_hex(sage);
        assert!(hex.starts_with("#"));
        assert_eq!(hex.len(), 7);
    }

    #[test]
    fn test_hex_roundtrip() {
        let original = oklch(0.75, 0.12, 128.0);
        let hex = to_hex(original);
        let parsed = from_hex(&hex).unwrap();
        assert!((original.l - parsed.l).abs() < 0.02);
    }

    #[test]
    fn test_pastel() {
        let p = pastel(180.0);
        assert!((p.l - 0.85).abs() < 0.001);
        assert!((p.chroma - 0.05).abs() < 0.001);
    }
}
