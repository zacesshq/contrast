# zacess-contrast

Check the colour contrast of terminal themes from Node. This package runs the same checker as
the [zacess-contrast](https://crates.io/crates/zacess-contrast) crate, built as WebAssembly.

```sh
npx zacess-contrast theme.toml
npx zacess-contrast --json "Zacess Dark.itermcolors"
```

```js
import { run } from "zacess-contrast";

const { code, stdout, stderr } = run(["--sarif", "themes/dark.conf"]);
```

`run` takes the command line arguments and returns the exit code with both outputs. Relative
paths resolve against `options.cwd`, which defaults to the current folder. Exit 0 means every
required pair passes, 1 means a pair fails and 2 means something could not be read.

## Why WebAssembly

One package works on every platform Node runs on. There is no install script, no download
during install and no binary per platform to publish or verify. It installs the same way with
`npm ci --ignore-scripts` and offline mirrors. The cost is speed. A scheme still takes a few
milliseconds.

Node 20 or newer is needed. See the [full guide](https://github.com/zacesshq/contrast#readme) for
the pairs, floors and formats. Licensed under
[Apache-2.0](https://github.com/zacesshq/contrast/blob/main/LICENSE).
