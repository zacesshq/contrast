//! WCAG 2.2 contrast, alpha compositing and colour vision simulation in sRGB.
//!
//! adapted from Zacess Profile and Zacess Checks so all three measure a pair the same way, with
//! the WCAG 2.2 relative luminance and the Machado, Oliveira and Fernandes full severity matrices

use std::fmt;
use std::str::FromStr;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseHexError(pub String);

impl fmt::Display for ParseHexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\"{}\" is not a colour: write it as #rrggbb, such as #1a2b3c",
            self.0
        )
    }
}

impl std::error::Error for ParseHexError {}

impl Rgb {
    pub const BLACK: Rgb = Rgb::new(0, 0, 0);
    pub const WHITE: Rgb = Rgb::new(255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }

    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
    pub fn hex_bare(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
    pub fn xparse(self) -> String {
        format!("rgb:{:02x}/{:02x}/{:02x}", self.r, self.g, self.b)
    }

    fn channels(self) -> [f64; 3] {
        [
            f64::from(self.r) / 255.0,
            f64::from(self.g) / 255.0,
            f64::from(self.b) / 255.0,
        ]
    }

    pub fn linear(self) -> [f64; 3] {
        self.channels().map(srgb_to_linear)
    }
    pub fn relative_luminance(self) -> f64 {
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub fn to_oklab(self) -> Oklab {
        linear_to_oklab(self.linear())
    }

    pub fn to_oklch(self) -> Oklch {
        self.to_oklab().to_oklch()
    }
    pub fn from_linear(rgb: [f64; 3]) -> Rgb {
        let to_byte = |c: f64| (linear_to_srgb(c.clamp(0.0, 1.0)) * 255.0).round() as u8;
        Rgb::new(to_byte(rgb[0]), to_byte(rgb[1]), to_byte(rgb[2]))
    }
    pub fn tone(self) -> f64 {
        self.relative_luminance().cbrt()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deficiency {
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl Deficiency {
    pub const ALL: [Deficiency; 3] = [
        Deficiency::Protanopia,
        Deficiency::Deuteranopia,
        Deficiency::Tritanopia,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Deficiency::Protanopia => "protanopia",
            Deficiency::Deuteranopia => "deuteranopia",
            Deficiency::Tritanopia => "tritanopia",
        }
    }
    fn matrix(self) -> [[f64; 3]; 3] {
        match self {
            Deficiency::Protanopia => [
                [0.152_286, 1.052_583, -0.204_868],
                [0.114_503, 0.786_281, 0.099_216],
                [-0.003_882, -0.048_116, 1.051_998],
            ],
            Deficiency::Deuteranopia => [
                [0.367_322, 0.860_646, -0.227_968],
                [0.280_085, 0.672_501, 0.047_413],
                [-0.011_82, 0.042_94, 0.968_881],
            ],
            Deficiency::Tritanopia => [
                [1.255_528, -0.076_749, -0.178_779],
                [-0.078_411, 0.930_809, 0.147_602],
                [0.004_733, 0.691_367, 0.303_9],
            ],
        }
    }
}

impl fmt::Display for Deficiency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
pub fn simulate(colour: Rgb, deficiency: Deficiency) -> Rgb {
    let rgb = colour.linear();
    let m = deficiency.matrix();
    Rgb::from_linear(m.map(|row| row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]))
}
pub fn simulated_distance(a: Rgb, b: Rgb, deficiency: Deficiency) -> f64 {
    simulate(a, deficiency)
        .to_oklab()
        .distance(simulate(b, deficiency).to_oklab())
}

impl FromStr for Rgb {
    type Err = ParseHexError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ParseHexError(s.to_string());
        let digits = s.strip_prefix('#').ok_or_else(err)?;
        if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(err());
        }
        let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).map_err(|_| err());
        Ok(Rgb::new(byte(0)?, byte(2)?, byte(4)?))
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

impl serde::Serialize for Rgb {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.hex())
    }
}

impl<'de> serde::Deserialize<'de> for Rgb {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

pub fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn linear_to_oklab([r, g, b]: [f64; 3]) -> Oklab {
    let l = 0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b;
    let m = 0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b;
    let s = 0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    Oklab {
        l: 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        a: 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        b: 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    }
}

impl Oklab {
    pub fn to_linear(self) -> [f64; 3] {
        let l = self.l + 0.396_337_777_4 * self.a + 0.215_803_757_3 * self.b;
        let m = self.l - 0.105_561_345_8 * self.a - 0.063_854_172_8 * self.b;
        let s = self.l - 0.089_484_177_5 * self.a - 1.291_485_548 * self.b;
        let (l, m, s) = (l.powi(3), m.powi(3), s.powi(3));
        [
            4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
        ]
    }

