// Compiles the Rust engine to WebAssembly and places it where the web app imports it.
import { execFileSync } from "node:child_process";
import { copyFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const root = join(dirname(fileURLToPath(import.meta.url)), "..");
execFileSync("cargo", ["build", "--release", "-p", "wasm", "--target", "wasm32-unknown-unknown"], { cwd: root, stdio: "inherit" });
copyFileSync(join(root, "target/wasm32-unknown-unknown/release/wasm.wasm"), join(root, "app/src/calc.wasm"));
