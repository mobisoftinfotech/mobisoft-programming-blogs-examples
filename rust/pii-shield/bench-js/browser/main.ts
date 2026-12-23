import initSize, * as wasmSize from "../../pkg/pii_shield.js";
import initSpeed, * as wasmSpeed from "../../pkg-speed/pii_shield.js";
import { measure, SIZES, type Result } from "../src/harness.ts";
import { impls } from "../src/impls.ts";

declare global { interface Window { __results?: unknown; __error?: string } }

const log = (s: string) => { document.getElementById("log")!.textContent += s + "\n"; };
const tick = () => new Promise((r) => setTimeout(r, 0));

async function main() {
  await initSize({ module_or_path: "/pkg/pii_shield_bg.wasm" });
  await initSpeed({ module_or_path: "/pkg-speed/pii_shield_bg.wasm" });
  wasmSize.warmUp();
  wasmSpeed.warmUp();
  const results: Result[] = [];
  for (const size of SIZES) {
    const text = await (await fetch(`/testdata/generated/bench-${size}.txt`)).text();
    for (const impl of impls(wasmSize, wasmSpeed)) {
      await tick();
      const r = measure(impl, size, text);
      results.push(r);
      log(`${size} ${impl.name}: ${r.mibPerSec.toFixed(1)} MiB/s`);
    }
  }
  const sizes = SIZES;
  const names = [...new Set(results.map((r) => r.impl))];
  document.getElementById("out")!.innerHTML =
    `<table><tr><th>Implementation</th>${sizes.map((s) => `<th>${s}</th>`).join("")}</tr>` +
    names.map((n) => `<tr><td>${n}</td>${sizes.map((s) => `<td>${results.find((r) => r.impl === n && r.size === s)!.mibPerSec.toFixed(1)}</td>`).join("")}</tr>`).join("") +
    `</table><p>${navigator.userAgent}<br>crossOriginIsolated: ${self.crossOriginIsolated}</p>`;
  window.__results = { env: { userAgent: navigator.userAgent, crossOriginIsolated: self.crossOriginIsolated }, results };
  const report = new URLSearchParams(location.search).get("report");
  if (report) {
    await fetch(`/__results/${report}`, { method: "POST", body: JSON.stringify({ env: { userAgent: navigator.userAgent, crossOriginIsolated: self.crossOriginIsolated }, results, version: navigator.userAgent }) });
    log("Results sent. You can close this tab.");
  }
}

main().catch((e) => { window.__error = String(e?.stack ?? e); log("ERROR " + window.__error); });
