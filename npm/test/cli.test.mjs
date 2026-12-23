import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { run } from "../index.js";

const root = fileURLToPath(new URL("../../", import.meta.url));
const fixtures = join(root, "tests/fixtures");
const bin = fileURLToPath(new URL("../bin/zacess-contrast.js", import.meta.url));
const pkg = JSON.parse(readFileSync(new URL("../package.json", import.meta.url)));

function cli(args, cwd = root) {
  return spawnSync(process.execPath, [bin, ...args], { cwd, encoding: "utf8" });
}

test("the version matches the package", () => {
  const out = cli(["--version"]);
  assert.equal(out.status, 0);
  assert.equal(out.stdout.trim(), `zacess-contrast ${pkg.version}`);
});

test("a passing theme exits 0 with a table in words", () => {
  const out = cli(["tests/fixtures/zacess/kitty/zacess-light.conf"]);
  assert.equal(out.status, 0, out.stderr);
  assert.match(out.stdout, /Result: pass\./);
  assert.match(out.stdout, /foreground on background/);
  assert.doesNotMatch(out.stdout, /\x1b\[/, "no escape codes");
});

test("strict ANSI checking finds the black slot of Deep Contrast Dark", () => {
  const file = "tests/fixtures/zacess/ghostty/zacess-deep-contrast-dark";
  assert.equal(cli([file]).status, 0);
  const out = cli(["--strict-ansi", "--json", file]);
  assert.equal(out.status, 1, out.stderr);
  const report = JSON.parse(out.stdout);
  assert.equal(report.result, "fail");
  const black = report.reports[0].checks.find((c) => c.slot === 0 && c.group === "ansi");
  assert.equal(black.status, "fail");
});

test("SARIF output names the tool and its rules", () => {
  const out = cli(["--sarif", "--level", "aaa", "tests/fixtures/zacess/alacritty/zacess-light.toml"]);
  assert.equal(out.status, 1, out.stderr);
  const log = JSON.parse(out.stdout);
  assert.equal(log.version, "2.1.0");
  assert.equal(log.runs[0].tool.driver.name, "zacess-contrast");
  assert.ok(log.runs[0].results.some((r) => r.level === "error"));
});

test("binary iTerm2 files and every format load through the wrapper", () => {
  const files = [
    "zacess/windows-terminal/zacess.json",
    "zacess/iterm2/Zacess Dark.itermcolors",
    "zacess/alacritty/zacess-dark.toml",
    "zacess/kitty/zacess-dark.conf",
    "zacess/ghostty/zacess-dark",
    "zacess/wezterm/Zacess Dark.toml",
    "zacess/base16/zacess-dark.yaml",
    "zacess/base24/zacess-dark.yaml",
  ].map((f) => join(fixtures, f));
  const out = run(["--json", ...files]);
  assert.equal(out.code, 0, out.stderr);
  const formats = new Set(JSON.parse(out.stdout).reports.map((r) => r.format));
  assert.equal(formats.size, 8);
});

test("a configuration file is read with --config=path", () => {
  const dir = mkdtempSync(join(tmpdir(), "zacess-contrast-"));
  writeFileSync(join(dir, "rules.json"), JSON.stringify({ text: 21 }));
  writeFileSync(join(dir, "t.conf"), "foreground #777777\nbackground #ffffff\n");
  const out = run(["--config=rules.json", "t.conf"], { cwd: dir });
  assert.equal(out.code, 1, out.stderr);
});

test("usage and read errors exit 2", () => {
  assert.equal(cli([]).status, 2);
  assert.equal(cli(["--level", "x", "a.conf"]).status, 2);
  const missing = cli(["no-such-file.toml"]);
  assert.equal(missing.status, 2);
  assert.match(missing.stderr, /no-such-file\.toml/);
  const dir = mkdtempSync(join(tmpdir(), "zacess-contrast-"));
  writeFileSync(join(dir, "bad.toml"), "[colors\n");
  const bad = cli(["bad.toml"], dir);
  assert.equal(bad.status, 2);
  assert.match(bad.stderr, /line 1/);
});

test("run rejects arguments that are not strings", () => {
  assert.throws(() => run([1]), TypeError);
});
