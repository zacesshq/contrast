//! Pairs each colour with the surface the terminal really draws it on and measures the pair.
use crate::colour::{Deficiency, Rgb, Rgba, contrast_ratio, floor2, simulated_distances};
use crate::rules::Rules;
use crate::scheme::{ANSI_NAMES, Format, Scheme, Surface};
use serde::Serialize;

/// The families of pairs, which reports keep apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// ordinary text, selected text and the text inside a block cursor
    Text,
    /// the 16 ANSI colours on the background
    Ansi,
    /// dim and faint text, held to its own floor
    Dim,
    /// the cursor itself, which is not text
    NonText,
    /// signal colours that may only differ by hue
    ColourAlone,
}

impl Group {
    pub const ALL: [Group; 5] = [
        Group::Text,
        Group::Ansi,
        Group::Dim,
        Group::NonText,
        Group::ColourAlone,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Group::Text => "Text",
            Group::Ansi => "Terminal colours",
            Group::Dim => "Dim text",
            Group::NonText => "Cursor (non-text)",
            Group::ColourAlone => "Colour alone (simulated colour vision)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Fail,
    /// worth a look by hand and not a failure
    Advisory,
    /// a colour or the surface beneath it is unknown
    NotChecked,
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Pass => "pass",
            Status::Fail => "FAIL",
            Status::Advisory => "advisory",
            Status::NotChecked => "not checked",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    /// the WCAG 2.2 contrast ratio
    Ratio,
    /// the smallest OKLab distance under the three simulations
    OklabDistance,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub group: Group,
    pub pair: String,
    /// the ANSI slot from 0 to 15, for pairs that use one
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slot: Option<u8>,
    /// the colour as drawn, after compositing
    pub foreground: Option<Rgb>,
    /// the surface as drawn, after compositing
    pub background: Option<Rgb>,
    pub measure: Measure,
    pub value: Option<f64>,
    pub floor: f64,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// the colour as the file writes it, used to find its line
    #[serde(skip)]
    pub source: Option<Rgba>,
}

impl Check {
    /// The measured value for people, rounded down so it never overstates the real one.
    pub fn shown_value(&self) -> String {
        match (self.value, self.measure) {
            (None, _) => "-".into(),
            (Some(v), Measure::Ratio) => format!("{:.2}:1", floor2(v)),
            (Some(v), Measure::OklabDistance) => format!("{:.3}", (v * 1000.0).floor() / 1000.0),
        }
    }

