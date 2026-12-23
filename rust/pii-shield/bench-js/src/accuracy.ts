// Precision / recall of the JS port on the same labelled corpora.
import { writeFileSync, mkdirSync } from "node:fs";
import { detect, KINDS } from "./pii.ts";
import { loadLabels, loadText, ROOT } from "./corpus.ts";

const all: Record<string, unknown> = {};
for (const name of ["accuracy", "accuracy-sparse", "accuracy-hard"]) {
  const text = loadText(name), labels = loadLabels(name);
  const pred = detect(text);
  const gold = new Set(labels.map((l) => `${l.kind}:${l.start}:${l.end}`));
  const ps = new Set(pred.map((p) => `${p.kind}:${p.start}:${p.end}`));
  const per: Record<string, { tp: number; fp: number; fn: number }> = {};
  for (const k of KINDS) {
    const tp = pred.filter((p) => p.kind === k && gold.has(`${k}:${p.start}:${p.end}`)).length;
    const fp = pred.filter((p) => p.kind === k).length - tp;
    const fn = labels.filter((l) => l.kind === k && !ps.has(`${k}:${l.start}:${l.end}`)).length;
    per[k] = { tp, fp, fn };
  }
  all[name] = per;
  const t = Object.values(per).reduce((a, b) => ({ tp: a.tp + b.tp, fp: a.fp + b.fp, fn: a.fn + b.fn }));
  console.log(`${name}: precision ${(t.tp / (t.tp + t.fp)).toFixed(4)}, recall ${(t.tp / (t.tp + t.fn)).toFixed(4)} (tp ${t.tp}, fp ${t.fp}, fn ${t.fn})`);
}
mkdirSync(ROOT + "results", { recursive: true });
writeFileSync(ROOT + "results/accuracy-js.json", JSON.stringify(all, null, 2));
