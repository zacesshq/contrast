use std::path::PathBuf;
use zacess_contrast::colour::{Rgb, Rgba};
use zacess_contrast::{Format, Scheme, Surface, parse};

fn fixture(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(path)
}

fn read(path: &str) -> Vec<Scheme> {
    let file = fixture(path);
    let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{path}: {e}"));
    parse(file.to_str().unwrap(), &bytes, None).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn one(path: &str) -> Scheme {
    let mut list = read(path);
    assert_eq!(list.len(), 1, "{path}");
    list.remove(0)
}

fn rgb(hex: &str) -> Rgb {
    hex.parse().unwrap()
}

fn solid(hex: &str) -> Option<Rgba> {
    Some(Rgba::opaque(rgb(hex)))
}

const THEMES: [(&str, &str); 10] = [
    ("Zacess Cream", "zacess-cream"),
    ("Zacess Dark", "zacess-dark"),
    ("Zacess Deep Contrast Dark", "zacess-deep-contrast-dark"),
    ("Zacess Deep Contrast Light", "zacess-deep-contrast-light"),
    ("Zacess High Contrast Dark", "zacess-high-contrast-dark"),
    ("Zacess High Contrast Light", "zacess-high-contrast-light"),
    ("Zacess Light", "zacess-light"),
    ("Zacess Warm Dark", "zacess-warm-dark"),
    ("Zacess Warm Light", "zacess-warm-light"),
    ("Zacess Yellow on Black", "zacess-yellow-on-black"),
];

#[test]
fn every_generated_theme_reads_the_same_in_every_format() {
    let windows = read("zacess/windows-terminal/zacess.json");
    assert_eq!(windows.len(), 10);
    for (name, id) in THEMES {
        let wt = windows.iter().find(|s| s.name == name).expect(name);
        let others = [
            one(&format!("zacess/iterm2/{name}.itermcolors")),
            one(&format!("zacess/alacritty/{id}.toml")),
            one(&format!("zacess/kitty/{id}.conf")),
            one(&format!("zacess/ghostty/{id}")),
            one(&format!("zacess/wezterm/{name}.toml")),
        ];
        let formats: Vec<Format> = others.iter().map(|s| s.format).collect();
        assert_eq!(
            formats,
            [
                Format::Iterm2,
                Format::Alacritty,
                Format::Kitty,
                Format::Ghostty,
                Format::Wezterm
            ]
        );
        for s in &others {
            assert_eq!(s.name, name, "{:?}", s.format);
            assert_eq!(s.background, wt.background, "{name} {:?}", s.format);
            assert_eq!(s.foreground, wt.foreground, "{name} {:?}", s.format);
            assert_eq!(s.ansi, wt.ansi, "{name} {:?}", s.format);
            assert_eq!(s.cursor, wt.cursor, "{name} {:?}", s.format);
            assert_eq!(s.selection, wt.selection, "{name} {:?}", s.format);
            assert_eq!(s.surface, Surface::Opaque);
            assert!(s.notes.is_empty(), "{:?}", s.notes);
        }
    }
}

#[test]
fn windows_terminal_follows_the_renderer_for_selection_and_cursor_text() {
    let dark = read("zacess/windows-terminal/zacess.json")
        .into_iter()
        .find(|s| s.name == "Zacess Dark")
        .unwrap();
    // #4fbdff is light. The renderer draws black text on it
    assert_eq!(dark.selected, Some(Rgba::opaque(Rgb::BLACK)));
    assert_eq!(dark.cursor_text, dark.background_paint());
}

#[test]
fn base16_and_base24_map_the_palette_roles() {
    let b16 = one("zacess/base16/zacess-dark.yaml");
    let b24 = one("zacess/base24/zacess-dark.yaml");
    assert_eq!(b16.format, Format::Base16);
    assert_eq!(b24.format, Format::Base24);
    assert_eq!(b16.name, "Zacess Dark");
    assert_eq!(b24.background, Some(rgb("#121212")));
    assert_eq!(b24.foreground, solid("#f5f5f5"));
    assert_eq!(b24.ansi[9], solid("#ffd5ce"));
    // base16 repeats the accent in the bright slot
    assert_eq!(b16.ansi[9], b16.ansi[1]);
    assert_eq!(b24.selected, None);
    assert_eq!(b24.cursor_text, None);
}

#[test]
fn other_schemes_read_alike_across_formats() {
    for name in ["nord", "tomorrow"] {
        let schemes = [
            one(&format!("other/{name}.alacritty.toml")),
            one(&format!("other/{name}.kitty.conf")),
            one(&format!("other/{name}.ghostty")),
            one(&format!("other/{name}.wezterm.toml")),
        ];
        for s in &schemes[1..] {
            assert_eq!(s.background, schemes[0].background, "{name} {:?}", s.format);
            assert_eq!(s.foreground, schemes[0].foreground, "{name} {:?}", s.format);
            assert_eq!(s.ansi, schemes[0].ansi, "{name} {:?}", s.format);
        }
        let b24 = one(&format!("other/{name}.base24.yaml"));
        assert_eq!(b24.background, schemes[0].background, "{name}");
    }
}

#[test]
fn binary_property_lists_read_like_xml() {
    let xml = one("zacess/iterm2/Zacess Dark.itermcolors");
    let binary = one("cases/binary.itermcolors");
    assert_eq!(xml.ansi, binary.ansi);
    assert_eq!(xml.background, binary.background);
}

#[test]
fn alpha_is_kept_for_compositing() {
    let s = one("cases/alpha-selection.itermcolors");
    assert!((s.selection.unwrap().alpha - 0.5).abs() < 1e-9);
    assert!((s.foreground.unwrap().alpha - 0.9).abs() < 1e-9);
    let w = one("cases/rgba-selection.wezterm.toml");
    assert_eq!(w.name, "Translucent Selection Test");
    let selection = w.selection.unwrap();
    assert_eq!(selection.rgb, Rgb::new(79, 189, 255));
    assert!((selection.alpha - 0.5).abs() < 1e-9);
    let g = one("cases/cursor-opacity.ghostty");
    assert!((g.cursor.unwrap().alpha - 0.3).abs() < 1e-9);
    assert_eq!(g.selection, g.foreground);
    assert_eq!(g.selected, g.background_paint());
}

#[test]
fn translucent_windows_are_recorded() {
    let k = one("cases/translucent.kitty.conf");
    assert_eq!(k.name, "Translucent Test");
    assert_eq!(k.surface, Surface::Translucent(0.8));
    assert_eq!(k.cursor_text, k.background_paint());
}

#[test]
fn display_p3_is_converted_and_calibrated_colours_are_noted() {
    let s = one("cases/display-p3.itermcolors");
    assert_eq!(s.ansi[3], None);
    assert_eq!(s.notes.len(), 1);
    assert!(s.notes[0].contains("Ansi 3 Color"), "{:?}", s.notes);
    let srgb = one("zacess/iterm2/Zacess Dark.itermcolors");
    // the same numbers mean a more saturated colour in P3. The red moves
    assert_ne!(s.ansi[1], srgb.ansi[1]);
    assert_eq!(s.background, srgb.background.map(|_| s.background.unwrap()));
}

#[test]
fn alacritty_resolves_cell_references_and_dim_colours() {
    let s = one("cases/dim.alacritty.toml");
    assert_eq!(s.name, "Dim Test");
    assert_eq!(s.cursor, s.foreground);
    assert_eq!(s.cursor_text, s.background_paint());
    assert_eq!(s.selected, s.foreground);
    assert_eq!(s.dim, solid("#707070"));
    assert_eq!(s.dim_ansi.unwrap()[1], solid("#803030"));
}

#[test]
fn a_forced_reader_overrides_detection() {
    let bytes = std::fs::read(fixture("zacess/ghostty/zacess-dark")).unwrap();
    let s = parse("anything.txt", &bytes, Some(Format::Ghostty)).unwrap();
    assert_eq!(s[0].format, Format::Ghostty);
    assert!(parse("anything.txt", &bytes, Some(Format::Kitty)).is_err());
}

#[test]
fn malformed_files_name_the_problem() {
    let cases = [
        ("invalid/unclosed.toml", "line 1"),
        ("invalid/alias.yaml", "line"),
        ("invalid/missing-background.conf", "background"),
        ("invalid/named-colour.ghostty", "line 2: foreground"),
        ("invalid/not-a-plist.itermcolors", ""),
        ("invalid/empty-schemes.json", "schemes"),
    ];
    for (path, expected) in cases {
        let file = fixture(path);
        let bytes = std::fs::read(&file).unwrap();
        let error = parse(path, &bytes, None).expect_err(path);
        assert!(error.contains(expected), "{path}: {error}");
    }
}

#[test]
fn oversized_files_are_refused() {
    let big = vec![b'#'; 2 * 1024 * 1024];
    assert!(parse("a.conf", &big, None).unwrap_err().contains("KiB"));
    let yaml = vec![b'#'; 300 * 1024];
    assert!(
        parse("a.yaml", &yaml, None)
            .unwrap_err()
            .contains("256 KiB")
    );
    let line = format!("background {}\n", "0".repeat(5000));
    assert!(
        parse("a.conf", line.as_bytes(), None)
            .unwrap_err()
            .contains("4096")
    );
}
