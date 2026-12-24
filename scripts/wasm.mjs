// คอมไพล์เครื่องปั้นต้นไม้ (Rust) เป็น WebAssembly แล้วสร้างตัวเชื่อมให้หน้าเว็บ
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const engine = join(root, "engine");
const run = (cmd, args) => execFileSync(cmd, args, { cwd: engine, stdio: "inherit" });

run("cargo", ["build", "--release", "--lib", "--target", "wasm32-unknown-unknown", "--target-dir", "target"]);
run("wasm-bindgen", ["--target", "web", "--out-dir", "pkg", "target/wasm32-unknown-unknown/release/tree_engine.wasm"]);
