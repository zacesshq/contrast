//! kitty and Ghostty files, which hold one setting per line.
use super::{hex, opaque};
use crate::colour::Rgba;
use crate::scheme::{Format, Scheme, Surface};
use std::collections::BTreeMap;

type Colour = Option<Rgba>;
type Fields = BTreeMap<String, (usize, String)>;

fn fields(text: &str, ghostty: bool) -> Result<Fields, String> {
    let mut result = Fields::new();
    for (index, line) in text.lines().enumerate() {
        let n = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let split = if ghostty {
            line.split_once('=')
        } else {
            line.split_once(char::is_whitespace)
        };
        let (key, raw) =
            split.ok_or_else(|| format!("line {n}: expected a setting and a value"))?;
        let (key, raw) = if ghostty && key.trim() == "palette" {
            let (slot, raw) = raw
                .split_once('=')
                .ok_or_else(|| format!("line {n}: expected palette = index=colour"))?;
            let slot = slot
                .trim()
                .parse::<u8>()
                .map_err(|_| format!("line {n}: expected a palette index from 0 to 255"))?;
            (format!("color{slot}"), raw)
        } else {
            (key.trim().to_string(), raw)
        };
        let raw = raw.trim();
        if key.is_empty() || raw.is_empty() || key.contains(char::is_whitespace) {
            return Err(format!("line {n}: missing a setting or its value"));
        }
        // the last value wins, as it does in both terminals
        result.insert(key, (n, raw.to_string()));
    }
    Ok(result)
}

fn value<'a>(map: &'a Fields, key: &str) -> Option<&'a str> {
    map.get(key).map(|(_, v)| v.as_str())
}

fn colour(map: &Fields, key: &str) -> Result<Colour, String> {
    map.get(key)
        .map(|(n, v)| hex(v, &format!("line {n}: {key}")))
        .transpose()
}

fn basics(map: &Fields, name: &str, format: Format) -> Result<Scheme, String> {
    let mut s = Scheme::empty(name, format);
    s.foreground = colour(map, "foreground")?;
    s.background = map
        .get("background")
        .map(|(n, v)| opaque(v, &format!("line {n}: background")))
        .transpose()?;
    if s.background.is_none() {
        return Err("missing the background colour".into());
    }
    for (i, slot) in s.ansi.iter_mut().enumerate() {
        *slot = colour(map, &format!("color{i}"))?;
    }
    Ok(s)
}

fn fraction(map: &Fields, key: &str) -> Result<Option<f64>, String> {
    let Some((n, v)) = map.get(key) else {
        return Ok(None);
    };
    v.parse::<f64>()
        .ok()
        .filter(|a| (0.0..=1.0).contains(a))
        .map(Some)
        .ok_or_else(|| format!("line {n}: {key}: expected a number from 0 to 1"))
}

/// [kitty selection](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.selection_foreground)
/// and [cursor](https://sw.kovidgoyal.net/kitty/conf/#opt-kitty.cursor).
pub fn kitty(text: &str, name: &str) -> Result<Scheme, String> {
    let map = fields(text, false)?;
    let mut s = basics(&map, name, Format::Kitty)?;
    if value(&map, "background_image").is_some_and(|v| v != "none") {
        s.surface = Surface::Image;
    } else if let Some(a) = fraction(&map, "background_opacity")?.filter(|a| *a < 1.0) {
        s.surface = Surface::Translucent(a);
    }
    let background = s.background_paint();
    if value(&map, "cursor") == Some("none") {
        // a cursor of none reverses the cell beneath it
        s.cursor = s.foreground;
        s.cursor_text = background;
    } else {
        s.cursor = colour(&map, "cursor")?;
        s.cursor_text = if value(&map, "cursor_text_color") == Some("background") {
            background
        } else {
            colour(&map, "cursor_text_color")?
        };
    }
    let bg_none = value(&map, "selection_background") == Some("none");
    let fg_none = value(&map, "selection_foreground") == Some("none");
    s.selection = if bg_none && fg_none {
        s.foreground
    } else if bg_none {
        s.notes
            .push("selection_background is none. The selection shows the cells beneath it".into());
        None
    } else {
        colour(&map, "selection_background")?
    };
    s.selected = if bg_none && fg_none {
        background
    } else if fg_none {
        s.foreground
    } else {
        colour(&map, "selection_foreground")?
    };
    Ok(s)
}

/// [Ghostty selection](https://ghostty.org/docs/config/reference#selection-foreground)
/// and [cursor](https://ghostty.org/docs/config/reference#cursor-color).
pub fn ghostty(text: &str, name: &str) -> Result<Scheme, String> {
    let map = fields(text, true)?;
    let mut s = basics(&map, name, Format::Ghostty)?;
    if value(&map, "background-image").is_some() {
        s.surface = Surface::Image;
    } else if let Some(a) = fraction(&map, "background-opacity")?.filter(|a| *a < 1.0) {
        s.surface = Surface::Translucent(a);
    }
    let (foreground, background) = (s.foreground, s.background_paint());
    let cell = |key| match value(&map, key) {
        Some("cell-background") => Ok(background),
        Some("cell-foreground") => Ok(foreground),
        _ => colour(&map, key),
    };
    // a translucent cursor is blended over the cell and is composited rather than skipped
    let cursor_alpha = fraction(&map, "cursor-opacity")?.unwrap_or(1.0);
    s.cursor = cell("cursor-color")?.map(|c| Rgba::new(c.rgb, c.alpha * cursor_alpha));
    s.cursor_text = cell("cursor-text")?;
    s.selection = cell("selection-background")?;
    s.selected = cell("selection-foreground")?;
    Ok(s)
}
