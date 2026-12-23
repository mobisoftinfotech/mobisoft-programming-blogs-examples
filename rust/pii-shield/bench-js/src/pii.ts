// A line-by-line TypeScript port of crates/pii-core: same regexes, same
// checksums, same validators, same overlap rules. It exists so the Rust/WASM
// vs JavaScript benchmark compares equal work. Offsets are UTF-16 code units
// (the benchmark corpus is ASCII, so they equal Rust's byte offsets).

export type PiiType = "CARD" | "AADHAAR" | "IBAN" | "PAN" | "EMAIL" | "PHONE" | "UPI" | "IP";
export const KINDS: PiiType[] = ["CARD", "AADHAAR", "IBAN", "PAN", "EMAIL", "PHONE", "UPI", "IP"];
const PRIORITY: Record<PiiType, number> = { CARD: 0, AADHAAR: 1, IBAN: 2, PAN: 3, EMAIL: 4, PHONE: 5, UPI: 6, IP: 7 };

export interface Match { kind: PiiType; start: number; end: number }
export interface Config { enabled: Set<PiiType>; upiKnownHandlesOnly: boolean }
export const defaultConfig = (): Config => ({ enabled: new Set(KINDS), upiKnownHandlesOnly: true });

// ------------------------------------------------------------ checksums

const isDigit = (c: number) => c >= 48 && c <= 57;
const isAlnum = (c: number) => isDigit(c) || (c >= 65 && c <= 90) || (c >= 97 && c <= 122);
const isHex = (c: number) => isDigit(c) || (c >= 65 && c <= 70) || (c >= 97 && c <= 102);

export function luhn(d: number[]): boolean {
  if (d.length === 0) return false;
  let sum = 0;
  for (let i = 0; i < d.length; i++) {
    let x = d[d.length - 1 - i];
    if (i % 2 === 1) { x *= 2; if (x > 9) x -= 9; }
    sum += x;
  }
  return sum % 10 === 0;
}

