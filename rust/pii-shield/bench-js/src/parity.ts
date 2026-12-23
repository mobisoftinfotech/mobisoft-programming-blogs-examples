// Check that the TS port and the Rust/WASM build find exactly the same spans
// on every corpus, and that both round-trip. If this fails, the speed
// comparison is not apples to apples.
import { detect, Session } from "./pii.ts";
import { loadText, loadWasm } from "./corpus.ts";

const wasm = await loadWasm("pkg");
let failed = false;
for (const name of ["accuracy", "accuracy-sparse", "accuracy-hard", "bench-1mb"]) {
  const text = loadText(name);
  const js = detect(text).map((m) => `${m.kind}:${m.start}:${m.end}`);
  const rs = (wasm.detect(text) as { type: string; start: number; end: number }[]).map((m) => `${m.type}:${m.start}:${m.end}`);
  const jsSet = new Set(js), rsSet = new Set(rs);
  const onlyJs = js.filter((x) => !rsSet.has(x)), onlyRs = rs.filter((x) => !jsSet.has(x));
  const s = new Session();
  const rt = s.restore(s.redact(text).text) === text;
  const ws = new wasm.Session();
  const wrt = ws.restore(ws.redactText(text)) === text;
  const ok = onlyJs.length === 0 && onlyRs.length === 0 && rt && wrt;
  failed ||= !ok;
  console.log(`${ok ? "OK  " : "FAIL"} ${name}: ${js.length} JS / ${rs.length} WASM matches, only-JS ${onlyJs.length}, only-WASM ${onlyRs.length}, round-trip JS ${rt} WASM ${wrt}`);
  for (const x of onlyJs.slice(0, 3)) { const [, a, b] = x.split(":"); console.log("   only JS  ", x, JSON.stringify(text.slice(+a - 15, +b + 15))); }
  for (const x of onlyRs.slice(0, 3)) { const [, a, b] = x.split(":"); console.log("   only WASM", x, JSON.stringify(text.slice(+a - 15, +b + 15))); }
}
process.exit(failed ? 1 : 0);