    pub fn shown_floor(&self) -> String {
        match self.measure {
            Measure::Ratio => format!("{}:1", self.floor),
            Measure::OklabDistance => format!("{}", self.floor),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub pass: usize,
    pub fail: usize,
    pub advisory: usize,
    pub not_checked: usize,
}

impl Counts {
    pub fn of<'a>(checks: impl IntoIterator<Item = &'a Check>) -> Counts {
        let mut c = Counts::default();
        for check in checks {
            match check.status {
                Status::Pass => c.pass += 1,
                Status::Fail => c.fail += 1,
                Status::Advisory => c.advisory += 1,
                Status::NotChecked => c.not_checked += 1,
            }
        }
        c
    }

    pub fn add(&mut self, other: &Counts) {
        self.pass += other.pass;
        self.fail += other.fail;
        self.advisory += other.advisory;
        self.not_checked += other.not_checked;
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub file: String,
    pub format: Format,
    pub scheme: String,
    pub result: &'static str,
    pub notes: Vec<String>,
    pub counts: Counts,
    pub checks: Vec<Check>,
}

impl Report {
    pub fn failed(&self) -> bool {
        self.counts.fail > 0
    }
}

/// a surface is either a colour or the reason it is unknown
type Ground = Result<Rgb, String>;

struct Grader<'a> {
    rules: &'a Rules,
    checks: Vec<Check>,
}

impl Grader<'_> {
    #[allow(clippy::too_many_arguments)]
    fn ratio(
        &mut self,
        group: Group,
        pair: String,
        slot: Option<u8>,
        fg: Option<Rgba>,
        missing: &str,
        bg: &Ground,
        floor: f64,
        exempt: bool,
    ) {
        let mut notes = Vec::new();
        let (foreground, background, value) = match (fg, bg) {
            (Some(f), Ok(b)) => {
                let drawn = f.over(*b);
                if !f.is_opaque() {
                    notes.push(format!(
                        "{} composited at {:.0}% opacity",
                        f.hex(),
                        f.alpha * 100.0
                    ));
                }
                (Some(drawn), Some(*b), Some(contrast_ratio(drawn, *b)))
            }
            (None, b) => {
                notes.push(format!("the file does not give {missing}"));
                (None, b.as_ref().ok().copied(), None)
            }
            (Some(f), Err(reason)) => {
                notes.push(reason.clone());
                (f.is_opaque().then_some(f.rgb), None, None)
            }
        };
        let status = match value {
            None => Status::NotChecked,
            Some(v) if v >= floor => Status::Pass,
            Some(_) if exempt => {
                notes.push(
                    "this slot is often used as a background. It is advisory. Pass --strict-ansi to require it"
                        .into(),
                );
                Status::Advisory
            }
            Some(_) => Status::Fail,
        };
        self.checks.push(Check {
            group,
            pair,
            slot,
            foreground,
            background,
            measure: Measure::Ratio,
            value,
            floor,
            status,
            note: (!notes.is_empty()).then(|| notes.join("; ")),
            source: fg,
        });
    }
}

/// The surface behind the text: the background, blended with the wallpaper when translucent.
fn terminal_ground(s: &Scheme, rules: &Rules) -> Ground {
    let Some(bg) = s.background else {
        return Err("the file does not give a background".into());
    };
    match s.surface {
        Surface::Opaque => Ok(bg),
        Surface::Image => Err(
            "the window draws a background image. The surface behind the text is unknown".into(),
        ),
        Surface::Translucent(alpha) => match rules.wallpaper {
            Some(wallpaper) => Ok(Rgba::new(bg, alpha).over(wallpaper)),
            None => Err(format!(
                "the window background is {:.0}% opaque; set wallpaper to measure it",
                alpha * 100.0
            )),
        },
    }
}

/// A layer drawn over the terminal surface, such as the selection or a block cursor.
fn layer(paint: Option<Rgba>, under: &Ground, what: &str) -> Ground {
    match (paint, under) {
        (Some(p), Ok(u)) => Ok(p.over(*u)),
        (None, _) => Err(format!("the file does not give {what}")),
        // an opaque layer hides whatever is behind the window and can still be measured
        (Some(p), Err(_)) if p.is_opaque() => Ok(p.rgb),
        (Some(_), Err(reason)) => Err(reason.clone()),
    }
}

// black and bright black are background colours on dark schemes, white and bright white on light ones
fn background_role(slot: usize, ground: &Ground) -> bool {
    ground.as_ref().is_ok_and(|bg| {
        if bg.to_oklab().l < 0.5 {
            matches!(slot, 0 | 8)
        } else {
            matches!(slot, 7 | 15)
        }
    })
}

/// signal pairs that terminals use for meaning: errors and success, links and keywords, warnings and info
const SIGNAL_PAIRS: [(usize, usize); 6] = [(1, 2), (9, 10), (4, 5), (12, 13), (3, 6), (11, 14)];

/// Measures every pair in a scheme against the rules.
pub fn grade(file: &str, s: &Scheme, rules: &Rules) -> Result<Report, String> {
    rules.validate()?;
    let mut g = Grader {
        rules,
        checks: Vec::new(),
    };
    let ground = terminal_ground(s, rules);
    let selection = layer(s.selection, &ground, "a selection background");
    let cursor = layer(s.cursor, &ground, "a cursor colour");
    let text = rules.text;

    g.ratio(
        Group::Text,
        "foreground on background".into(),
        None,
        s.foreground,
        "a foreground",
        &ground,
        text,
        false,
    );
    g.ratio(
        Group::Text,
        "selected text on selection".into(),
        None,
        s.selected,
        "a selected text colour",
        &selection,
        text,
        false,
    );
    g.ratio(
        Group::Text,
        "cursor text on cursor".into(),
        None,
        s.cursor_text,
        "a cursor text colour",
        &cursor,
        text,
        false,
    );

    let dim_slots = rules.dim_slots.get(&s.name);
    for (i, name) in ANSI_NAMES.iter().enumerate() {
        let dim = dim_slots.is_some_and(|slots| slots.contains(&i));
        let exempt = background_role(i, &ground) && !rules.strict_ansi;
        let (group, floor, pair) = if dim {
            (
                Group::Dim,
                g.rules.dim,
                format!("{name} (dim slot) on background"),
            )
        } else {
            (Group::Ansi, text, format!("{name} on background"))
        };
        g.ratio(
            group,
            pair,
            Some(i as u8),
            s.ansi[i],
            &format!("ANSI colour {i}"),
            &ground,
            floor,
            exempt,
        );
    }

    if s.dim.is_some() {
        g.ratio(
            Group::Dim,
            "dim text on background".into(),
            None,
            s.dim,
            "a dim colour",
            &ground,
            rules.dim,
            false,
        );
    }
    if let Some(faint) = s.dim_ansi {
        for (i, colour) in faint.into_iter().enumerate() {
            let exempt = background_role(i, &ground) && !rules.strict_ansi;
            g.ratio(
                Group::Dim,
                format!("faint {} on background", ANSI_NAMES[i]),
                Some(i as u8),
                colour,
                &format!("a faint version of ANSI colour {i}"),
                &ground,
                rules.dim,
                exempt,
            );
        }
    }

    g.ratio(
        Group::NonText,
        "cursor on background".into(),
        None,
        s.cursor,
        "a cursor colour",
        &ground,
        rules.non_text,
        false,
    );
    if s.cursor_border.is_some() {
        g.ratio(
            Group::NonText,
            "cursor border on background".into(),
            None,
            s.cursor_border,
            "a cursor border",
            &ground,
            rules.non_text,
            false,
        );
    }

    // a simulation warns about meaning carried by hue alone and never changes a WCAG result
    for (a, b) in SIGNAL_PAIRS {
        let drawn = |slot: usize| match (s.ansi[slot], &ground) {
            (Some(c), Ok(bg)) => Some(c.over(*bg)),
            (Some(c), Err(_)) if c.is_opaque() => Some(c.rgb),
            _ => None,
        };
        let (fa, fb) = (drawn(a), drawn(b));
        let distances = fa.zip(fb).map(|(x, y)| simulated_distances(x, y));
        let value = distances.map(|d| d.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min));
        let floor = rules.distance;
        let close: Vec<(Deficiency, f64)> = distances
            .map(|d| d.into_iter().filter(|(_, v)| *v < floor).collect())
            .unwrap_or_default();
        let (status, note) = match value {
            None => (
                Status::NotChecked,
                Some("the file does not give both colours".into()),
            ),
            Some(_) if close.is_empty() => (Status::Pass, None),
            Some(_) => (
                Status::Advisory,
                Some(format!(
                    "too close under {}; pair the colour with a word, symbol or style",
                    close
                        .iter()
                        .map(|(d, v)| format!("{d} ({:.3})", (v * 1000.0).floor() / 1000.0))
                        .collect::<Vec<_>>()
                        .join(" and ")
                )),
            ),
        };
        g.checks.push(Check {
            group: Group::ColourAlone,
            pair: format!("{} and {}", ANSI_NAMES[a], ANSI_NAMES[b]),
            slot: Some(a as u8),
            foreground: fa,
            background: fb,
            measure: Measure::OklabDistance,
            value,
            floor,
            status,
            note,
            source: s.ansi[a],
        });
    }

    let counts = Counts::of(&g.checks);
    Ok(Report {
        file: file.to_owned(),
        format: s.format,
        scheme: s.name.clone(),
        result: if counts.fail > 0 { "fail" } else { "pass" },
        notes: s.notes.clone(),
        counts,
        checks: g.checks,
    })
}
