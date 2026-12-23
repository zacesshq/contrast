//! Readers for each scheme format. Every reader works on the bytes of one file: none follows an
//! include, loads another theme or runs a command.
mod base16;
mod iterm;
mod lines;
mod tomls;
mod windows;

use crate::colour::{Rgb, Rgba};
use crate::scheme::{Format, Scheme};

/// The largest file any reader accepts.
pub const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_TEXT_BYTES: usize = 1024 * 1024;
const MAX_YAML_BYTES: usize = 256 * 1024;
const MAX_LINE: usize = 4096;

/// Picks a reader from the file name and its first bytes.
pub fn detect(file_name: &str, bytes: &[u8]) -> Format {
    let lower = file_name.to_ascii_lowercase();
    let first = bytes.iter().find(|b| !b.is_ascii_whitespace());
    if lower.ends_with(".itermcolors") {
        Format::Iterm2
    } else if lower.ends_with(".yaml") || lower.ends_with(".yml") {
        Format::Base16
    } else if lower.ends_with(".toml") {
        // a TOML file can open with a [table] header. Its extension wins over the content
        Format::Alacritty
    } else if lower.ends_with(".json") || matches!(first, Some(b'{' | b'[')) {
        Format::WindowsTerminal
    } else if lower.ends_with(".ghostty") || looks_like_ghostty(bytes) {
        Format::Ghostty
    } else if first == Some(&b'<') {
        Format::Iterm2
    } else {
        Format::Kitty
    }
}

// ghostty writes `key = value` while kitty writes `key value`. The first setting tells them apart
fn looks_like_ghostty(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_TEXT_BYTES)]);
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .and_then(|l| l.split_once('='))
        .is_some_and(|(k, _)| !k.trim().is_empty() && !k.trim().contains(char::is_whitespace))
}

/// Reads every scheme in one file. `reader` forces a format instead of detecting one.
pub fn parse(file_name: &str, bytes: &[u8], reader: Option<Format>) -> Result<Vec<Scheme>, String> {
    if bytes.len() > MAX_BYTES {
        return Err("the file is larger than 8 MiB".into());
    }
    let format = reader.unwrap_or_else(|| detect(file_name, bytes));
    let stem = std::path::Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(file_name);
    match format {
        Format::Iterm2 => Ok(vec![iterm::read(bytes, stem)?]),
        Format::WindowsTerminal => windows::read(bytes),
        _ => {
            let limit = if matches!(format, Format::Base16 | Format::Base24) {
                MAX_YAML_BYTES
            } else {
                MAX_TEXT_BYTES
            };
            if bytes.len() > limit {
                return Err(format!(
                    "a {} file can be at most {} KiB",
                    format.label(),
                    limit / 1024
                ));
            }
            let text = std::str::from_utf8(bytes)
                .map_err(|e| format!("invalid UTF-8 at byte {}", e.valid_up_to()))?;
            if let Some(n) = text.lines().position(|l| l.len() > MAX_LINE) {
                return Err(format!("line {}: longer than {MAX_LINE} bytes", n + 1));
            }
            let name = comment_name(text).unwrap_or_else(|| stem.to_owned());
            let scheme = match format {
                Format::Base16 | Format::Base24 => base16::read(text, &name)?,
                Format::Alacritty if reader.is_none() => tomls::read(text, &name)?,
                Format::Alacritty => tomls::read_as(text, &name, false)?,
                Format::Wezterm => tomls::read_as(text, &name, true)?,
                Format::Ghostty => lines::ghostty(text, &name)?,
                _ => lines::kitty(text, &name)?,
            };
            if scheme.foreground.is_none() {
                return Err("missing the foreground colour".into());
            }
            Ok(vec![scheme])
        }
    }
}

/// A name from the comments at the top of a line or TOML based file.
///
/// kitty themes carry `## name: Nord`, while many generators open with a `# Name` line
fn comment_name(text: &str) -> Option<String> {
    let mut lines = text.lines().map(str::trim);
    let first = lines.clone().next()?;
    if let Some(name) = lines
        .by_ref()
        .take_while(|l| l.starts_with('#') || l.is_empty())
        .find_map(|l| l.strip_prefix("## name:"))
    {
        return Some(name.trim().to_owned()).filter(|n| !n.is_empty());
    }
    let name = first.strip_prefix("# ")?.trim();
    let plain = !name.is_empty()
        && name.len() <= 60
        && !name.contains([':', '=', '/'])
        && !name.to_ascii_lowercase().starts_with("generated");
    plain.then(|| name.to_owned())
}

/// Reads `#rrggbb`, `rrggbb`, `0xrrggbb` or `#rrggbbaa`.
pub(crate) fn hex(text: &str, field: &str) -> Result<Rgba, String> {
    let digits = text
        .strip_prefix('#')
        .or_else(|| text.strip_prefix("0x"))
        .unwrap_or(text);
    format!("#{digits}")
        .parse::<Rgba>()
        .map_err(|_| format!("{field}: expected a colour such as #1a2b3c, found {text:?}"))
}

pub(crate) fn opaque(text: &str, field: &str) -> Result<Rgb, String> {
    let colour = hex(text, field)?;
    if colour.is_opaque() {
        Ok(colour.rgb)
    } else {
        Err(format!("{field}: expected an opaque colour"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_by_extension_and_content() {
        assert_eq!(detect("a.itermcolors", b""), Format::Iterm2);
        assert_eq!(detect("a.yml", b""), Format::Base16);
        assert_eq!(detect("settings", b" {"), Format::WindowsTerminal);
        assert_eq!(detect("a.toml", b""), Format::Alacritty);
        assert_eq!(
            detect("zacess-dark", b"# x\nbackground = #000000"),
            Format::Ghostty
        );
        assert_eq!(detect("theme.conf", b"background #000000"), Format::Kitty);
    }

    #[test]
    fn names_come_from_comments() {
        assert_eq!(
            comment_name("# Zacess Dark\n# generated by x\n"),
            Some("Zacess Dark".into())
        );
        assert_eq!(
            comment_name("# vim:ft=kitty\n## name: Nord\n"),
            Some("Nord".into())
        );
        assert_eq!(comment_name("# vim:ft=kitty\nforeground #fff"), None);
        assert_eq!(comment_name("background #000"), None);
    }

    #[test]
    fn hex_accepts_common_spellings() {
        for text in ["#1a2b3c", "1a2b3c", "0x1a2b3c", "#1A2B3C"] {
            assert_eq!(hex(text, "x").unwrap().rgb, Rgb::new(0x1a, 0x2b, 0x3c));
        }
        assert!(!hex("#1a2b3c80", "x").unwrap().is_opaque());
        assert!(hex("red", "x").is_err());
        assert!(opaque("#1a2b3c80", "x").is_err());
    }
}
