# Zacess contrast core

WCAG 2.2 contrast ratios, alpha compositing and colour vision simulation in sRGB. This is the
shared maths behind [zacess-contrast](https://crates.io/crates/zacess-contrast).

```rust
use zacess_contrast_core::{Rgb, Rgba, contrast_ratio, contrast_ratio_over, too_close};

assert_eq!(contrast_ratio(Rgb::BLACK, Rgb::WHITE), 21.0);

// half transparent white over black is drawn as mid grey
let half: Rgba = "#ffffff80".parse().unwrap();
assert_eq!(half.over(Rgb::BLACK).hex(), "#808080");
assert!(contrast_ratio_over(half, Rgb::BLACK) > 5.0);

// the deficiencies under which two colours sit closer than 0.06 in OKLab
let red: Rgb = "#b35a00".parse().unwrap();
let green: Rgb = "#5a7a00".parse().unwrap();
assert!(!too_close(red, green, 0.06).is_empty());
```

| Item | What it does |
| --- | --- |
| `contrast_ratio`, `Rgb::relative_luminance` | The WCAG 2.2 formulas |
| `Rgba::over`, `contrast_ratio_over` | Composite a translucent colour in encoded sRGB, as terminals blend |
| `from_display_p3` | Convert Display P3 channels to sRGB |
| `simulate`, `simulated_distance`, `too_close` | Machado, Oliveira and Fernandes simulations of protanopia, deuteranopia and tritanopia, compared in OKLab |
| `floor2` | Round a ratio down for display. It never overstates the real one |

The crate supports Rust 1.88 and depends only on serde. Licensed under
[Apache-2.0](https://github.com/zacesshq/contrast/blob/main/LICENSE).
