# Changelog

Every notable change to Zacess Contrast is listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the tool follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.3.0] - 2026-12-23

The first version from this repository. Versions 0.1.0 to 0.2.1 of `zacess-contrast` and
`zacess-contrast-core` were published from [Zacess Checks](https://github.com/zacesshq/checks).

### Added

- Read Windows Terminal, iTerm2, Alacritty, kitty, Ghostty and WezTerm schemes plus Base16 and
  Base24 palettes. `--reader` forces a format.
- Composite translucent colours over the surface beneath them: iTerm2 alpha, WezTerm `rgba(...)`
  and Ghostty's `cursor-opacity`. `--wallpaper` measures a translucent window.
- Read iTerm2 colours saved in Display P3.
- Report each pair in a group: text, terminal colours, dim text, the cursor and colour alone.
- Set the dim floor and the colour alone distance in the configuration file.
- Publish JSON Schemas for the report and the configuration.
- Point SARIF findings at the line of the colour where the format has lines. Each rule has a
  description and a help link.
- Run the checker from Node with the `zacess-contrast` npm package, built as WebAssembly.

### Changed

- The JSON report is an object with the tool, the rules, a summary and the reports. Each check has
  a group and a note that explains any result that is not a pass.
- Black and white background slots that meet the floor now pass. Only those below it are advisory.
- Colour alone findings list every deficiency under which a pair is too close in one row.
- ANSI slots are named magenta rather than purple.

[Unreleased]: https://github.com/zacesshq/contrast/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/zacesshq/contrast/releases/tag/v0.3.0
