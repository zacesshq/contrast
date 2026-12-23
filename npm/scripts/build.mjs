// builds the WebAssembly checker and copies it into the package
import { spawnSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const build = spawnSync(
  "cargo",
  [
    "build",
    "--locked",
    "-p",
    "zacess-contrast-wasm",
    "--target",
    "wasm32-unknown-unknown",
    "--profile",
    "wasm",
  ],
  { cwd: root, stdio: "inherit" },
);
if (build.status !== 0) {
  console.error(
    "Could not build the WebAssembly checker. Install the target with: rustup target add wasm32-unknown-unknown",
  );
  process.exit(build.status ?? 1);
}
const target = process.env.CARGO_TARGET_DIR ?? `${root}target`;
copyFileSync(
  `${target}/wasm32-unknown-unknown/wasm/zacess_contrast_wasm.wasm`,
  fileURLToPath(new URL("../zacess_contrast.wasm", import.meta.url)),
);
console.log("Copied zacess_contrast.wasm into the package.");
