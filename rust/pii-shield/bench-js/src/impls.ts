// The implementations being compared, given an initialised wasm module.
import { Session as JsSession } from "./pii.ts";
import type { Impl } from "./harness.ts";

// Structural type of the wasm-bindgen Session we use.
interface WasmSession { redact(t: string): unknown; redactText(t: string): string; free(): void }
export interface WasmModule { Session: new (opts?: unknown) => WasmSession }

export function impls(wasm: WasmModule, wasmSpeed?: WasmModule): Impl[] {
  const list: Impl[] = [
    { name: "JavaScript (TS port)", run: (t) => new JsSession().redact(t) },
    { name: "Rust/WASM (size build)", run: (t) => { const s = new wasm.Session(); const r = s.redact(t); s.free(); return r; } },
    { name: "Rust/WASM text-only", run: (t) => { const s = new wasm.Session(); const r = s.redactText(t); s.free(); return r; } },
  ];
  if (wasmSpeed) {
    list.push({ name: "Rust/WASM (speed build)", run: (t) => { const s = new wasmSpeed.Session(); const r = s.redact(t); s.free(); return r; } });
  }
  return list;
}
