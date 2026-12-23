// Rust/WASM vs JS in Node (V8). The browser numbers come from run-browsers.ts.
import { writeFileSync, mkdirSync } from "node:fs";
import { measure, table, SIZES, type Result } from "./harness.ts";
import { impls } from "./impls.ts";
import { loadText, loadWasm, ROOT } from "./corpus.ts";

const wasm = await loadWasm("pkg");
const wasmSpeed = await loadWasm("pkg-speed");
const results: Result[] = [];
for (const size of SIZES) {
  const text = loadText(`bench-${size}`);
  for (const impl of impls(wasm, wasmSpeed)) {
    const r = measure(impl, size, text);
    results.push(r);
    console.error(`${size.padEnd(6)} ${impl.name.padEnd(26)} ${r.mibPerSec.toFixed(1).padStart(8)} MiB/s  (${r.medianMs.toFixed(3)} ms)`);
  }
}
const env = { runtime: `node ${process.version}`, platform: `${process.platform} ${process.arch}`, date: new Date().toISOString() };
mkdirSync(ROOT + "results", { recursive: true });
writeFileSync(ROOT + "results/speed-node.json", JSON.stringify({ env, results }, null, 2));
console.log(table(results));
