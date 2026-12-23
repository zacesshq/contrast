## What changed

<!-- What changed and why. -->

## Closes

<!-- Closes #N -->

## How it was checked

- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass
- [ ] `python scripts/validate_reports.py` passes against the release build
- [ ] `npm test` passes in `npm/` after `npm run build`, when the change touches the command line or the package
- [ ] A new reader was tried on a real file from the app and the result compared with what the app draws

## Accessibility impact

- [ ] No pair is measured more leniently than before (tick this too when no pair or floor changed)
- [ ] Every new result in every report is a word, never only a colour

## Before submitting

- [ ] I have read the [Code of Conduct](https://github.com/zacesshq/contrast/blob/main/CODE_OF_CONDUCT.md) and [CONTRIBUTING.md](https://github.com/zacesshq/contrast/blob/main/CONTRIBUTING.md)

## AI use

**Required.** Tick one, following the [AI policy](https://github.com/zacesshq/.github/blob/main/AI_POLICY.md). Dictation, translation and spelling tools do not count.

- [ ] None
- [ ] Assisted: I wrote it and AI helped with parts
- [ ] Generated: AI wrote most or all of it and I reviewed and tested every part

**Required.** Tick this too:

- [ ] I wrote this title and description myself and I understand every change in it.

If you ticked Assisted or Generated, say which parts and how you checked them:
