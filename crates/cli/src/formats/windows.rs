//! [Windows Terminal colour schemes](https://learn.microsoft.com/windows/terminal/customize-settings/color-schemes).
use crate::colour::{Rgb, Rgba};
use crate::scheme::{Format, Scheme, Surface};
use serde_json::Value;

const KEYS: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "purple",
    "cyan",
    "white",
    "brightBlack",
    "brightRed",
    "brightGreen",
    "brightYellow",
    "brightBlue",
    "brightPurple",
    "brightCyan",
    "brightWhite",
];

/// Accepts one scheme, an array of schemes or a settings file with a `schemes` list.
pub fn read(bytes: &[u8]) -> Result<Vec<Scheme>, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    match value.get("schemes").unwrap_or(&value) {
        Value::Array(list) if !list.is_empty() => list
            .iter()
            .enumerate()
            .map(|(i, s)| scheme(s).map_err(|e| format!("scheme {}: {e}", i + 1)))
            .collect(),
        v @ Value::Object(_) => Ok(vec![scheme(v)?]),
        _ => Err("expected a Windows Terminal scheme or a non-empty schemes list".into()),
    }
}

fn scheme(s: &Value) -> Result<Scheme, String> {
    let name = s["name"]
        .as_str()
        .filter(|v| !v.trim().is_empty())
        .ok_or("missing the scheme name")?;
    let mut scheme = Scheme::empty(name, Format::WindowsTerminal);
    let mut notes = Vec::new();
    let mut colour = |key: &str, required: bool| -> Result<Option<Rgba>, String> {
        match s.get(key) {
            None if required => Err(format!("missing {key}")),
            None => Ok(None),
            Some(v) => {
                let text = v
                    .as_str()
                    .ok_or_else(|| format!("{key}: expected a string"))?;
                let colour = argb(text).ok_or_else(|| {
                    format!("{key}: expected #RRGGBB or #AARRGGBB, found {text:?}")
                })?;
                if colour.is_none() {
                    notes.push(format!(
                        "{key} is translucent. Pairs that use it were not measured"
                    ));
                }
                Ok(colour.map(Rgba::opaque))
            }
        }
    };
    scheme.background = colour("background", true)?.map(|c| c.rgb);
    scheme.foreground = colour("foreground", true)?;
    for (slot, key) in scheme.ansi.iter_mut().zip(KEYS) {
        *slot = colour(key, true)?;
    }
    scheme.selection = colour("selectionBackground", false)?;
    let selected = colour("selectionForeground", false)?;
    scheme.cursor = colour("cursorColor", false)?;
    let cursor_text = colour("cursorText", false)?;
    scheme.dim = colour("dimForeground", false)?;
    // the atlas renderer picks black or white text by the selection's OKLab lightness
    scheme.selected = if s.get("selectionForeground").is_some() {
        selected
    } else {
        scheme.selection.map(|c| {
            Rgba::opaque(if c.rgb.to_oklab().l < 0.5 {
                Rgb::WHITE
            } else {
                Rgb::BLACK
            })
        })
    };
    // a block cursor draws its text in the background colour unless the scheme names one
    scheme.cursor_text = if s.get("cursorText").is_some() {
        cursor_text
    } else {
        scheme.background_paint()
    };
    // these are profile settings. People sometimes keep them beside a scheme
    if s["backgroundImage"].as_str().is_some_and(|v| !v.is_empty()) || s["useAcrylic"] == true {
        scheme.surface = Surface::Image;
    } else if let Some(opacity) = s["opacity"].as_f64().filter(|o| *o < 100.0) {
        scheme.surface = Surface::Translucent((opacity / 100.0).max(0.0));
    }
    scheme.notes = notes;
    Ok(scheme)
}

/// `#RRGGBB` or `#AARRGGBB` where only a fully opaque alpha can be measured.
fn argb(text: &str) -> Option<Option<Rgb>> {
    let digits = text.strip_prefix('#')?;
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match digits.len() {
        6 => text.parse().ok().map(Some),
        8 if digits[..2].eq_ignore_ascii_case("ff") => {
            format!("#{}", &digits[2..]).parse().ok().map(Some)
        }
        8 => Some(None),
        _ => None,
    }
}
