// runs the WebAssembly build of zacess-contrast. One package serves every platform with no
// install script and no download
import { closeSync, openSync, readFileSync, readSync, statSync } from "node:fs";
import { resolve } from "node:path";

const WASM = new URL("./zacess_contrast.wasm", import.meta.url);
// matches the largest file the checker reads, plus one byte so it can say the file is too large
const LIMIT = 8 * 1024 * 1024 + 1;

let module;
let instance;

function exports() {
  if (!instance) {
    module ??= new WebAssembly.Module(readFileSync(WASM));
    instance = new WebAssembly.Instance(module, {});
  }
  return instance.exports;
}

function put(wasm, bytes) {
  const ptr = wasm.zc_alloc(bytes.length);
  // memory can grow during the call above. The view is taken afterwards
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  return ptr;
}

function readLimited(path) {
  const fd = openSync(path, "r");
  try {
    const buffer = Buffer.alloc(Math.min(statSync(path).size, LIMIT));
    const read = readSync(fd, buffer, 0, buffer.length, 0);
    return buffer.subarray(0, read);
  } finally {
    closeSync(fd);
  }
}

// every argument that names a readable file is handed over, since only the checker knows
// which arguments are file names
function candidates(args, cwd) {
  const paths = new Set();
  for (const arg of args) {
    paths.add(arg);
    const eq = arg.indexOf("=");
    if (arg.startsWith("--") && eq > 0) paths.add(arg.slice(eq + 1));
  }
  const files = [];
  for (const path of paths) {
    if (!path || path.startsWith("-")) continue;
    try {
      const full = resolve(cwd, path);
      if (statSync(full).isFile()) files.push([path, readLimited(full)]);
    } catch {
      // the checker reports a missing or unreadable file itself
    }
  }
  return files;
}

/**
 * Runs zacess-contrast with the given arguments.
 * @param {string[]} args
 * @param {{cwd?: string}} [options]
 * @returns {{code: number, stdout: string, stderr: string}}
 */
export function run(args, options = {}) {
  if (!Array.isArray(args) || !args.every((a) => typeof a === "string"))
    throw new TypeError("args must be an array of strings");
  const cwd = options.cwd ?? process.cwd();
  const encoder = new TextEncoder();
  try {
    const wasm = exports();
    for (const [path, bytes] of candidates(args, cwd)) {
      const name = encoder.encode(path);
      const namePtr = put(wasm, name);
      const dataPtr = put(wasm, bytes);
      wasm.zc_add_file(namePtr, name.length, dataPtr, bytes.length);
      wasm.zc_free(namePtr, name.length);
      wasm.zc_free(dataPtr, bytes.length);
    }
    const joined = encoder.encode(args.join("\0"));
    const argsPtr = put(wasm, joined);
    const resultPtr = wasm.zc_run(argsPtr, joined.length);
    wasm.zc_free(argsPtr, joined.length);
    const length = wasm.zc_result_len();
    const bytes = new Uint8Array(wasm.memory.buffer, resultPtr, length).slice();
    const view = new DataView(bytes.buffer);
    const code = view.getUint32(0, true);
    const out = view.getUint32(4, true);
    const decoder = new TextDecoder();
    return {
      code,
      stdout: decoder.decode(bytes.subarray(12, 12 + out)),
      stderr: decoder.decode(bytes.subarray(12 + out)),
    };
  } catch (error) {
    // a trap leaves the instance in an unknown state. The next call starts afresh
    instance = undefined;
    return { code: 2, stdout: "", stderr: `zacess-contrast stopped: ${error.message}\n` };
  }
}
