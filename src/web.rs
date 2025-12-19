//! WASM bindings for web usage

use wasm_bindgen::prelude::*;
use palette::Oklch;
use crate::{oklch, to_css, to_hex, from_hex, pastel, colors, hues};

#[wasm_bindgen]
pub struct WasmOklch {
    inner: Oklch,
}

#[wasm_bindgen]
impl WasmOklch {
    #[wasm_bindgen(constructor)]
    pub fn new(l: f32, c: f32, h: f32) -> Self {
        Self { inner: oklch(l, c, h) }
    }

    #[wasm_bindgen]
    pub fn pastel(h: f32) -> Self {
        Self { inner: pastel(h) }
    }

    #[wasm_bindgen]
    pub fn from_hex(hex: &str) -> Option<WasmOklch> {
        from_hex(hex).map(|inner| Self { inner })
    }

    #[wasm_bindgen]
    pub fn to_css(&self) -> String {
        to_css(self.inner)
    }

    #[wasm_bindgen]
    pub fn to_hex(&self) -> String {
        to_hex(self.inner)
    }

    #[wasm_bindgen]
    pub fn darken(&self, amount: f32) -> WasmOklch {
        Self { inner: oklch((self.inner.l - amount).max(0.0), self.inner.chroma, self.inner.hue.into_positive_degrees()) }
    }

    #[wasm_bindgen]
    pub fn lighten(&self, amount: f32) -> WasmOklch {
        Self { inner: oklch((self.inner.l + amount).min(1.0), self.inner.chroma, self.inner.hue.into_positive_degrees()) }
    }

    #[wasm_bindgen]
    pub fn desaturate(&self, amount: f32) -> WasmOklch {
        Self { inner: oklch(self.inner.l, (self.inner.chroma - amount).max(0.0), self.inner.hue.into_positive_degrees()) }
    }

    #[wasm_bindgen]
    pub fn saturate(&self, amount: f32) -> WasmOklch {
        Self { inner: oklch(self.inner.l, self.inner.chroma + amount, self.inner.hue.into_positive_degrees()) }
    }

    #[wasm_bindgen(getter)]
    pub fn l(&self) -> f32 { self.inner.l }

    #[wasm_bindgen(getter)]
    pub fn c(&self) -> f32 { self.inner.chroma }

    #[wasm_bindgen(getter)]
    pub fn h(&self) -> f32 { self.inner.hue.into_positive_degrees() }
}

// Expose hues
#[wasm_bindgen]
pub fn hue_sage() -> f32 { hues::SAGE }
#[wasm_bindgen]
pub fn hue_olive() -> f32 { hues::OLIVE }
#[wasm_bindgen]
pub fn hue_sky() -> f32 { hues::SKY }
#[wasm_bindgen]
pub fn hue_mint() -> f32 { hues::MINT }
#[wasm_bindgen]
pub fn hue_lavender() -> f32 { hues::LAVENDER }
#[wasm_bindgen]
pub fn hue_mauve() -> f32 { hues::MAUVE }
#[wasm_bindgen]
pub fn hue_sand() -> f32 { hues::SAND }
#[wasm_bindgen]
pub fn hue_blush() -> f32 { hues::BLUSH }

// Expose palette colors
#[wasm_bindgen]
pub fn palette_background() -> WasmOklch {
    WasmOklch { inner: colors::base::background() }
}

#[wasm_bindgen]
pub fn palette_surface() -> WasmOklch {
    WasmOklch { inner: colors::base::surface() }
}

#[wasm_bindgen]
pub fn palette_primary() -> WasmOklch {
    WasmOklch { inner: colors::accent::primary() }
}

#[wasm_bindgen]
pub fn palette_secondary() -> WasmOklch {
    WasmOklch { inner: colors::accent::secondary() }
}

#[wasm_bindgen]
pub fn palette_warm() -> WasmOklch {
    WasmOklch { inner: colors::accent::warm() }
}

#[wasm_bindgen]
pub fn palette_rose() -> WasmOklch {
    WasmOklch { inner: colors::accent::rose() }
}

#[wasm_bindgen]
pub fn wasm_generate_css() -> String {
    crate::generate_css()
}
