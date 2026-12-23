# Accessibility

Zacess Contrast exists so that theme authors find out a colour cannot be read before their users do.
This file says what a result means, what the checker cannot promise and how to report a barrier.

## What a result guarantees

- Every ratio uses the WCAG 2.2 relative luminance and contrast formulas. A pair passes only when
  its unrounded ratio meets the floor. Printed ratios are rounded down. A figure never overstates
  the real one.
- Each colour is measured on the surface the terminal draws it on. Selected text is measured on the
  selection, cursor text on the cursor and translucent layers after compositing.
- Text is held to 4.5:1 by default, the WCAG 2.2 level AA floor for normal text (1.4.3). `--level aaa`
  raises it to 7:1 (1.4.6). The cursor is held to 3:1 as a non-text part (1.4.11).
- Bright ANSI colours share the text floor. Terminals print ordinary text in them.
- A colour the file leaves out is reported as not checked, never guessed.

## What a result does not promise

- **Colour alone.** WCAG 1.4.1 asks that colour is not the only way meaning is shown. Programs decide
  that, not themes. The colour alone check warns when signal colours sit close under simulated
  colour vision deficiencies. It is advisory and never changes a WCAG result.
- **Background slots.** Black and white slots are often backgrounds. They are advisory by default.
  Use `--strict-ansi` when your palette prints text in them.
- **Translucency.** A translucent window is measured only with `--wallpaper`. A background image is
  never measured.
- **Font and size.** Thin or small fonts need more contrast than the ratio suggests. WCAG does not
  account for that and nor do we.
- **Display settings.** Colour filters, night modes and display profiles change what reaches the eye
  after the file is read.
- **APCA.** We do not report APCA. Its reference licence limits use to web content and restricts the
  name. We may add it as an advisory figure once that is settled.

## The tool's own output

- Every result is a word: pass, FAIL, advisory or not checked. FAIL is in capitals so it stands out
  without colour.
- The table prints no escape codes and no colour. It reads the same in a terminal, in a CI log and
  with a screen reader.
- Notes sit on their own line under the pair they explain.
- Errors name the file and, where the format has lines, the line.
- The JSON and SARIF reports carry the same facts for tools that present them in other ways.

## Reporting a barrier

Use the [wrong result form](https://github.com/zacesshq/contrast/issues/new?template=wrong_result.yml)
or email [contact@zacess.com](mailto:contact@zacess.com). An accessibility problem is a bug. You never
need to share a diagnosis or anything personal: describe what was hard and we will work from that.