const VD = [
  [0, 1, 2, 3, 4, 5, 6, 7, 8, 9], [1, 2, 3, 4, 0, 6, 7, 8, 9, 5], [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
  [3, 4, 0, 1, 2, 8, 9, 5, 6, 7], [4, 0, 1, 2, 3, 9, 5, 6, 7, 8], [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
  [6, 5, 9, 8, 7, 1, 0, 4, 3, 2], [7, 6, 5, 9, 8, 2, 1, 0, 4, 3], [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
  [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];
const VP = [
  [0, 1, 2, 3, 4, 5, 6, 7, 8, 9], [1, 5, 7, 6, 2, 8, 3, 0, 9, 4], [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
  [8, 9, 1, 6, 0, 4, 3, 5, 2, 7], [9, 4, 5, 3, 1, 2, 6, 8, 7, 0], [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
  [2, 7, 9, 3, 8, 0, 6, 4, 1, 5], [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

export function verhoeff(d: number[]): boolean {
  if (d.length === 0) return false;
  let c = 0;
  for (let i = 0; i < d.length; i++) c = VD[c][VP[i % 8][d[d.length - 1 - i]]];
  return c === 0;
}

function ibanMod97(s: string): number {
  const r = s.slice(4) + s.slice(0, 4);
  let rem = 0;
  for (let i = 0; i < r.length; i++) {
    const c = r.charCodeAt(i);
    if (isDigit(c)) rem = (rem * 10 + (c - 48)) % 97;
    else if (c >= 65 && c <= 90) rem = (rem * 100 + (c - 55)) % 97;
    else return -1;
  }
  return rem;
}

const IBAN_LEN: Record<string, number> = {
  AD: 24, AE: 23, AL: 28, AT: 20, AZ: 28, BA: 20, BE: 16, BG: 22, BH: 22, BR: 29, CH: 21, CR: 22, CY: 28,
  CZ: 24, DE: 22, DK: 18, DO: 28, EE: 20, EG: 29, ES: 24, FI: 18, FO: 18, FR: 27, GB: 22, GE: 22, GI: 23,
  GL: 18, GR: 27, GT: 28, HR: 21, HU: 28, IE: 22, IL: 23, IQ: 23, IS: 26, IT: 27, JO: 30, KW: 30, KZ: 20,
  LB: 28, LI: 21, LT: 20, LU: 20, LV: 21, MC: 27, MD: 24, ME: 22, MK: 19, MR: 27, MT: 31, MU: 30, NL: 18,
  NO: 15, PK: 24, PL: 28, PS: 29, PT: 25, QA: 29, RO: 24, RS: 22, SA: 24, SE: 24, SI: 19, SK: 24, SM: 27,
  TN: 24, TR: 26, UA: 29, VG: 24, XK: 20,
};

const PHONE_LEN: Record<string, [number, number]> = {
  "1": [10, 10], "7": [10, 10], "20": [10, 10], "27": [9, 9], "30": [10, 10], "31": [9, 9], "32": [8, 9],
  "33": [9, 9], "34": [9, 9], "39": [6, 11], "41": [9, 9], "44": [9, 10], "45": [8, 8], "46": [7, 9],
  "47": [8, 8], "48": [9, 9], "49": [6, 13], "52": [10, 10], "55": [10, 11], "60": [9, 10], "61": [9, 9],
  "62": [8, 12], "63": [10, 10], "64": [8, 10], "65": [8, 8], "66": [8, 9], "81": [9, 10], "82": [8, 10],
  "84": [9, 10], "86": [10, 11], "90": [10, 10], "91": [10, 10], "92": [10, 10], "94": [9, 9],
  "234": [10, 10], "254": [9, 9], "353": [7, 9], "880": [10, 10], "965": [8, 8], "966": [9, 9],
  "971": [8, 9], "974": [8, 8],
};

const UPI_HANDLES = new Set([
  "abfspay", "airtel", "apl", "aubank", "axb", "axisb", "axisbank", "axl", "barodampay", "boi", "cboi", "citi",
  "citigold", "cnrb", "dbs", "dlb", "equitas", "fam", "fbl", "federal", "freecharge", "hdfcbank", "hsbc", "ibl",
  "icici", "idbi", "idfcbank", "idfcfirst", "ikwik", "indus", "jio", "jsb", "jupiteraxis", "kmbl", "kotak", "kvb",
  "mahb", "naviaxis", "okaxis", "okhdfcbank", "okicici", "oksbi", "paytm", "pingpay", "pnb", "postbank", "ptaxis",
  "pthdfc", "ptsbi", "ptyes", "rapl", "rbl", "sbi", "sc", "slice", "superyes", "tjsb", "timecosmos", "ubi",
  "unionbank", "upi", "waaxis", "wahdfcbank", "waicici", "wasbi", "yapl", "ybl", "yesbank", "yesbankltd", "yesg",
]);

// ------------------------------------------------------------ helpers

type Validator = (t: string, s: number, e: number, cfg: Config) => [number, number] | null;
const before = (t: string, i: number) => (i <= 0 ? -1 : t.charCodeAt(i - 1));
const at = (t: string, i: number) => (i < t.length ? t.charCodeAt(i) : -1);

/** Digits of t[s..e] and, per digit group, [index after group, digits so far]. */
function collectDigits(t: string, s: number, e: number): { d: number[]; groups: [number, number][] } {
  const d: number[] = [];
  const groups: [number, number][] = [];
  for (let i = s; i < e; i++) {
    const c = t.charCodeAt(i);
    if (isDigit(c)) {
      d.push(c - 48);
      if (i + 1 === e || !isDigit(t.charCodeAt(i + 1))) groups.push([i + 1, d.length]);
    }
  }
  return { d, groups };
}

function shrinkGroups(t: string, s: number, e: number, ok: (d: number[], end: number) => boolean): [number, number] | null {
  const { d, groups } = collectDigits(t, s, e);
  for (let g = groups.length - 1; g >= 0; g--) {
    const [end, n] = groups[g];
    if (ok(d.slice(0, n), end)) return [s, end];
  }
  return null;
}

const accept: Validator = (_t, s, e) => [s, e];

// ------------------------------------------------------------ validators

function cardPrefixOk(d: number[]): boolean {
  const two = d[0] * 10 + d[1];
  switch (d[0]) {
    case 4: case 5: case 6: return true;
    case 3: return two === 30 || (two >= 34 && two <= 39);
    case 2: { const four = d[0] * 1000 + d[1] * 100 + d[2] * 10 + d[3]; return four >= 2221 && four <= 2720; }
    case 8: return two === 81 || two === 82;
    default: return false;
  }
}

const card: Validator = (t, s, e) => {
  const b = before(t, s);
  if ((b === 46 || b === 47 || b === 45 || b === 95) && isDigit(before(t, s - 1))) return null;
  return shrinkGroups(t, s, e, (d, end) =>
    d.length >= 13 && d.length <= 19 && cardPrefixOk(d) && luhn(d) && !(at(t, end) === 46 && isDigit(at(t, end + 1))));
};

const aadhaar: Validator = (t, s, e) => {
  const { d } = collectDigits(t, s, e);
  if (d.length !== 12) return null;
  const seps: number[] = [];
  for (let i = s; i < e; i++) { const c = t.charCodeAt(i); if (!isDigit(c)) seps.push(c); }
  if (seps.length === 1 || (seps.length >= 2 && seps[0] !== seps[1])) return null;
  if (!verhoeff(d)) return null;
  const b = before(t, s), a = at(t, e);
  if (b === 45 || b === 46 || b === 47 || a === 45 || a === 47) return null;
  return [s, e];
};

const iban: Validator = (t, s, e) => {
  const len = IBAN_LEN[t.slice(s, s + 2)];
  if (!len) return null;
  let compact = "";
  let end = -1;
  for (let i = s; i < e; i++) {
    const ch = t[i];
    if (ch === " ") continue;
    compact += ch;
    if (compact.length === len) { end = i + 1; break; }
  }
  if (end < 0) return null;
  if (end !== e && t.charCodeAt(end) !== 32) return null;
  return ibanMod97(compact) === 1 ? [s, end] : null;
};

function trimLocalStart(t: string, s: number, atPos: number): number {
  while (s < atPos && ".-_%+".includes(t[s])) s++;
  return s;
}

const email: Validator = (t, s, e) => {
  const atPos = t.indexOf("@", s);
  if (atPos < 0 || atPos >= e) return null;
  s = trimLocalStart(t, s, atPos);
  if (s === atPos || t.charCodeAt(atPos - 1) === 46) return null;
  return [s, e];
};

const upi: Validator = (t, s, e, cfg) => {
  if (at(t, e) === 46 && isAlnum(at(t, e + 1))) return null;
  const atPos = t.indexOf("@", s);
  if (atPos < 0 || atPos >= e) return null;
  s = trimLocalStart(t, s, atPos);
  if (atPos - s < 2) return null;
  if (cfg.upiKnownHandlesOnly && !UPI_HANDLES.has(t.slice(atPos + 1, e).toLowerCase())) return null;
  return [s, e];
};

const digitsContinue = (t: string, e: number) => {
  const a = at(t, e);
  return (a === 45 || a === 46 || a === 47) && isDigit(at(t, e + 1));
};

const phoneIn: Validator = (t, s, e) => {
  if (digitsContinue(t, e)) return null;
  const b = before(t, s);
  const plus = t.charCodeAt(s) === 43;
  if (!plus && (b === 43 || b === 45 || b === 46 || b === 47 || b === 35)) return null;
  if (plus && b >= 0 && isAlnum(b)) return null;
  return [s, e];
};

const phoneE164: Validator = (t, s, e) => {
  if (isAlnum(before(t, s))) return null;
  return shrinkGroups(t, s, e, (d, end) => {
    if (d.length < 8 || d.length > 15 || digitsContinue(t, end)) return false;
    const digits = d.join("");
    for (let cc = 1; cc <= 3; cc++) {
      const r = PHONE_LEN[digits.slice(0, cc)];
      if (r) { const n = d.length - cc; return n >= r[0] && n <= r[1]; }
    }
    return true;
  });
};

const ipv4: Validator = (t, s, e) => {
  if (before(t, s) === 46 && isAlnum(before(t, s - 1))) return null;
  if (at(t, e) === 46 && isDigit(at(t, e + 1))) return null;
  for (const o of t.slice(s, e).split(".")) {
    if (o.length > 1 && o[0] === "0") return null;
    if (Number(o) > 255) return null;
  }
  return [s, e];
};

function ipv4Strict(s: string): boolean {
  const p = s.split(".");
  return p.length === 4 && p.every((o) => /^[0-9]{1,3}$/.test(o) && !(o.length > 1 && o[0] === "0") && Number(o) <= 255);
}

/** Same acceptance as Rust's `Ipv6Addr::from_str`. */
export function isIpv6(s: string): boolean {
  let str = s;
  const lastColon = s.lastIndexOf(":");
  const tail = s.slice(lastColon + 1);
  if (tail.includes(".")) {
    if (!ipv4Strict(tail)) return false;
    str = s.slice(0, lastColon + 1) + "0:0";
  }
  const dbl = str.indexOf("::");
  let groups: string[];
  if (dbl !== -1) {
    if (str.indexOf("::", dbl + 1) !== -1) return false;
    const l = str.slice(0, dbl), r = str.slice(dbl + 2);
    const left = l === "" ? [] : l.split(":");
    const right = r === "" ? [] : r.split(":");
    if (left.length + right.length > 7) return false;
    groups = left.concat(right);
  } else {
    groups = str.split(":");
    if (groups.length !== 8) return false;
  }
  return groups.every((g) => /^[0-9A-Fa-f]{1,4}$/.test(g));
}

const ipv6: Validator = (t, s, e) => {
  while (e > s && t.charCodeAt(e - 1) === 46) e--;
  const cand = t.slice(s, e);
  if (cand.length < 3) return null;
  let hasHex = false;
  for (let i = 0; i < cand.length; i++) if (isHex(cand.charCodeAt(i))) { hasHex = true; break; }
  if (!hasHex) return null;
  const bad = (c: number) => c >= 0 && (isAlnum(c) || c === 95 || c === 58);
  if (bad(before(t, s)) || bad(at(t, e))) return null;
  return isIpv6(cand) ? [s, e] : null;
};

// ------------------------------------------------------------ rules

interface Rule { kind: PiiType; re: RegExp; validate: Validator }

const RULES: Rule[] = [
  { kind: "CARD", re: /\b[0-9](?:[ -]?[0-9]){12,18}\b/g, validate: card },
  { kind: "AADHAAR", re: /\b[2-9][0-9]{3}[ -]?[0-9]{4}[ -]?[0-9]{4}\b/g, validate: aadhaar },
  { kind: "IBAN", re: /\b[A-Z]{2}[0-9]{2}(?: ?[A-Z0-9]){11,30}\b/g, validate: iban },
  { kind: "PAN", re: /\b[A-Z]{3}[ABCFGHJLPT][A-Z][0-9]{4}[A-Z]\b/g, validate: accept },
  { kind: "EMAIL", re: /[A-Za-z0-9._%+-]{1,64}@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,24}\b/g, validate: email },
  { kind: "PHONE", re: /(?:\+91[ -]?|\b91[ -]?|\b0|\b)[6-9][0-9]{4}[ -]?[0-9]{5}\b/g, validate: phoneIn },
  { kind: "PHONE", re: /\+[1-9][0-9]{0,14}(?:[ -]?[0-9]{1,5}){0,6}\b/g, validate: phoneE164 },
  { kind: "UPI", re: /[A-Za-z0-9._-]{2,64}@[A-Za-z][A-Za-z0-9]{1,63}\b/g, validate: upi },
  { kind: "IP", re: /\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b/g, validate: ipv4 },
  { kind: "IP", re: /[0-9A-Fa-f]{0,4}(?::[0-9A-Fa-f]{0,4}){2,7}(?:\.[0-9]{1,3}){0,3}/g, validate: ipv6 },
];

export function detect(text: string, cfg: Config = defaultConfig()): Match[] {
  const cands: Match[] = [];
  for (const rule of RULES) {
    if (!cfg.enabled.has(rule.kind)) continue;
    const re = rule.re;
    let pos = 0;
    while (pos < text.length) {
      re.lastIndex = pos;
      const m = re.exec(text);
      if (!m) break;
      const s = m.index, e = s + m[0].length;
      const v = rule.validate(text, s, e, cfg);
      if (v && v[1] > v[0]) {
        cands.push({ kind: rule.kind, start: v[0], end: v[1] });
        pos = v[1];
      } else {
        pos = s + 1;
      }
    }
  }
  return resolveOverlaps(cands);
}

export function resolveOverlaps(c: Match[]): Match[] {
  c.sort((a, b) => a.start - b.start || b.end - a.end);
  const out: Match[] = [];
  let i = 0;
  while (i < c.length) {
    let j = i + 1;
    let clusterEnd = c[i].end;
    while (j < c.length && c[j].start < clusterEnd) { clusterEnd = Math.max(clusterEnd, c[j].end); j++; }
    if (j - i === 1) out.push(c[i]);
    else {
      const cluster = c.slice(i, j).sort((a, b) =>
        (b.end - b.start) - (a.end - a.start) || PRIORITY[a.kind] - PRIORITY[b.kind] || a.start - b.start);
      const kept: Match[] = [];
      for (const m of cluster) if (kept.every((k) => m.end <= k.start || m.start >= k.end)) kept.push(m);
      kept.sort((a, b) => a.start - b.start);
      out.push(...kept);
    }
    i = j;
  }
  return out;
}

// ------------------------------------------------------------ session

export interface Entity { kind: PiiType; start: number; end: number; placeholder: string }
export interface Redaction { text: string; entities: Entity[] }

const KIND_ALT = KINDS.join("|");
const TOKEN_RE = new RegExp(`\\[[ \\t]*(${KIND_ALT})[ _-]?([0-9]{1,9})[ \\t]*\\]|\\b(${KIND_ALT})_([0-9]{1,9})\\b\\]?`, "gi");

export class Session {
  private forward = new Map<string, string>();
  private reverse = new Map<string, string>();
  private counters = new Map<PiiType, number>();
  private cfg: Config;
  constructor(cfg: Config = defaultConfig()) { this.cfg = cfg; }

  get size() { return this.reverse.size; }

  redact(text: string): Redaction {
    const matches = detect(text, this.cfg);
    let out = "";
    let last = 0;
    const entities: Entity[] = [];
    for (const m of matches) {
      out += text.slice(last, m.start);
      const value = text.slice(m.start, m.end);
      let token = this.forward.get(value);
      if (!token) {
        const n = (this.counters.get(m.kind) ?? 0) + 1;
        this.counters.set(m.kind, n);
        token = `${m.kind}_${n}`;
        this.forward.set(value, token);
        this.reverse.set(token, value);
      }
      const placeholder = `[${token}]`;
      out += placeholder;
      entities.push({ kind: m.kind, start: m.start, end: m.end, placeholder });
      last = m.end;
    }
    out += text.slice(last);
    return { text: out, entities };
  }

  restore(text: string): string {
    if (this.reverse.size === 0) return text;
    return text.replace(TOKEN_RE, (whole, k1, n1, k2, n2) => {
      const key = `${(k1 ?? k2).toUpperCase()}_${parseInt(n1 ?? n2, 10)}`;
      return this.reverse.get(key) ?? whole;
    });
  }

  clear() { this.forward.clear(); this.reverse.clear(); this.counters.clear(); }
}
