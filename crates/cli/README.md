# zacess-contrast

Check the colour contrast of terminal themes. We read Windows Terminal, iTerm2, Alacritty,
kitty, Ghostty and WezTerm schemes plus Base16 and Base24 palettes. Each colour is paired with
the surface the terminal really draws it on.

```sh
cargo install zacess-contrast
zacess-contrast theme.toml
zacess-contrast --level aaa --sarif themes/*.conf > contrast.sarif
```

Exit 0 means every required pair passes, 1 means a pair fails and 2 means the command, a file
or the configuration could not be read.

```rust
use zacess_contrast::{Rules, grade, parse};

let kitty = b"foreground #f5f5f5\nbackground #121212\n";
let scheme = &parse("theme.conf", kitty, None).unwrap()[0];
assert!(!grade("theme.conf", scheme, &Rules::default()).unwrap().failed());
```

See the [full guide](https://github.com/zacesshq/contrast#readme) for the pairs, floors,
formats and report schemas. Licensed under
[Apache-2.0](https://github.com/zacesshq/contrast/blob/main/LICENSE).
