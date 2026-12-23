# Workflows

| Workflow | Runs on | What it does |
| --- | --- | --- |
| [`ci.yml`](ci.yml) | Push to `main`, pull requests and by hand | **Rust** on Ubuntu, macOS and Windows: formatting, Clippy with warnings as errors, every test (the colour maths, each reader against the Zacess theme fixtures, grading, the command line, the schema sync and the README examples), the release build and a run over every generated Zacess theme, which must pass. It also requires the known failures in Nord and Tomorrow Night. **Minimum supported Rust** tests both published crates on Rust 1.88. **Reports** validates the JSON output against [our schema](../../schema/report.schema.json) and the SARIF output against the official OASIS 2.1.0 schema, downloaded from a pinned commit and checked by digest. **npm** builds the WebAssembly checker into the package and runs its tests on Node 20 and 24 |
| [`release.yml`](release.yml) | A pushed `v*` tag | Checks the tag matches `Cargo.toml` and `npm/package.json`. Builds the binary for macOS (arm64 and x64), Linux (x64 and arm64, static musl) and Windows (x64), packs the npm package, waits for the GitHub release of the tag and attaches every binary with `SHA256SUMS`. Then it publishes `zacess-contrast-core` and `zacess-contrast` to crates.io and the package to npm with provenance. Each skips a version the registry already has. It never creates the release itself |

## Publishing

Both registries use Trusted Publishing. The jobs prove their identity with GitHub's OIDC token.
No registry token is stored as a secret.

| Registry | Environment | Set up once |
| --- | --- | --- |
| crates.io | `crates-io` | Add `zacesshq/contrast` with workflow `release.yml` and environment `crates-io` as a trusted publisher on both crates. Both already exist, published from Zacess Checks up to 0.2.1 |
| npm | `npm` | Publish the first version by hand, then add `zacesshq/contrast` with workflow `release.yml` and environment `npm` as a trusted publisher on the package |

The Zacess Checks contrast action downloads `zacess-contrast-linux-x64` and checks it against
`SHA256SUMS`. Those asset names must stay the same.

Every action is pinned to a full commit SHA with its version in a comment. `dtolnay/rust-toolchain`
has no release tags. It is pinned to the commit its `stable` branch pointed at and is given the
toolchain explicitly. Dependabot proposes monthly updates to the actions and the Rust crates.
