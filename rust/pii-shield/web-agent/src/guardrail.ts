// The guardrail: one Rust/WASM Session per conversation. Every outbound text
// (user message, tool result) is redacted; inbound text (tool inputs, final
// answer) is restored. Each step is timed and logged.
import init, { Session, detect, warmUp } from "pii-shield";

export interface LogEntry { step: string; count: number; ms: number; types: Record<string, number>; leaked?: boolean }

let ready: Promise<unknown> | null = null;
export const loadGuardrail = () => (ready ??= init().then(() => warmUp()));

export class Guardrail {
  private session = new Session(undefined);
  enabled = true;
  readonly log: LogEntry[] = [];
  onLog: (e: LogEntry) => void = () => {};

  private record(e: LogEntry) { this.log.push(e); this.onLog(e); }

  /** Redact text before it goes to the LLM. With the guardrail off, count what would leak. */
  outbound(step: string, text: string): string {
    const t0 = performance.now();
    if (!this.enabled) {
      const found = detect(text, undefined) as { type: string }[];
      this.record({ step, count: found.length, ms: performance.now() - t0, types: tally(found), leaked: true });
      return text;
    }
    const r = this.session.redact(text) as { text: string; entities: { type: string }[] };
    this.record({ step, count: r.entities.length, ms: performance.now() - t0, types: tally(r.entities) });
    return r.text;
  }

  /** Put real values back into text coming from the LLM. */
  inbound(step: string, text: string): string {
    if (!this.enabled) return text;
    const t0 = performance.now();
    const out = this.session.restore(text);
    const count = (text.match(/\[?[A-Za-z]+[ _-]?\d+\]?/g) ?? []).filter((m) => this.session.lookup(m) !== undefined).length;
    this.record({ step, count, ms: performance.now() - t0, types: {} });
    return out;
  }

  /** Restore every string inside a tool's arguments (the model only knows placeholders). */
  inboundArgs<T>(step: string, args: T): T {
    if (!this.enabled) return args;
    const t0 = performance.now();
    let count = 0;
    const walk = (v: unknown): unknown => {
      if (typeof v === "string") {
        const out = this.session.restore(v);
        if (out !== v) count++;
        return out;
      }
      if (Array.isArray(v)) return v.map(walk);
      if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, walk(x)]));
      return v;
    };
    const out = walk(args) as T;
    this.record({ step, count, ms: performance.now() - t0, types: {} });
    return out;
  }

  /** Restore a streamed answer chunk by chunk (placeholders may be split). */
  streamRestorer() { return this.enabled ? this.session.streamRestorer() : null; }

  get size() { return this.session.size; }

  /** Wipe the mapping (zeroed in WASM memory) and start a new session. */
  reset() { this.session.free(); this.session = new Session(undefined); this.log.length = 0; }
}

function tally(items: { type: string }[]): Record<string, number> {
  const t: Record<string, number> = {};
  for (const i of items) t[i.type] = (t[i.type] ?? 0) + 1;
  return t;
}
