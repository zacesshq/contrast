# Zacess Contrast

Check that a terminal theme can be read. Every colour is paired with the surface the terminal
really draws it on.

[![CI](https://github.com/zacesshq/contrast/actions/workflows/ci.yml/badge.svg)](https://github.com/zacesshq/contrast/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/badge/licence-Apache--2.0-blue.svg)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/zacess-contrast)](https://crates.io/crates/zacess-contrast)
[![npm version](https://img.shields.io/npm/v/zacess-contrast)](https://www.npmjs.com/package/zacess-contrast)

`zacess-contrast` reads Windows Terminal, iTerm2, Alacritty, kitty, Ghostty and WezTerm schemes,
plus Base16 and Base24 palettes. It measures each pair against WCAG 2.2 and warns when two signal
colours may look alike under simulated colour vision deficiencies. It reports as a table, as JSON
with a [published schema](schema/report.schema.json) or as SARIF for GitHub code scanning.

## Why it exists

Themes are published with no check on whether their colours can be read. The tools we surveyed in
December 2026 either cover VS Code only, guess a role from key names or check one background for
every colour. None reads the terminal formats and grades each pair the way the terminal draws it.
None reports in SARIF.

- **Real pairs.** Selected text is measured on the selection and cursor text on the cursor, with
  each terminal's own rules for cell references such as `CellBackground`.
- **Real surfaces.** A translucent selection or cursor is composited over the background before it
  is measured.
- **Nothing guessed.** A colour the file leaves out is reported as not checked. We never fill a
  gap from an app's defaults.
- **No single score.** Every pair is listed with both colours, its value and its floor.

## Install

```sh
cargo install zacess-contrast
```

Or run it through Node 20 or newer, with no build step:

```sh
npx zacess-contrast theme.toml
```

## Use

```sh
zacess-contrast theme.toml
zacess-contrast --level aaa "Zacess Dark.itermcolors"
zacess-contrast --json settings.json > report.json
zacess-contrast --sarif themes/*.conf > contrast.sarif
```

| Option | What it does |
| --- | --- |
| `--format table\|json\|sarif` | The report format. `--json` and `--sarif` are shorthands |
| `--level aa\|aaa` | Text floor of 4.5:1 (the default) or 7:1 |
| `--config FILE` | Read floors and other rules from a [JSON file](#configuration) |
| `--strict-ansi` | Hold black and white background slots to the text floor |
| `--wallpaper COLOUR` | The colour behind a translucent window, such as `#000000` |
| `--reader NAME` | Read every file as one format instead of detecting it |
| `--brief` | Leave passing pairs out of the table |

| Exit status | Meaning |
| --- | --- |
| 0 | Every required pair passes. Advisories do not change this |
| 1 | At least one required pair fails |
| 2 | The command, a file or the configuration could not be read |

These match [Zacess Profile](https://github.com/zacesshq/profile). One CI step can run both.

## What we check

| Group | Pairs | Floor |
| --- | --- | --- |
| Text | Foreground on background, selected text on the selection, cursor text on the cursor | 4.5:1 or 7:1 with `--level aaa` |
| Terminal colours | Each of the 16 ANSI colours on the background. Bright colours share the floor | The text floor |
| Dim text | An explicit dim foreground, faint ANSI colours and any slots listed in `dim_slots` | 4.5:1, set by `dim` |
| Cursor | The cursor and its border on the background, as a non-text pair (WCAG 1.4.11) | 3:1 |
| Colour alone | Red and green, blue and magenta and yellow and cyan, normal and bright, under simulated protanopia, deuteranopia and tritanopia | An OKLab distance of 0.04 |

Black and bright black on a dark background, plus white and bright white on a light one, are
reported as advisory when they fall below the floor. Programs often use these slots as
backgrounds. Pass `--strict-ansi` to fail them instead. Colour alone findings are always advisory:
they never change a WCAG result. They do mean the colour should be paired with a word, symbol or
style.

A ratio passes only when its unrounded value meets the floor. Printed ratios are rounded down.
So 4.478:1 shows as 4.47:1 and fails. The JSON keeps full precision.

### Results

| Result | Meaning |
| --- | --- |
| pass | The pair meets its floor |
| FAIL | The pair falls below a required floor |
| advisory | A background slot or a pair of signal colours worth checking by hand |
| not checked | A colour is missing or the surface behind it is unknown. The note says which |

Every result is written as a word. The table carries no escape codes. It reads the same in a log,
through a pipe and with a screen reader.

### Translucency and images

Alpha in a colour is composited over the surface beneath it in encoded sRGB, the way terminals
blend. This covers iTerm2 alpha components, WezTerm `rgba(...)` colours and Ghostty's
`cursor-opacity`. A translucent window lets the desktop show through. Its background is only
measured when you give the colour behind it with `--wallpaper`. A background image makes the
surface unknown. Those pairs are not checked.

> [!IMPORTANT]
> A scheme file cannot tell us the wallpaper, opacity or font someone applies later. A pass means
> the colours in the file meet their floors on the surface the file describes.

## Formats

| Format | Files | Notes |
| --- | --- | --- |
| Windows Terminal | `.json` with one scheme, an array or a `schemes` list | Selected text follows the renderer: black or white by the selection's lightness unless `selectionForeground` is set |
| iTerm2 | `.itermcolors`, XML or binary | sRGB and Display P3 are read. Other colour spaces are noted and not measured |
| Alacritty | `.toml` with `[colors]` | `CellForeground` and `CellBackground` resolve against the default cell. Explicit dim colours are checked |
| kitty | `.conf` | `none` for the selection or cursor follows kitty's rules. `## name:` names the scheme |
| Ghostty | `.ghostty` or a file of `key = value` lines | `cell-foreground` and `cell-background` resolve. `cursor-opacity` is composited |
| WezTerm | `.toml` with `[colors]`, `ansi` and `brights` | `force_reverse_video_cursor` is honoured. `[metadata] name` names the scheme |
| Base16 and Base24 | `.yaml` or `.yml` | `base05` on `base00` and `base02` for the selection. Neither system gives the text on the selection or the cursor. Those pairs are not checked |

We read only the file you name. We never follow an include, load another theme or run a command.
Files can be up to 8 MiB, text formats up to 1 MiB and YAML up to 256 KiB.

## Configuration

Every field is optional and described by [config.schema.json](schema/config.schema.json).
Command line options take precedence.

```json
{
  "$schema": "https://raw.githubusercontent.com/zacesshq/contrast/main/schema/config.schema.json",
  "text": 4.5,
  "non_text": 3,
  "dim": 4.5,
  "distance": 0.04,
  "strict_ansi": false,
  "wallpaper": "#000000",
  "dim_slots": {"Zacess Light": [9, 10, 11, 12, 13, 14]}
}
```

`dim_slots` lists, for each scheme name, the ANSI slots a palette keeps for dim text. Those slots
are then held to the dim floor rather than the text floor.

## Reports

The [JSON report](schema/report.schema.json) lists every pair with its group, both colours as
drawn, the measure, the value, the floor and the result. The SARIF report follows
[SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html). Each finding
names a rule and carries the pair's values in `properties`. Where the format has lines, it points
at the line where the colour is first written in that scheme.

| SARIF rule | Level |
| --- | --- |
| `contrast/text` | error |
| `contrast/dim` | error |
| `contrast/non-text` | error |
| `contrast/background-slot` | warning |
| `contrast/colour-alone` | warning |
| `contrast/not-checked` | note |

In GitHub Actions, the [Zacess Checks contrast action](https://github.com/zacesshq/checks/blob/main/ACTION.md#contrast-action)
runs the checker, writes a job summary and can upload the SARIF to code scanning.

## Library

```rust
use zacess_contrast::{Rules, grade, parse};

fn check(name: &str, bytes: &[u8]) -> Result<bool, String> {
    let mut failed = false;
    for scheme in parse(name, bytes, None)? {
        failed |= grade(name, &scheme, &Rules::default())?.failed();
    }
    Ok(failed)
}
```

The maths lives in [zacess-contrast-core](crates/core): WCAG 2.2 ratios, alpha compositing,
Display P3 conversion, OKLab and the colour vision simulations. Its only dependency is serde.
Other Zacess tools build on it.

From JavaScript, `run` takes the same arguments as the command line:

```js
import { run } from "zacess-contrast";
const { code, stdout } = run(["--json", "theme.toml"]);
```

## Layout

| Path | What it holds |
| --- | --- |
| [`crates/core`](crates/core) | The `zacess-contrast-core` crate |
| [`crates/cli`](crates/cli) | The `zacess-contrast` crate: readers, grading, reports and the binary |
| [`crates/wasm`](crates/wasm) | The WebAssembly build the npm package runs (not published) |
| [`npm`](npm) | The `zacess-contrast` npm package |
| [`schema`](schema) | JSON Schemas for the report and the configuration |
| [`tests/fixtures`](tests/fixtures) | Every generated Zacess terminal theme plus edge cases |

See [how to contribute](CONTRIBUTING.md), [accessibility](ACCESSIBILITY.md),
[support](SUPPORT.md), [security](SECURITY.md) and [licensing](NOTICE).
