# Polyphonotopic Colors

OKLCH-based color palette for perceptually uniform, beautiful pastels.

Built on the [`palette`](https://crates.io/crates/palette) crate.

## Why OKLCH?

- **Perceptually uniform** - equal numeric steps = equal perceived change
- **Perfect pastels** - just dial down chroma, keep hue
- **No weird brightness jumps** - unlike HSL where yellow appears brighter than blue

## Usage

### Rust (native or WASM)

```toml
[dependencies]
polyphonotopic-colors = { git = "https://github.com/polyphonotopes/colors" }
```

```rust
use polyphonotopic_colors::{colors, oklch, pastel, to_css, to_hex};

// Predefined colors
let primary = colors::accent::primary();
println!("{}", to_css(primary));  // oklch(75.0% 0.120 128.0)
println!("{}", to_hex(primary));  // #99bc66

// Generate a pastel from any hue
let my_pastel = pastel(180.0);  // oklch(85% 0.05 180)

// Custom color
let custom = oklch(0.7, 0.1, 200.0);
```

### CSS (generated)

```rust
// Generate CSS custom properties
let css = polyphonotopic_colors::generate_css();
std::fs::write("colors.css", css).unwrap();
```

Output:
```css
:root {
  --color-background: oklch(25.0% 0.020 128.0);
  --color-primary: oklch(75.0% 0.120 128.0);
  /* ... */
}
```

## The Palette

### Base (dark mode)
| Name | L | C | H | Hex |
|------|---|---|---|-----|
| background | 25% | 0.02 | 128 | `#1f2419` |
| surface | 30% | 0.025 | 128 | `#2a3023` |

### Accents
| Name | L | C | H | Hex |
|------|---|---|---|-----|
| primary (sage) | 75% | 0.12 | 128 | `#99bc66` |
| secondary (sky) | 70% | 0.08 | 237 | `#6da6ca` |
| warm (tan) | 80% | 0.10 | 72 | `#e6b374` |
| rose | 70% | 0.08 | 27 | `#d49a8e` |

### Pastels (L:85% C:0.05)
| Name | Hue | Hex |
|------|-----|-----|
| sage | 128 | `#c5d4b2` |
| olive | 114 | `#cdd2ad` |
| sky | 237 | `#b0d3eb` |
| mint | 153 | `#b6d8bf` |
| lavender | 283 | `#c9caee` |
| mauve | 320 | `#ddc4e2` |
| sand | 72 | `#e3c9ab` |
| blush | 27 | `#edc2bc` |

## WASM

Enable the `web` feature for WASM bindings:

```toml
polyphonotopic-colors = { git = "...", features = ["web"] }
```

```js
import init, { WasmOklch, palette_primary } from 'polyphonotopic-colors';

await init();

const primary = palette_primary();
console.log(primary.to_css());  // oklch(75.0% 0.120 128.0)

// Create custom colors
const pastel = WasmOklch.pastel(180);
console.log(pastel.to_hex());
```

## Origin

Derived from the GNOME neogeo-l wallpaper using perceptual color extraction.

## License

MIT
