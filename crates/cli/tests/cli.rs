use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_zacess-contrast"))
        .args(args)
        .current_dir(root())
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn exit_codes_match_profile() {
    let pass = run(&["tests/fixtures/zacess/kitty/zacess-dark.conf"]);
    assert_eq!(pass.status.code(), Some(0), "{}", text(&pass.stderr));
    let fail = run(&["tests/fixtures/cases/low-contrast.json"]);
    assert_eq!(fail.status.code(), Some(1));
    for args in [
        &[][..],
        &["--format", "xml", "a.conf"],
        &["--json", "--sarif", "a.conf"],
        &["--level"],
        &["--nope", "a.conf"],
        &["--reader", "vscode", "a.conf"],
        &["missing.conf"],
        &[
            "--config",
            "missing.json",
            "tests/fixtures/zacess/kitty/zacess-dark.conf",
        ],
        &["tests/fixtures/invalid/unclosed.toml"],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert!(!out.stderr.is_empty(), "{args:?}");
    }
}

#[test]
fn help_and_version_exit_0() {
    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(text(&help.stdout).contains("Exit status"));
    let version = run(&["-V"]);
    assert_eq!(
        text(&version.stdout).trim(),
        format!("zacess-contrast {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn the_table_uses_words_and_no_escape_codes() {
    let out = run(&[
        "--strict-ansi",
        "tests/fixtures/zacess/ghostty/zacess-deep-contrast-dark",
    ]);
    let table = text(&out.stdout);
    assert!(table.contains("Result: FAIL."));
    assert!(table.contains("FAIL         black on background"));
    assert!(!table.contains('\u{1b}'));
    let brief = text(&run(&["--brief", "tests/fixtures/zacess/kitty/zacess-dark.conf"]).stdout);
    assert!(!brief.contains("pass         foreground"));
}

#[test]
fn json_and_sarif_agree_with_the_exit_code() {
    let args = ["tests/fixtures/cases/low-contrast.json"];
    let json: serde_json::Value =
        serde_json::from_slice(&run(&["--format=json", args[0]]).stdout).unwrap();
    assert_eq!(json["result"], "fail");
    assert_eq!(json["tool"]["version"], env!("CARGO_PKG_VERSION"));
    let sarif: serde_json::Value =
        serde_json::from_slice(&run(&["--sarif", args[0]]).stdout).unwrap();
    let results = sarif["runs"][0]["results"].as_array().unwrap();
    assert!(results.iter().any(|r| r["level"] == "error"));
    let red = results
        .iter()
        .find(|r| r["properties"]["pair"] == "red on background")
        .unwrap();
    assert_eq!(red["ruleId"], "contrast/text");
    assert_eq!(
        red["locations"][0]["physicalLocation"]["region"]["startLine"],
        10
    );
}

#[test]
fn options_override_the_configuration() {
    let out = run(&[
        "--json",
        "--config",
        "tests/fixtures/config/aaa-with-wallpaper.json",
        "--level",
        "aa",
        "--wallpaper=#ffffff",
        "tests/fixtures/cases/translucent.kitty.conf",
    ]);
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["rules"]["text"], 4.5);
    assert_eq!(json["rules"]["wallpaper"], "#ffffff");
    assert_eq!(json["rules"]["strict_ansi"], true);
}
