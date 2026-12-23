//! [Base16](https://github.com/tinted-theming/home/blob/main/styling.md) and
//! [Base24](https://github.com/tinted-theming/base24/blob/main/styling.md) YAML palettes.
//!
//! these are palette roles rather than terminal settings. The text drawn on the selection
//! and inside the cursor stays unknown
use super::hex;
use crate::scheme::{Format, Scheme};
use std::collections::BTreeMap;

type Fields = BTreeMap<String, (usize, String)>;
const MAX_EVENTS: usize = 256;

pub fn read(text: &str, name: &str) -> Result<Scheme, String> {
    use saphyr_parser::{Event, Parser};
    let mut map = Fields::new();
    let mut pending: Option<String> = None;
    let mut depth = 0;
    let mut started = false;
    let mut nested = false;
    for (count, item) in Parser::new_from_str(text).enumerate() {
        let (event, span) = item.map_err(|e| format!("line {}: {e}", e.marker().line()))?;
        let n = span.start.line();
        if count >= MAX_EVENTS {
            return Err(format!("line {n}: more than {MAX_EVENTS} YAML events"));
        }
        match event {
            Event::StreamStart | Event::StreamEnd | Event::DocumentEnd => {}
            Event::DocumentStart(_) if !started => started = true,
            Event::MappingStart(0, None) if depth == 0 => depth = 1,
            Event::MappingStart(0, None)
                if depth == 1 && pending.as_deref() == Some("palette") && !nested =>
            {
                pending = None;
                nested = true;
                depth = 2;
            }
            Event::MappingEnd if depth > 0 && pending.is_none() => depth -= 1,
            Event::Scalar(value, _, 0, None) if depth > 0 => {
                if let Some(key) = pending.take() {
                    if key.starts_with("base")
                        && (key.len() != 6 || !key[4..].bytes().all(|b| b.is_ascii_hexdigit()))
                    {
                        return Err(format!("line {n}: {key} is not a base colour key"));
                    }
                    if map.contains_key(&key) {
                        return Err(format!("line {n}: {key} appears twice"));
                    }
                    if key == "palette" {
                        return Err(format!("line {n}: expected palette to hold a mapping"));
                    }
                    map.insert(key, (n, value.into_owned()));
                } else {
                    let key = value.to_ascii_lowercase();
                    if key.is_empty() || (depth == 2 && !key.starts_with("base")) {
                        return Err(format!("line {n}: expected a base colour key"));
                    }
                    pending = Some(key);
                }
            }
            Event::Alias(_) => return Err(format!("line {n}: YAML aliases are not allowed")),
            _ => {
                return Err(format!(
                    "line {n}: use one mapping and at most one nested palette, without anchors, sequences, tags or aliases"
                ));
            }
        }
    }
    let value = |key: &str| map.get(key).map(|(_, v)| v.as_str());
    let extended = match value("system") {
        Some("base24") => true,
        Some("base16") => false,
        None => map.keys().any(|k| k.starts_with("base1")),
        Some(_) => {
            return Err(format!(
                "line {}: expected system to be base16 or base24",
                map["system"].0
            ));
        }
    };
    let count = if extended { 24 } else { 16 };
    let mut slots = [None; 24];
    for (index, slot) in slots.iter_mut().take(count).enumerate() {
        let key = format!("base{index:02x}");
        let (n, raw) = map
            .get(&key)
            .ok_or_else(|| format!("missing the {key} colour"))?;
        *slot = Some(hex(raw, &format!("line {n}: {key}"))?);
    }
    for (key, (n, _)) in &map {
        if let Some(suffix) = key.strip_prefix("base")
            && usize::from_str_radix(suffix, 16).is_ok_and(|index| index >= count)
        {
            return Err(format!(
                "line {n}: {key} is outside a {count} colour palette"
            ));
        }
    }
    let format = if extended {
        Format::Base24
    } else {
        Format::Base16
    };
    let mut scheme = Scheme::empty(
        value("name")
            .or_else(|| value("scheme"))
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(name),
        format,
    );
    scheme.background = slots[0].map(|c| c.rgb);
    scheme.foreground = slots[5];
    scheme.selection = slots[2];
    scheme.cursor = slots[5];
    // Base16 repeats the six accents in the bright slots, while Base24 has its own
    let bright = if extended {
        [18, 20, 19, 22, 23, 21]
    } else {
        [8, 11, 10, 13, 14, 12]
    };
    for (index, slot) in [0, 8, 11, 10, 13, 14, 12, 5, 3]
        .into_iter()
        .chain(bright)
        .chain([7])
        .enumerate()
    {
        scheme.ansi[index] = slots[slot];
    }
    Ok(scheme)
}
