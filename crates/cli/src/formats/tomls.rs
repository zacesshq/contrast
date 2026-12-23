//! Alacritty and WezTerm TOML schemes.
use super::{hex, opaque};
use crate::colour::{Rgb, Rgba};
use crate::scheme::{Format, Scheme, Surface};

type Colour = Option<Rgba>;
const KEYS: [&str; 8] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
];

/// Reads a TOML scheme and decides from its keys whether it is for WezTerm or Alacritty.
pub fn read(text: &str, name: &str) -> Result<Scheme, String> {
    let table = parse(text)?;
    let colors = table.get("colors").ok_or("missing the colors table")?;
    let wezterm = [
        "foreground",
        "background",
        "ansi",
        "brights",
        "cursor_bg",
        "selection_bg",
    ]
    .iter()
    .any(|k| colors.get(k).is_some());
    finish(text, &table, name, wezterm)
}

/// Reads a TOML scheme as the named terminal's format.
pub fn read_as(text: &str, name: &str, wezterm: bool) -> Result<Scheme, String> {
    let table = parse(text)?;
    finish(text, &table, name, wezterm)
}

fn parse(text: &str) -> Result<toml::Value, String> {
    toml::from_str::<toml::Value>(text).map_err(|e| {
        format!(
            "line {}: {}",
            line_of(text, e.span().map_or(0, |s| s.start)),
            e.message()
        )
    })
}

fn finish(text: &str, table: &toml::Value, name: &str, wezterm: bool) -> Result<Scheme, String> {
    let result = if wezterm {
        read_wezterm(table, name)
    } else {
        read_alacritty(table, name)
    };
    result.map_err(|e| locate(text, e))
}

fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// Adds the line number of the key an error names.
///
/// several tables can each hold a `background`. The search follows the table headers
fn locate(text: &str, error: String) -> String {
    let Some((key, _)) = error.split_once(':') else {
        return error;
    };
    if key.contains(' ') {
        return error;
    }
    let path = if key.starts_with("colors") {
        key.to_owned()
    } else {
        format!("colors.{key}")
    };
    let mut section = String::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if let Some(header) = line.strip_prefix('[').and_then(|h| h.split_once(']')) {
            section = header.0.trim().to_owned();
        } else if let Some((field, _)) = line.split_once('=') {
            let field = field.trim();
            let full = if section.is_empty() {
                field.to_owned()
            } else {
                format!("{section}.{field}")
            };
            if full == path {
                return format!("line {}: {error}", i + 1);
            }
        }
    }
    error
}

fn get(table: &toml::Value, path: &str) -> Result<Colour, String> {
    let mut item = table;
    for part in path.split('.') {
        if !item.is_table() {
            return Err(format!("{path}: expected a table"));
        }
        let Some(entry) = item.get(part) else {
            return Ok(None);
        };
        item = entry;
    }
    let text = item
        .as_str()
        .ok_or_else(|| format!("{path}: expected a colour string"))?;
    hex(text, path).map(Some)
}

/// [Alacritty colours](https://alacritty.org/config-alacritty.html#colors).
/// `CellForeground` and `CellBackground` resolve against the default cell.
fn read_alacritty(table: &toml::Value, name: &str) -> Result<Scheme, String> {
    let mut s = Scheme::empty(name, Format::Alacritty);
    let colors = table.get("colors").ok_or("missing the colors table")?;
    s.foreground = get(colors, "primary.foreground")?;
    s.background = get(colors, "primary.background")?
        .map(|c| opaque(&c.hex(), "primary.background"))
        .transpose()?;
    if s.background.is_none() {
        return Err("missing colors.primary.background".into());
    }
    s.dim = get(colors, "primary.dim_foreground")?;
    if let Some(opacity) = table.get("window").and_then(|w| w.get("opacity")) {
        let opacity = opacity
            .as_float()
            .or_else(|| opacity.as_integer().map(|v| v as f64))
            .filter(|v| (0.0..=1.0).contains(v))
            .ok_or("window.opacity: expected a number from 0 to 1")?;
        if opacity < 1.0 {
            s.surface = Surface::Translucent(opacity);
        }
    }
    let (foreground, background) = (s.foreground, s.background_paint());
    let reference = |section: &str, key: &str| -> Result<Colour, String> {
        if let Some(t) = colors.get(section)
            && !t.is_table()
        {
            return Err(format!("{section}: expected a table"));
        }
        match colors
            .get(section)
            .and_then(|t| t.get(key))
            .and_then(|v| v.as_str())
        {
            Some("CellForeground") => Ok(foreground),
            Some("CellBackground") => Ok(background),
            _ => get(colors, &format!("{section}.{key}")),
        }
    };
    s.cursor = reference("cursor", "cursor")?;
    s.cursor_text = reference("cursor", "text")?;
    s.selection = reference("selection", "background")?;
    s.selected = reference("selection", "text")?;
    let mut dim = [None; 8];
    for (i, key) in KEYS.iter().enumerate() {
        s.ansi[i] = get(colors, &format!("normal.{key}"))?;
        s.ansi[i + 8] = get(colors, &format!("bright.{key}"))?;
        dim[i] = get(colors, &format!("dim.{key}"))?;
    }
    if colors.get("dim").is_some() {
        s.dim_ansi = Some(dim);
    }
    Ok(s)
}

