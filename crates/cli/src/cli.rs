//! The command line, kept free of the file system so the native binary and the WebAssembly
//! build share it. The caller supplies a function that reads a file.
use crate::formats::{self, MAX_BYTES};
use crate::grade::{Report, grade};
use crate::report::{json, sarif, table};
use crate::rules::{Level, Rules};
use crate::scheme::Format;
use std::collections::BTreeMap;

/// Exit 0 when every required pair passes.
pub const EXIT_PASS: u8 = 0;
/// Exit 1 when at least one required pair fails.
pub const EXIT_FINDINGS: u8 = 1;
/// Exit 2 when the command, a file or the configuration cannot be read.
pub const EXIT_ERROR: u8 = 2;

pub const USAGE: &str = "\
Check the colour contrast of terminal themes.

Usage: zacess-contrast [OPTIONS] FILE...

Options:
  --format FORMAT     table (the default), json or sarif
  --json              the same as --format json
  --sarif             the same as --format sarif
  --level LEVEL       aa holds text to 4.5:1 (the default), aaa holds it to 7:1
  --config FILE       read floors and other rules from a JSON file
  --strict-ansi       hold black and white slots used as backgrounds to the text floor
  --wallpaper COLOUR  the colour behind a translucent window, such as #000000
  --reader NAME       read every file as one format instead of detecting it
  --brief             leave passing pairs out of the table
  -h, --help          show this help
  -V, --version       show the version

Readers: windows-terminal, iterm2, alacritty, kitty, ghostty, wezterm, base16, base24

Exit status: 0 when every required pair passes, 1 when a pair fails and 2 when
the command, a file or the configuration cannot be read.
";

/// What a run prints and how it exits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub code: u8,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn error(message: impl Into<String>) -> Outcome {
        let mut stderr = message.into();
        if !stderr.ends_with('\n') {
            stderr.push('\n');
        }
        Outcome {
            code: EXIT_ERROR,
            stdout: String::new(),
            stderr,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Output {
    Table,
    Json,
    Sarif,
}

/// Reads up to `limit` bytes of a file or says why it cannot.
pub type ReadFile<'a> = &'a dyn Fn(&str, usize) -> Result<Vec<u8>, String>;

fn usage_error(message: &str) -> Outcome {
    Outcome::error(format!(
        "{message}\nRun zacess-contrast --help to see the options."
    ))
}

fn load(read: ReadFile, path: &str) -> Result<Vec<u8>, String> {
    let bytes = read(path, MAX_BYTES + 1).map_err(|e| format!("{path}: {e}"))?;
    if bytes.len() > MAX_BYTES {
        return Err(format!("{path}: the file is larger than 8 MiB"));
    }
    Ok(bytes)
}

struct Options {
    output: Output,
    level: Option<Level>,
    config: Option<String>,
    strict: bool,
    wallpaper: Option<crate::colour::Rgb>,
    reader: Option<Format>,
    brief: bool,
    files: Vec<String>,
}

fn parse_args(args: &[String]) -> Result<Options, Outcome> {
    let mut o = Options {
        output: Output::Table,
        level: None,
        config: None,
        strict: false,
        wallpaper: None,
        reader: None,
        brief: false,
        files: Vec::new(),
    };
    let mut chosen: Option<Output> = None;
    let mut choose = |new: Output| match chosen {
        Some(old) if old != new => Err(usage_error("Choose one report format.")),
        _ => {
            chosen = Some(new);
            Ok(())
        }
    };
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_owned())),
            _ => (arg.as_str(), None),
        };
        let mut value = |name: &str| -> Result<String, Outcome> {
            match inline.clone() {
                Some(v) => Ok(v),
                None => iter
                    .next()
                    .cloned()
                    .ok_or_else(|| usage_error(&format!("{name} needs a value."))),
            }
        };
        match flag {
            "-h" | "--help" => {
                return Err(Outcome {
                    code: EXIT_PASS,
                    stdout: USAGE.into(),
                    stderr: String::new(),
                });
            }
            "-V" | "--version" => {
                return Err(Outcome {
                    code: EXIT_PASS,
                    stdout: format!("zacess-contrast {}\n", env!("CARGO_PKG_VERSION")),
                    stderr: String::new(),
                });
            }
            "--json" => choose(Output::Json)?,
            "--sarif" => choose(Output::Sarif)?,
            "--format" => {
                let kind = match value("--format")?.as_str() {
                    "table" => Output::Table,
                    "json" => Output::Json,
                    "sarif" => Output::Sarif,
                    other => {
                        return Err(usage_error(&format!(
                            "--format takes table, json or sarif, not {other:?}."
                        )));
                    }
                };
                choose(kind)?;
            }
            "--level" => {
                o.level = Some(match value("--level")?.to_ascii_lowercase().as_str() {
                    "aa" => Level::Aa,
                    "aaa" => Level::Aaa,
                    other => {
                        return Err(usage_error(&format!(
                            "--level takes aa or aaa, not {other:?}."
                        )));
                    }
                })
            }
            "--config" => o.config = Some(value("--config")?),
            "--strict-ansi" => o.strict = true,
            "--brief" => o.brief = true,
            "--wallpaper" => {
                let text = value("--wallpaper")?;
                o.wallpaper = Some(text.parse().map_err(|_| {
                    usage_error(&format!(
                        "--wallpaper takes a colour such as #000000, not {text:?}."
                    ))
                })?);
            }
            "--reader" => {
                let name = value("--reader")?;
                o.reader =
                    Some(Format::from_id(&name).ok_or_else(|| {
                        usage_error(&format!("There is no reader called {name:?}."))
                    })?);
            }
            "--" => o.files.extend(iter.by_ref().cloned()),
            _ if flag.starts_with('-') && flag.len() > 1 => {
                return Err(usage_error(&format!("Unknown option {flag:?}.")));
            }
            _ => o.files.push(arg.clone()),
        }
    }
    if o.files.is_empty() {
        return Err(usage_error("Name at least one scheme file."));
    }
    o.output = chosen.unwrap_or(Output::Table);
    Ok(o)
}

