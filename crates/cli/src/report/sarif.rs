//! SARIF 2.1.0 for GitHub code scanning and other tools that read static analysis results.
use crate::grade::{Check, Group, Measure, Report, Status};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const SCHEMA_URL: &str =
    "https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json";
const HELP: &str = "https://github.com/zacesshq/contrast#what-we-check";

struct Rule {
    id: &'static str,
    name: &'static str,
    level: &'static str,
    short: &'static str,
    full: &'static str,
}

const RULES: [Rule; 6] = [
    Rule {
        id: "contrast/text",
        name: "TextContrast",
        level: "error",
        short: "Text falls below its contrast floor",
        full: "Ordinary text, selected text, cursor text or one of the 16 ANSI colours has a WCAG 2.2 contrast ratio below the text floor on the surface the terminal draws it on.",
    },
    Rule {
        id: "contrast/dim",
        name: "DimTextContrast",
        level: "error",
        short: "Dim text falls below its contrast floor",
        full: "A dim or faint text colour has a WCAG 2.2 contrast ratio below the dim floor on the terminal background.",
    },
    Rule {
        id: "contrast/non-text",
        name: "CursorContrast",
        level: "error",
        short: "The cursor falls below the non-text floor",
        full: "The cursor or its border has a WCAG 2.2 contrast ratio below the non-text floor against the terminal background. It can be hard to find.",
    },
    Rule {
        id: "contrast/background-slot",
        name: "BackgroundSlotContrast",
        level: "warning",
        short: "A black or white slot falls below the text floor",
        full: "Black and bright black on a dark scheme or white and bright white on a light one fall below the text floor. Programs often use these slots as backgrounds. This is advisory unless strict ANSI checking is on.",
    },
    Rule {
        id: "contrast/colour-alone",
        name: "ColourAlone",
        level: "warning",
        short: "Two signal colours may look the same to some readers",
        full: "Two ANSI colours that programs use to carry meaning sit closer than the distance floor in OKLab under simulated protanopia, deuteranopia or tritanopia. Pair the colour with a word, symbol or style.",
    },
    Rule {
        id: "contrast/not-checked",
        name: "NotChecked",
        level: "note",
        short: "A pair could not be measured",
        full: "A colour is missing or the surface behind it is translucent or an image. The pair could not be measured.",
    },
];

fn rule_for(c: &Check) -> Option<usize> {
    let id = match (c.status, c.group) {
        (Status::Pass, _) => return None,
        (Status::NotChecked, _) => "contrast/not-checked",
        (_, Group::ColourAlone) => "contrast/colour-alone",
        (Status::Advisory, _) => "contrast/background-slot",
        (_, Group::Dim) => "contrast/dim",
        (_, Group::NonText) => "contrast/non-text",
        _ => "contrast/text",
    };
    RULES.iter().position(|r| r.id == id)
}