/// Reads a WezTerm colour such as `#rrggbb`, `#rrggbbaa` or `rgba(50% 50% 50% 50%)`.
fn wez_colour(colors: &toml::Value, key: &str) -> Result<Colour, String> {
    let Some(value) = colors.get(key) else {
        return Ok(None);
    };
    let text = value
        .as_str()
        .ok_or_else(|| format!("{key}: expected a colour string"))?
        .trim();
    if let Some(inner) = text
        .strip_prefix("rgba(")
        .or_else(|| text.strip_prefix("rgb("))
        .and_then(|t| t.strip_suffix(')'))
    {
        return css_rgb(inner)
            .map(Some)
            .ok_or_else(|| format!("{key}: expected rgba(red green blue alpha), found {text:?}"));
    }
    hex(text, key).map(Some)
}

fn css_rgb(inner: &str) -> Option<Rgba> {
    let parts: Vec<&str> = inner
        .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if !(3..=4).contains(&parts.len()) {
        return None;
    }
    let channel = |p: &str| -> Option<u8> {
        let v = match p.strip_suffix('%') {
            Some(n) => n.parse::<f64>().ok()? * 255.0 / 100.0,
            None => p.parse::<f64>().ok()?,
        };
        (0.0..=255.0).contains(&v).then(|| v.round() as u8)
    };
    let alpha = match parts.get(3) {
        None => 1.0,
        Some(p) => match p.strip_suffix('%') {
            Some(n) => n.parse::<f64>().ok()? / 100.0,
            None => p.parse::<f64>().ok()?,
        },
    };
    if !(0.0..=1.0).contains(&alpha) {
        return None;
    }
    Some(Rgba::new(
        Rgb::new(channel(parts[0])?, channel(parts[1])?, channel(parts[2])?),
        alpha,
    ))
}

/// [WezTerm colour fields](https://wezterm.org/config/appearance.html#defining-your-own-colors)
/// and [forced reversal](https://wezterm.org/config/lua/config/force_reverse_video_cursor.html).
fn read_wezterm(table: &toml::Value, name: &str) -> Result<Scheme, String> {
    let colors = table.get("colors").ok_or("missing the colors table")?;
    let name = table
        .get("metadata")
        .and_then(|m| m.get("name"))
        .and_then(|n| n.as_str())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or(name);
    let mut s = Scheme::empty(name, Format::Wezterm);
    s.foreground = wez_colour(colors, "foreground")?;
    s.background = wez_colour(colors, "background")?
        .map(|c| opaque(&c.hex(), "background"))
        .transpose()?;
    if s.background.is_none() {
        return Err("missing colors.background".into());
    }
    s.selection = if colors.get("selection_bg").and_then(|v| v.as_str()) == Some("none") {
        s.notes
            .push("selection_bg is none. The selection shows the cells beneath it".into());
        None
    } else {
        wez_colour(colors, "selection_bg")?
    };
    s.selected = if colors.get("selection_fg").and_then(|v| v.as_str()) == Some("none") {
        s.foreground
    } else {
        wez_colour(colors, "selection_fg")?
    };
    if table
        .get("force_reverse_video_cursor")
        .and_then(|t| t.as_bool())
        == Some(true)
    {
        s.cursor = s.foreground;
        s.cursor_text = s.background_paint();
        s.cursor_border = s.foreground;
    } else {
        s.cursor = wez_colour(colors, "cursor_bg")?;
        s.cursor_text = wez_colour(colors, "cursor_fg")?;
        s.cursor_border = wez_colour(colors, "cursor_border")?;
    }
    for (key, start) in [("ansi", 0), ("brights", 8)] {
        let Some(array) = colors.get(key) else {
            continue;
        };
        let list = array
            .as_array()
            .filter(|a| a.len() == 8)
            .ok_or_else(|| format!("{key}: expected eight colours"))?;
        for (i, v) in list.iter().enumerate() {
            let text = v
                .as_str()
                .ok_or_else(|| format!("{key}: expected colour {} to be a string", i + 1))?;
            s.ansi[i + start] = Some(hex(text, key)?);
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_rgba_accepts_percent_and_numbers() {
        let c = css_rgb("50% 50% 50% 50%").unwrap();
        assert_eq!(c.rgb, Rgb::new(128, 128, 128));
        assert!((c.alpha - 0.5).abs() < 1e-9);
        let c = css_rgb("255, 0, 0, 0.25").unwrap();
        assert_eq!(c.rgb, Rgb::new(255, 0, 0));
        assert!(css_rgb("1 2").is_none());
        assert!(css_rgb("300 0 0").is_none());
        assert!(css_rgb("0 0 0 2").is_none());
    }
}
