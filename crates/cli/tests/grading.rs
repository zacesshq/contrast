use std::path::PathBuf;
use zacess_contrast::{Check, Group, Report, Rules, Status, grade, parse};

fn fixture(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(path)
}

fn reports(path: &str, rules: &Rules) -> Vec<Report> {
    let bytes = std::fs::read(fixture(path)).unwrap();
    parse(path, &bytes, None)
        .unwrap()
        .iter()
        .map(|s| grade(path, s, rules).unwrap())
        .collect()
}

fn report(path: &str, rules: &Rules) -> Report {
    reports(path, rules).remove(0)
}

fn find<'a>(r: &'a Report, pair: &str) -> &'a Check {
    r.checks
        .iter()
        .find(|c| c.pair == pair)
        .unwrap_or_else(|| panic!("{pair} in {}", r.scheme))
}

#[test]
fn every_pair_the_issue_lists_is_measured() {
    let r = report("zacess/alacritty/zacess-dark.toml", &Rules::default());
    for pair in [
        "foreground on background",
        "selected text on selection",
        "cursor text on cursor",
        "cursor on background",
        "black on background",
        "bright white on background",
        "faint red on background",
        "red and green",
    ] {
        find(&r, pair);
    }
    let groups = |g| r.checks.iter().filter(|c| c.group == g).count();
    assert_eq!(groups(Group::Text), 3);
    assert_eq!(groups(Group::Ansi), 16);
    assert_eq!(groups(Group::Dim), 8);
    assert_eq!(groups(Group::NonText), 1);
    assert_eq!(groups(Group::ColourAlone), 6);
    assert_eq!(find(&r, "cursor on background").floor, 3.0);
}

#[test]
fn background_slots_are_advisory_unless_strict() {
    let path = "zacess/kitty/zacess-deep-contrast-dark.conf";
    let r = report(path, &Rules::default());
    let black = find(&r, "black on background");
    assert_eq!(black.status, Status::Advisory);
    assert!(black.value.unwrap() < 1.1);
    assert!(black.note.as_ref().unwrap().contains("--strict-ansi"));
    assert!(!r.failed());
    let strict = Rules {
        strict_ansi: true,
        ..Rules::default()
    };
    let r = report(path, &strict);
    assert_eq!(find(&r, "black on background").status, Status::Fail);
    assert!(r.failed());
}

#[test]
fn white_slots_are_the_background_role_on_light_schemes() {
    let r = report("cases/cursor-opacity.ghostty", &Rules::default());
    // slot 15 is #111111 here. It passes and the exemption is not needed
    assert_eq!(find(&r, "bright white on background").status, Status::Pass);
    assert_eq!(find(&r, "black on background").status, Status::Pass);
}

#[test]
fn level_aaa_raises_only_the_text_floor() {
    let rules = Rules {
        text: 7.0,
        ..Rules::default()
    };
    let r = report("zacess/kitty/zacess-light.conf", &rules);
    let bright_red = find(&r, "bright red on background");
    assert_eq!(bright_red.floor, 7.0);
    assert_eq!(bright_red.status, Status::Fail);
    assert_eq!(find(&r, "cursor on background").floor, 3.0);
    // the same scheme passes at AA
    assert!(!report("zacess/kitty/zacess-light.conf", &Rules::default()).failed());
}

#[test]
fn bright_variants_share_the_text_floor() {
    let r = report("cases/low-contrast.json", &Rules::default());
    let floors: Vec<f64> = r
        .checks
        .iter()
        .filter(|c| c.group == Group::Ansi)
        .map(|c| c.floor)
        .collect();
    assert!(floors.iter().all(|f| *f == 4.5));
    assert_eq!(find(&r, "red on background").status, Status::Fail);
    // 4.28:1 would pass a looser bright floor. This shows the floor is shared
    assert_eq!(find(&r, "bright red on background").status, Status::Fail);
    assert_eq!(find(&r, "bright green on background").status, Status::Pass);
}

#[test]
fn dim_text_is_reported_in_its_own_group() {
    let r = report("cases/low-contrast.json", &Rules::default());
    let dim = find(&r, "dim text on background");
    assert_eq!(dim.group, Group::Dim);
    assert_eq!(dim.status, Status::Fail);
    let relaxed = Rules {
        dim: 1.5,
        ..Rules::default()
    };
    let r = report("cases/low-contrast.json", &relaxed);
    assert_eq!(find(&r, "dim text on background").status, Status::Pass);
}