    pub fn to_oklch(self) -> Oklch {
        let c = self.a.hypot(self.b);
        let h = self.b.atan2(self.a).to_degrees().rem_euclid(360.0);
        Oklch { l: self.l, c, h }
    }

    pub fn distance(self, other: Oklab) -> f64 {
        ((self.l - other.l).powi(2) + (self.a - other.a).powi(2) + (self.b - other.b).powi(2))
            .sqrt()
    }
}

impl Oklch {
    pub fn new(l: f64, c: f64, h: f64) -> Self {
        Oklch { l, c, h }
    }

    pub fn to_oklab(self) -> Oklab {
        let h = self.h.to_radians();
        Oklab {
            l: self.l,
            a: self.c * h.cos(),
            b: self.c * h.sin(),
        }
    }
    pub fn in_gamut(self) -> bool {
        self.to_oklab()
            .to_linear()
            .iter()
            .all(|&c| (-1e-6..=1.0 + 1e-6).contains(&c))
    }
    pub fn to_rgb(self) -> Rgb {
        let l = self.l.clamp(0.0, 1.0);
        let mut colour = Oklch::new(l, self.c.max(0.0), self.h);
        if !colour.in_gamut() {
            let (mut lo, mut hi) = (0.0, colour.c);
            for _ in 0..32 {
                let mid = (lo + hi) / 2.0;
                if Oklch::new(l, mid, self.h).in_gamut() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            colour.c = lo;
        }
        Rgb::from_linear(colour.to_oklab().to_linear())
    }
}
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let (la, lb) = (a.relative_luminance(), b.relative_luminance());
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}
pub fn floor2(x: f64) -> f64 {
    (x * 100.0).floor() / 100.0
}

/// A colour with an alpha channel, drawn over whatever lies beneath it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub rgb: Rgb,
    /// coverage from 0 (invisible) to 1 (opaque)
    pub alpha: f64,
}

impl Rgba {
    pub const fn opaque(rgb: Rgb) -> Self {
        Rgba { rgb, alpha: 1.0 }
    }

    /// Clamps `alpha` into 0 to 1. A malformed value can never brighten a colour.
    pub fn new(rgb: Rgb, alpha: f64) -> Self {
        let alpha = if alpha.is_nan() {
            0.0
        } else {
            alpha.clamp(0.0, 1.0)
        };
        Rgba { rgb, alpha }
    }

    pub fn is_opaque(self) -> bool {
        self.alpha >= 1.0
    }

    /// Composites this colour over an opaque background.
    ///
    /// terminals and browsers blend the encoded sRGB values rather than linear light. The
    /// result matches what reaches the screen
    pub fn over(self, background: Rgb) -> Rgb {
        if self.is_opaque() {
            return self.rgb;
        }
        let mix = |f: u8, b: u8| {
            (self.alpha * f64::from(f) + (1.0 - self.alpha) * f64::from(b)).round() as u8
        };
        Rgb::new(
            mix(self.rgb.r, background.r),
            mix(self.rgb.g, background.g),
            mix(self.rgb.b, background.b),
        )
    }

    pub fn hex(self) -> String {
        if self.is_opaque() {
            self.rgb.hex()
        } else {
            format!(
                "{}{:02x}",
                self.rgb.hex(),
                (self.alpha * 255.0).round() as u8
            )
        }
    }
}

impl From<Rgb> for Rgba {
    fn from(rgb: Rgb) -> Self {
        Rgba::opaque(rgb)
    }
}

impl FromStr for Rgba {
    type Err = ParseHexError;

    /// Reads `#rrggbb` or `#rrggbbaa`, the CSS order with alpha last.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s.strip_prefix('#').unwrap_or_default();
        if digits.len() == 8 && digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            let rgb: Rgb = format!("#{}", &digits[..6]).parse()?;
            let alpha =
                u8::from_str_radix(&digits[6..], 16).map_err(|_| ParseHexError(s.into()))?;
            return Ok(Rgba::new(rgb, f64::from(alpha) / 255.0));
        }
        s.parse().map(Rgba::opaque)
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

