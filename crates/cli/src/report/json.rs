//! The JSON report, described by `schema/report.schema.json`.
use crate::grade::{Counts, Report};
use crate::rules::Rules;
use serde::Serialize;

pub const SCHEMA_URL: &str =
    "https://raw.githubusercontent.com/zacesshq/contrast/main/schema/report.schema.json";

#[derive(Serialize)]
struct Tool {
    name: &'static str,
    version: &'static str,
}

#[derive(Serialize)]
struct Summary {
    schemes: usize,
    failed: usize,
    checks: Counts,
}

#[derive(Serialize)]
struct Document<'a> {
    #[serde(rename = "$schema")]
    schema: &'static str,
    tool: Tool,
    result: &'static str,
    rules: &'a Rules,
    summary: Summary,
    reports: &'a [Report],
}

pub fn render(reports: &[Report], rules: &Rules) -> Result<String, String> {
    let mut checks = Counts::default();
    for r in reports {
        checks.add(&r.counts);
    }
    let failed = reports.iter().filter(|r| r.failed()).count();
    let doc = Document {
        schema: SCHEMA_URL,
        tool: Tool {
            name: "zacess-contrast",
            version: env!("CARGO_PKG_VERSION"),
        },
        result: if failed > 0 { "fail" } else { "pass" },
        rules,
        summary: Summary {
            schemes: reports.len(),
            failed,
            checks,
        },
        reports,
    };
    serde_json::to_string_pretty(&doc)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
}