#[test]
fn configured_dim_slots_move_to_the_dim_floor() {
    let bytes = std::fs::read(fixture("config/zacess-dim-slots.json")).unwrap();
    let mut rules = Rules::from_json(&bytes).unwrap();
    rules.dim = 7.0;
    let r = report("zacess/kitty/zacess-light.conf", &rules);
    let slot = find(&r, "bright red (dim slot) on background");
    assert_eq!(slot.group, Group::Dim);
    assert_eq!(slot.floor, 7.0);
    assert_eq!(slot.status, Status::Fail);
}

#[test]
fn translucent_layers_are_composited_over_the_real_surface() {
    let r = report("cases/rgba-selection.wezterm.toml", &Rules::default());
    let sel = find(&r, "selected text on selection");
    // half of #4fbdff over #121212
    assert_eq!(sel.background.unwrap().hex(), "#316889");
    assert!(sel.value.is_some());
    let r = report("cases/cursor-opacity.ghostty", &Rules::default());
    let cursor = find(&r, "cursor on background");
    assert!(cursor.note.as_ref().unwrap().contains("30% opacity"));
    // 30% of a blue over white is too faint to find
    assert_eq!(cursor.status, Status::Fail);
    let r = report("cases/alpha-selection.itermcolors", &Rules::default());
    let fg = find(&r, "foreground on background");
    assert!(fg.note.as_ref().unwrap().contains("90% opacity"));
    assert_ne!(fg.foreground.unwrap().hex(), "#f5f5f5");
}

#[test]
fn translucent_windows_need_a_wallpaper() {
    let r = report("cases/translucent.kitty.conf", &Rules::default());
    let fg = find(&r, "foreground on background");
    assert_eq!(fg.status, Status::NotChecked);
    assert!(fg.note.as_ref().unwrap().contains("wallpaper"));
    // an opaque selection still hides whatever is behind the window
    assert_eq!(find(&r, "selected text on selection").status, Status::Pass);
    let rules = Rules {
        wallpaper: Some("#ffffff".parse().unwrap()),
        ..Rules::default()
    };
    let r = report("cases/translucent.kitty.conf", &rules);
    let fg = find(&r, "foreground on background");
    assert_eq!(fg.background.unwrap().hex(), "#484848");
    assert_eq!(fg.status, Status::Pass);
}

#[test]
fn missing_colours_are_not_checked_rather_than_guessed() {
    let r = report("zacess/base16/zacess-dark.yaml", &Rules::default());
    let sel = find(&r, "selected text on selection");
    assert_eq!(sel.status, Status::NotChecked);
    assert!(sel.note.as_ref().unwrap().contains("selected text colour"));
    assert!(!r.failed());
}

#[test]
fn colour_alone_is_advisory_and_names_the_deficiency() {
    let r = reports("zacess/windows-terminal/zacess.json", &Rules::default())
        .into_iter()
        .find(|r| r.scheme == "Zacess Warm Light")
        .unwrap();
    let pair = find(&r, "red and green");
    assert_eq!(pair.status, Status::Advisory);
    assert!(pair.note.as_ref().unwrap().contains("deuteranopia"));
    assert!(!r.failed());
}

#[test]
fn ratios_just_below_the_floor_fail() {
    // #777777 on white is 4.478:1, which would round to 4.5
    let bytes = b"foreground #777777\nbackground #ffffff\n";
    let s = parse("t.conf", bytes, None).unwrap();
    let r = grade("t.conf", &s[0], &Rules::default()).unwrap();
    let fg = find(&r, "foreground on background");
    assert_eq!(fg.status, Status::Fail);
    assert_eq!(fg.shown_value(), "4.47:1");
}

#[test]
fn every_generated_theme_passes_at_aa() {
    for path in [
        "zacess/windows-terminal/zacess.json",
        "zacess/kitty/zacess-dark.conf",
    ] {
        for r in reports(path, &Rules::default()) {
            assert!(!r.failed(), "{} failed", r.scheme);
        }
    }
}

#[test]
fn rules_are_validated() {
    for bad in [
        r#"{"text": 0.5}"#,
        r#"{"non_text": 22}"#,
        r#"{"distance": 0}"#,
        r#"{"dim_slots": {"A": [16]}}"#,
        r#"{"unknown": 1}"#,
        r#"{"wallpaper": "black"}"#,
    ] {
        assert!(Rules::from_json(bad.as_bytes()).is_err(), "{bad}");
    }
    let ok = std::fs::read(fixture("config/aaa-with-wallpaper.json")).unwrap();
    let rules = Rules::from_json(&ok).unwrap();
    assert_eq!(rules.text, 7.0);
    assert!(rules.strict_ansi);
}
