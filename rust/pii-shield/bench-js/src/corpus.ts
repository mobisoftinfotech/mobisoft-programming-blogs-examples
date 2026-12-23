import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const ROOT = fileURLToPath(new URL("../../", import.meta.url));
export const GEN = ROOT + "testdata/generated/";

export interface Label { kind: string; start: number; end: number }
export const loadText = (name: string) => readFileSync(GEN + name + ".txt", "utf8");
export const loadLabels = (name: string): Label[] => JSON.parse(readFileSync(GEN + name + ".labels.json", "utf8"));

export async function loadWasm(dir: "pkg" | "pkg-speed") {
  const mod = await import(ROOT + dir + "/pii_shield.js");
  mod.initSync({ module: readFileSync(ROOT + dir + "/pii_shield_bg.wasm") });
  mod.warmUp();
  return mod;
}