/// Percent-encodes a path as a relative URI reference.
fn uri(path: &str) -> String {
    let path = path.replace('\\', "/");
    path.trim_start_matches("./")
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The line where a scheme first writes a colour, searching from the line that names the scheme.
///
/// the search is by the colour's hex digits. It points at the first place that colour
/// appears, which is the setting itself unless the scheme reuses the colour
pub fn locate(text: &str, scheme: &str, hex: &str) -> Option<usize> {
    let digits = hex.trim_start_matches('#').to_ascii_lowercase();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.iter().position(|l| l.contains(scheme)).unwrap_or(0);
    lines
        .iter()
        .enumerate()
        .skip(start)
        .find(|(_, l)| l.to_ascii_lowercase().contains(&digits))
        .map(|(i, _)| i + 1)
}

// a stable identity for a finding that lets code scanning follow it across runs
fn fingerprint(parts: &[&str]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in parts.join("\u{1f}").bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn message(report: &Report, c: &Check) -> String {
    let colours = match (c.foreground, c.background) {
        (Some(f), Some(b)) => format!(" ({} and {})", f.hex(), b.hex()),
        _ => String::new(),
    };
    let note = c
        .note
        .as_ref()
        .map(|n| format!(" {n}."))
        .unwrap_or_default();
    match (c.status, c.measure) {
        (Status::NotChecked, _) => format!("{}: {} was not checked.{note}", report.scheme, c.pair),
        (_, Measure::OklabDistance) => format!(
            "{}: {} are {} apart at the closest, below the {} floor{colours}.{note}",
            report.scheme,
            c.pair,
            c.shown_value(),
            c.shown_floor()
        ),
        _ => format!(
            "{}: {} measures {}, below the {} floor{colours}.{note}",
            report.scheme,
            c.pair,
            c.shown_value(),
            c.shown_floor()
        ),
    }
}

/// Builds the log. `texts` maps a file to its text. Findings can then point at a line.
pub fn render(reports: &[Report], texts: &BTreeMap<String, String>) -> Result<String, String> {
    let mut results = Vec::new();
    for report in reports {
        for c in &report.checks {
            let Some(index) = rule_for(c) else {
                continue;
            };
            let rule = &RULES[index];
            let mut physical = json!({"artifactLocation": {"uri": uri(&report.file)}});
            if let Some(line) = c
                .source
                .zip(texts.get(&report.file))
                .and_then(|(colour, text)| locate(text, &report.scheme, &colour.rgb.hex()))
            {
                physical["region"] = json!({"startLine": line});
            }
            results.push(json!({
                "ruleId": rule.id,
                "ruleIndex": index,
                "level": rule.level,
                "message": {"text": message(report, c)},
                "locations": [{
                    "physicalLocation": physical,
                    "logicalLocations": [{"name": report.scheme, "kind": "object"}],
                }],
                "partialFingerprints": {
                    "zacessContrast/v1": fingerprint(&[&report.file, &report.scheme, &c.pair]),
                },
                "properties": {
                    "scheme": report.scheme,
                    "format": report.format.id(),
                    "pair": c.pair,
                    "group": c.group,
                    "status": c.status,
                    "measure": c.measure,
                    "value": c.value,
                    "floor": c.floor,
                    "foreground": c.foreground.map(|v| v.hex()),
                    "background": c.background.map(|v| v.hex()),
                },
            }));
        }
    }
    let rules: Vec<Value> = RULES
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "name": r.name,
                "shortDescription": {"text": r.short},
                "fullDescription": {"text": r.full},
                "helpUri": HELP,
                "defaultConfiguration": {"level": r.level},
                "properties": {"tags": ["accessibility", "contrast"]},
            })
        })
        .collect();
    let log = json!({
        "$schema": SCHEMA_URL,
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {
                "name": "zacess-contrast",
                "version": env!("CARGO_PKG_VERSION"),
                "semanticVersion": env!("CARGO_PKG_VERSION"),
                "informationUri": "https://github.com/zacesshq/contrast",
                "rules": rules,
            }},
            "invocations": [{"executionSuccessful": true}],
            "results": results,
        }],
    });
    serde_json::to_string_pretty(&log)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uris_are_encoded() {
        assert_eq!(uri("./a b/c.toml"), "a%20b/c.toml");
        assert_eq!(uri("dir\\x#y.json"), "dir/x%23y.json");
    }

    #[test]
    fn locate_starts_at_the_scheme() {
        let text = "{\n\"name\": \"A\",\n\"red\": \"#ff0000\"\n},{\n\"name\": \"B\",\n\"red\": \"#FF0000\"\n}";
        assert_eq!(locate(text, "A", "#ff0000"), Some(3));
        assert_eq!(locate(text, "B", "#ff0000"), Some(6));
        assert_eq!(locate(text, "C", "#00ff00"), None);
    }

    #[test]
    fn fingerprints_are_stable() {
        assert_eq!(fingerprint(&["a", "b"]), fingerprint(&["a", "b"]));
        assert_ne!(fingerprint(&["a", "b"]), fingerprint(&["ab", ""]));
    }
}
