//! A plain text table for people. Every result is a word and nothing depends on colour. The
//! output carries no escape codes. It reads the same in a log, a pipe or a screen reader.
use crate::grade::{Counts, Group, Report, Status};
use std::fmt::Write;

fn counts_sentence(c: &Counts) -> String {
    format!(
        "{} failed, {} advisory, {} passed, {} not checked",
        c.fail, c.advisory, c.pass, c.not_checked
    )
}

/// Writes every report. `brief` leaves out the pairs that pass.
pub fn render(reports: &[Report], brief: bool) -> String {
    let mut out = String::new();
    let mut total = Counts::default();
    for report in reports {
        total.add(&report.counts);
        let _ = writeln!(
            out,
            "{} ({}, {})",
            report.scheme.escape_debug(),
            report.file.escape_debug(),
            report.format.id()
        );
        let _ = writeln!(
            out,
            "Result: {}. {}.",
            if report.failed() { "FAIL" } else { "pass" },
            counts_sentence(&report.counts)
        );
        for note in &report.notes {
            let _ = writeln!(out, "Note: {}", note.escape_debug());
        }
        for group in Group::ALL {
            let rows: Vec<_> = report
                .checks
                .iter()
                .filter(|c| c.group == group && !(brief && c.status == Status::Pass))
                .collect();
            if rows.is_empty() {
                continue;
            }
            let value_head = if group == Group::ColourAlone {
                "Distance"
            } else {
                "Ratio"
            };
            let (first, second) = if group == Group::ColourAlone {
                ("First", "Second")
            } else {
                ("Colour", "Surface")
            };
            let _ = writeln!(out, "\n  {}", group.title());
            let _ = writeln!(
                out,
                "  {:<12} {:<40} {:<8} {:<8} {:>9} {:>7}",
                "Result", "Pair", first, second, value_head, "Floor"
            );
            for c in rows {
                let hex = |v: Option<crate::colour::Rgb>| {
                    v.map(|v| v.hex()).unwrap_or_else(|| "unknown".into())
                };
                let _ = writeln!(
                    out,
                    "  {:<12} {:<40} {:<8} {:<8} {:>9} {:>7}",
                    c.status.word(),
                    c.pair,
                    hex(c.foreground),
                    hex(c.background),
                    c.shown_value(),
                    c.shown_floor()
                );
                if let Some(note) = &c.note {
                    let _ = writeln!(out, "  {:<12} note: {}", "", note.escape_debug());
                }
            }
        }
        out.push('\n');
    }
    if reports.len() > 1 {
        let failed = reports.iter().filter(|r| r.failed()).count();
        let _ = writeln!(
            out,
            "Checked {} schemes: {} failed. All pairs: {}.",
            reports.len(),
            failed,
            counts_sentence(&total)
        );
    }
    out
}
