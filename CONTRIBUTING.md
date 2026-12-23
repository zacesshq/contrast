# Contributing to Zacess Contrast

Thank you for helping. This guide covers how a change is made and checked.

## How a change happens

1. Every change starts from an issue that says what "done" means. A new format uses the
   [new format form](https://github.com/zacesshq/contrast/issues/new?template=new_format.yml) and a
   wrong measurement uses the
   [wrong result form](https://github.com/zacesshq/contrast/issues/new?template=wrong_result.yml).
2. Work on a branch named after its type and topic, such as `feat/foot-reader` or
   `fix/kitty-cursor`.
3. Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/): `feat:`,
   `fix:`, `docs:`, `refactor:`, `test:` and `chore:`.
4. Open a pull request that closes its issue. It is squash-merged once the checks pass and it is
   reviewed.

## Checks

With a stable Rust toolchain, run the same checks CI runs:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --locked
```

Validate the reports against their schemas, including the official SARIF 2.1.0 schema, with
Python 3.10 or newer and `jsonschema` installed:

```sh
python scripts/validate_reports.py target/release/zacess-contrast
```

The npm package needs the WebAssembly target and Node 20 or newer:

```sh
rustup target add wasm32-unknown-unknown
cd npm
npm run build
npm test
```

## Adding a format

1. Write a reader in `crates/cli/src/formats/` that turns the file into a `Scheme`. Follow the
   terminal's own documentation for cell references, `none` values and translucency. Link to it in
   a doc comment.
2. Leave a colour the file does not give as `None`. Never fill it from the app's defaults. Put
   anything the reader cannot measure in `notes`.
3. Add the format to `Format`, to `detect` and to the enum in
   [`schema/report.schema.json`](schema/report.schema.json). `crates/cli/tests/schema.rs` fails until
   the two agree.
4. Add fixtures under `tests/fixtures`, with their licence in `tests/fixtures/LICENSE`. Add a test in
   `crates/cli/tests/formats.rs` that reads the same palette as another format does.
5. Add a row to the formats table in [README.md](README.md).

> [!IMPORTANT]
> A reader works on the bytes it is given. It never opens another file, follows an include or runs
> a command. That keeps the checker safe to run on files from strangers.

## Changing a pair or a floor

A change to which pairs are measured or how they are graded changes what a pass means. Describe it
in the pull request and in [CHANGELOG.md](CHANGELOG.md), update [ACCESSIBILITY.md](ACCESSIBILITY.md)
and keep the report schema in step. A change that alters the meaning of an existing JSON field is a
breaking change.

## Refreshing the theme fixtures

`tests/fixtures/zacess` holds the generated terminal files of
[Zacess Themes](https://github.com/zacesshq/themes) unchanged. Copy them again after a themes release
and run the tests. A new finding is worth an issue on the themes repository.

## Making a release

1. Bump `version` in `Cargo.toml` and in `npm/package.json`. The npm test fails until they match.
   Move the Unreleased section of `CHANGELOG.md` under the new version.
2. Merge that, then push a signed `vX.Y.Z` tag and make the GitHub release from it.
3. Publishing the release starts [`release.yml`](.github/workflows/release.yml). It attaches the binaries and `SHA256SUMS`, then
   publishes both crates and the npm package. See the [workflow guide](.github/workflows/README.md).

## Project conventions

- **Pair as drawn.** A colour is measured on the surface the terminal draws it on, never on a guess.
- **Fail loudly.** Every error names the file, the line where it can and what to change.
- **Words, not colour.** Every result in every report is a word.
- **Read only what is named.** Nothing reads or writes outside the files on the command line.
