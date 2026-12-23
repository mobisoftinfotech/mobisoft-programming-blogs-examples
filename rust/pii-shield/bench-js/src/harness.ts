// Shared timing harness for Node and the browser: same method everywhere.
// Each sample runs the function k times, with k chosen so a sample lasts at
// least `minSampleMs` (browsers coarsen performance.now()). We report the
// median per-call time over all samples.

export interface Impl { name: string; run: (text: string) => unknown }
export interface Result {
  impl: string; size: string; bytes: number;
  medianMs: number; mibPerSec: number; samples: number; itersPerSample: number;
}

const now = () => performance.now();

export function measure(impl: Impl, size: string, text: string, opts = { minSampleMs: 20, samples: 15 }): Result {
  // Warm up: JIT for JS, first-call regex compilation for WASM.
  const wStart = now();
  let warm = 0;
  while (warm < 3 || (now() - wStart < 200 && warm < 50)) { impl.run(text); warm++; }
  // Calibrate.
  const t0 = now();
  impl.run(text);
  const single = Math.max(now() - t0, 0.005);
  const k = Math.max(1, Math.ceil(opts.minSampleMs / single));
  const samples = text.length > 5_000_000 ? Math.min(opts.samples, 7) : opts.samples;
  const times: number[] = [];
  for (let s = 0; s < samples; s++) {
    const a = now();
    for (let i = 0; i < k; i++) impl.run(text);
    times.push((now() - a) / k);
  }
  times.sort((x, y) => x - y);
  const medianMs = times[Math.floor(times.length / 2)];
  return {
    impl: impl.name, size, bytes: text.length, medianMs,
    mibPerSec: text.length / (1 << 20) / (medianMs / 1000), samples, itersPerSample: k,
  };
}

export function table(results: Result[]): string {
  const sizes = [...new Set(results.map((r) => r.size))];
  const impls = [...new Set(results.map((r) => r.impl))];
  const get = (i: string, s: string) => results.find((r) => r.impl === i && r.size === s);
  let out = `| Implementation | ${sizes.join(" | ")} |\n| --- |${sizes.map(() => " ---: |").join("")}\n`;
  for (const i of impls) out += `| ${i} | ${sizes.map((s) => (get(i, s) ? get(i, s)!.mibPerSec.toFixed(1) : "-")).join(" | ")} |\n`;
  return out + "\n(MiB/s, median; higher is better)\n";
}

export const SIZES = ["1kb", "100kb", "1mb", "10mb"];
