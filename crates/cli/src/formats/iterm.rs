//! iTerm2 `.itermcolors` property lists, in XML or binary form.
use crate::colour::{Rgb, Rgba, from_display_p3};
use crate::scheme::{Format, Scheme, Surface};
use std::io::Cursor;

pub fn read(bytes: &[u8], name: &str) -> Result<Scheme, String> {
    let value = plist::Value::from_reader(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let dict = value
        .as_dictionary()
        .ok_or("expected a property list dictionary")?;
    let mut notes = Vec::new();
    let mut colour = |key: &str, required: bool| -> Result<Option<Rgba>, String> {
        let Some(value) = dict.get(key) else {
            return if required {
                Err(format!("missing {key}"))
            } else {
                Ok(None)
            };
        };
        let entry = value
            .as_dictionary()
            .ok_or_else(|| format!("{key}: expected a colour dictionary"))?;
        let component = |channel: &str| -> Result<f64, String> {
            entry
                .get(&format!("{channel} Component"))
                .and_then(|c| {
                    c.as_real()
                        .or_else(|| c.as_signed_integer().map(|n| n as f64))
                })
                .filter(|v| (0.0..=1.0).contains(v))
                .ok_or_else(|| format!("{key}: expected a {channel} component from 0 to 1"))
        };
        let (r, g, b) = (component("Red")?, component("Green")?, component("Blue")?);
        let alpha = if entry.contains_key("Alpha Component") {
            component("Alpha")?
        } else {
            1.0
        };
        let space = entry
            .get("Color Space")
            .and_then(plist::Value::as_string)
            .unwrap_or("sRGB");
        let rgb = if space.eq_ignore_ascii_case("srgb") {
            let byte = |v: f64| (v * 255.0).round() as u8;
            Rgb::new(byte(r), byte(g), byte(b))
        } else if space.eq_ignore_ascii_case("p3") {
            from_display_p3(r, g, b)
        } else {
            // calibrated and device colours depend on the display profile of the machine that saved them
            notes.push(format!(
                "{key} uses the {space} colour space. Pairs that use it were not measured"
            ));
            return Ok(None);
        };
        Ok(Some(Rgba::new(rgb, alpha)))
    };
    let mut scheme = Scheme::empty(name, Format::Iterm2);
    for (i, slot) in scheme.ansi.iter_mut().enumerate() {
        *slot = colour(&format!("Ansi {i} Color"), true)?;
    }
    let background = colour("Background Color", true)?;
    scheme.foreground = colour("Foreground Color", true)?;
    scheme.selection = colour("Selection Color", false)?;
    scheme.selected = colour("Selected Text Color", false)?;
    scheme.cursor = colour("Cursor Color", false)?;
    scheme.cursor_text = colour("Cursor Text Color", false)?;
    scheme.dim = colour("Dim Color", false)?;
    scheme.notes = notes;
    scheme.background = background.map(|c| c.rgb);
    let mut opacity = background.map_or(1.0, |c| c.alpha);
    if let Some(t) = dict.get("Transparency").and_then(plist::Value::as_real) {
        opacity *= 1.0 - t.clamp(0.0, 1.0);
    }
    if dict
        .get("Background Image Location")
        .and_then(plist::Value::as_string)
        .is_some_and(|s| !s.is_empty())
    {
        scheme.surface = Surface::Image;
    } else if opacity < 1.0 {
        scheme.surface = Surface::Translucent(opacity);
    }
    Ok(scheme)
}