/// The WCAG 2.2 ratio of a possibly translucent foreground drawn on an opaque background.
pub fn contrast_ratio_over(foreground: Rgba, background: Rgb) -> f64 {
    contrast_ratio(foreground.over(background), background)
}

/// Converts Display P3 channels from 0 to 1 into sRGB.
///
/// colours outside sRGB are clipped, which moves them by less than the rounding to eight bits
/// does for the colours terminal schemes use
pub fn from_display_p3(r: f64, g: f64, b: f64) -> Rgb {
    let [r, g, b] = [r, g, b].map(|c| srgb_to_linear(c.clamp(0.0, 1.0)));
    Rgb::from_linear([
        1.224_940_176_280_559_8 * r - 0.224_940_176_280_56 * g,
        -0.042_056_954_709_688_16 * r + 1.042_056_954_709_688 * g,
        -0.019_637_554_590_334_43 * r - 0.078_636_045_550_631_88 * g + 1.098_273_600_140_966_3 * b,
    ])
}

/// The OKLab distance between two colours under each simulated deficiency.
pub fn simulated_distances(a: Rgb, b: Rgb) -> [(Deficiency, f64); 3] {
    Deficiency::ALL.map(|d| (d, simulated_distance(a, b, d)))
}

/// The deficiencies under which two colours sit closer than `floor` in OKLab.
///
/// used to warn when a pair such as red and green may only be told apart by hue
pub fn too_close(a: Rgb, b: Rgb, floor: f64) -> Vec<(Deficiency, f64)> {
    simulated_distances(a, b)
        .into_iter()
        .filter(|(_, d)| *d < floor)
        .collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    fn rgb(s: &str) -> Rgb {
        s.parse().unwrap()
    }

    #[test]
    fn black_on_white_is_21_to_1() {
        assert!((contrast_ratio(Rgb::BLACK, Rgb::WHITE) - 21.0).abs() < 1e-9);
        assert!((contrast_ratio(Rgb::WHITE, Rgb::BLACK) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn same_colour_is_1_to_1() {
        assert!((contrast_ratio(rgb("#777777"), rgb("#777777")) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn known_wcag_ratios() {
        assert_eq!(floor2(contrast_ratio(rgb("#767676"), Rgb::WHITE)), 4.54);
        assert_eq!(floor2(contrast_ratio(rgb("#777777"), Rgb::WHITE)), 4.47);
        assert_eq!(floor2(contrast_ratio(rgb("#595959"), Rgb::WHITE)), 7.0);
        assert_eq!(floor2(contrast_ratio(rgb("#ff0000"), Rgb::WHITE)), 3.99);
        assert_eq!(floor2(contrast_ratio(rgb("#0000ff"), Rgb::WHITE)), 8.59);
        assert_eq!(floor2(contrast_ratio(rgb("#00ff00"), Rgb::BLACK)), 15.3);
        assert_eq!(floor2(contrast_ratio(rgb("#111111"), Rgb::WHITE)), 18.88);
    }

    #[test]
    fn relative_luminance_endpoints() {
        assert_eq!(Rgb::BLACK.relative_luminance(), 0.0);
        assert!((Rgb::WHITE.relative_luminance() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn hex_round_trip_and_errors() {
        let c = rgb("#1A2b3C");
        assert_eq!(c, Rgb::new(0x1a, 0x2b, 0x3c));
        assert_eq!(c.hex(), "#1a2b3c");
        assert_eq!(c.xparse(), "rgb:1a/2b/3c");
        for bad in ["1a2b3c", "#1a2b3", "#1a2b3cd", "#gg0000", ""] {
            assert!(bad.parse::<Rgb>().is_err(), "{bad} should not parse");
        }
    }

    #[test]
    fn oklab_matches_published_values() {
        let white = Rgb::WHITE.to_oklab();
        assert!((white.l - 1.0).abs() < 1e-4 && white.a.abs() < 1e-4 && white.b.abs() < 1e-4);
        let red = rgb("#ff0000").to_oklab();
        assert!((red.l - 0.627_96).abs() < 1e-4);
        assert!((red.a - 0.224_86).abs() < 1e-4);
        assert!((red.b - 0.125_85).abs() < 1e-4);
        let blue = rgb("#0000ff").to_oklch();
        assert!((blue.l - 0.452_01).abs() < 1e-4);
        assert!((blue.h - 264.05).abs() < 0.1);
    }

    #[test]
    fn oklch_round_trip_is_exact_for_every_sample() {
        for hex in [
            "#000000", "#ffffff", "#ffd400", "#0049a3", "#97016b", "#80c201", "#fdf6e3",
        ] {
            let c = rgb(hex);
            assert_eq!(c.to_oklch().to_rgb(), c, "{hex}");
        }
    }

    #[test]
    fn out_of_gamut_keeps_lightness_and_hue() {
        let wild = Oklch::new(0.7, 0.5, 30.0);
        assert!(!wild.in_gamut());
        let mapped = wild.to_rgb().to_oklch();
        assert!((mapped.l - 0.7).abs() < 0.01);
        assert!((mapped.h - 30.0).abs() < 2.0);
    }

    #[test]
    fn simulation_matches_the_published_matrices() {
        for hex in ["#000000", "#ffffff", "#777777"] {
            for d in Deficiency::ALL {
                assert_eq!(simulate(rgb(hex), d), rgb(hex), "{hex} {d}");
            }
        }
        let red = simulate(rgb("#ff0000"), Deficiency::Protanopia);
        assert!(red.r < 0x80 && red.g < 0x80 && red.b < 0x10, "{red}");
        let (a, b) = (rgb("#b35a00"), rgb("#5a7a00"));
        assert!(a.to_oklab().distance(b.to_oklab()) > 0.1);
        assert!(simulated_distance(a, b, Deficiency::Deuteranopia) < 0.06);
    }

    #[test]
    fn tone_is_the_cube_root_of_luminance() {
        assert_eq!(Rgb::BLACK.tone(), 0.0);
        assert!((Rgb::WHITE.tone() - 1.0).abs() < 1e-12);
        let grey = rgb("#777777");
        assert!((grey.tone() - grey.to_oklab().l).abs() < 1e-3);
    }

    #[test]
    fn opaque_colours_are_unchanged_by_compositing() {
        let c = rgb("#123456");
        assert_eq!(Rgba::opaque(c).over(Rgb::WHITE), c);
    }

    #[test]
    fn half_white_over_black_is_mid_grey_in_encoded_space() {
        let half = Rgba::new(Rgb::WHITE, 0.5);
        assert_eq!(half.over(Rgb::BLACK), Rgb::new(128, 128, 128));
        let ratio = contrast_ratio_over(half, Rgb::BLACK);
        assert_eq!(
            floor2(ratio),
            floor2(contrast_ratio(rgb("#808080"), Rgb::BLACK))
        );
    }

    #[test]
    fn alpha_is_clamped() {
        assert_eq!(Rgba::new(Rgb::WHITE, 4.0).alpha, 1.0);
        assert_eq!(Rgba::new(Rgb::WHITE, -1.0).alpha, 0.0);
        assert_eq!(Rgba::new(Rgb::WHITE, f64::NAN).alpha, 0.0);
        assert_eq!(Rgba::new(Rgb::WHITE, 0.0).over(Rgb::BLACK), Rgb::BLACK);
    }

    #[test]
    fn rgba_parses_css_order() {
        let c: Rgba = "#ff000080".parse().unwrap();
        assert_eq!(c.rgb, rgb("#ff0000"));
        assert!((c.alpha - 128.0 / 255.0).abs() < 1e-9);
        assert_eq!(c.hex(), "#ff000080");
        assert!("#ff0000".parse::<Rgba>().unwrap().is_opaque());
        assert!("#ff00008".parse::<Rgba>().is_err());
        assert!("ff000080".parse::<Rgba>().is_err());
    }

    #[test]
    fn display_p3_primaries_clip_into_srgb() {
        assert_eq!(from_display_p3(1.0, 1.0, 1.0), Rgb::WHITE);
        assert_eq!(from_display_p3(0.0, 0.0, 0.0), Rgb::BLACK);
        assert_eq!(from_display_p3(1.0, 0.0, 0.0), rgb("#ff0000"));
        // a neutral grey stays neutral, give or take one step of rounding
        let mid = from_display_p3(0.5, 0.5, 0.5);
        for c in [mid.r, mid.g, mid.b] {
            assert!(c.abs_diff(128) <= 1, "{mid}");
        }
    }

    #[test]
    fn red_and_green_are_too_close_under_deuteranopia() {
        let close = too_close(rgb("#b35a00"), rgb("#5a7a00"), 0.06);
        assert!(close.iter().any(|(d, _)| *d == Deficiency::Deuteranopia));
        assert!(too_close(Rgb::BLACK, Rgb::WHITE, 0.06).is_empty());
    }
}

// runs the README examples as tests to keep the published docs true
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