/// Runs the command with its arguments, without the program name.
pub fn run(args: &[String], read: ReadFile) -> Outcome {
    let Options {
        output,
        level,
        config,
        strict,
        wallpaper,
        reader,
        brief,
        files,
    } = match parse_args(args) {
        Ok(o) => o,
        Err(outcome) => return outcome,
    };

    let mut rules = match &config {
        None => Rules::default(),
        Some(path) => match load(read, path)
            .and_then(|b| Rules::from_json(&b).map_err(|e| format!("{path}: {e}")))
        {
            Ok(rules) => rules,
            Err(e) => return Outcome::error(e),
        },
    };
    if let Some(level) = level {
        rules.text = level.text_floor();
    }
    rules.strict_ansi |= strict;
    if wallpaper.is_some() {
        rules.wallpaper = wallpaper;
    }

    let mut reports: Vec<Report> = Vec::new();
    let mut texts = BTreeMap::new();
    for file in &files {
        let bytes = match load(read, file) {
            Ok(b) => b,
            Err(e) => return Outcome::error(e),
        };
        let schemes = match formats::parse(file, &bytes, reader) {
            Ok(s) => s,
            Err(e) => return Outcome::error(format!("{file}: {e}")),
        };
        for scheme in &schemes {
            match grade(file, scheme, &rules) {
                Ok(r) => reports.push(r),
                Err(e) => return Outcome::error(e),
            }
        }
        if let Ok(text) = String::from_utf8(bytes) {
            texts.insert(file.clone(), text);
        }
    }

    let stdout = match output {
        Output::Table => Ok(table::render(&reports, brief)),
        Output::Json => json::render(&reports, &rules),
        Output::Sarif => sarif::render(&reports, &texts),
    };
    match stdout {
        Ok(stdout) => Outcome {
            code: if reports.iter().any(Report::failed) {
                EXIT_FINDINGS
            } else {
                EXIT_PASS
            },
            stdout,
            stderr: String::new(),
        },
        Err(e) => Outcome::error(e),
    }
}
