# pii-shield

One Rust crate that detects, redacts and restores PII, so it never reaches an LLM. The same code runs natively and in the browser (WebAssembly).

```
user / tool output ──redact──▶ LLM sees [CARD_1], [EMAIL_2] … ──restore──▶ user sees real values
```

| PII type | Detection | Validation |
| --- | --- | --- |
| Card number | 13–19 digits, spaces or dashes | Luhn + issuer prefix |
| Aadhaar | 12 digits, `XXXX XXXX XXXX` | Verhoeff; cannot start with 0 or 1 |
| PAN | `ABCPE1234F` | Holder-type letter in position 4 |
| IBAN | Country + check digits + BBAN, compact or grouped | Country length + mod-97 |
| Email | Standard pattern | – |
| Phone | Indian (+91 / 0 / bare, starting 6–9) and E.164 | Length per country code |
| UPI ID | `name@bank` | Known handle list (configurable) |
| IP address | IPv4 / IPv6 | Octet range / full IPv6 parse |

All regexes use the `regex` crate (linear time: no ReDoS on hostile input).

## Repo layout

```
crates/pii-core/    pure Rust: detectors, validators, session, restore (no platform code)
crates/pii-wasm/    wasm-bindgen wrapper → npm package "pii-shield" (pkg/)
crates/pii-bench/   synthetic data generator, accuracy scorer, criterion benches
web-agent/          Vite + TS agent demo (OpenAI Agents SDK): every LLM call and tool result goes through the guardrail
bench-js/           TypeScript port of the same rules + Node/browser benchmark harness
testdata/           synthetic data only (generated into testdata/generated/)
results/            benchmark and accuracy output; see results/RESULTS.md
```

## Use it

### Rust

```rust
use pii_core::Session;

let mut s = Session::new();
let r = s.redact("Charge 4111 1111 1111 1111 and mail asha@example.com");
assert_eq!(r.text, "Charge [CARD_1] and mail [EMAIL_1]");
// LLMs mangle placeholders; restore tolerates it.
assert_eq!(s.restore("Charged CARD_1, receipt to [email 1]"),
           "Charged 4111 1111 1111 1111, receipt to asha@example.com");

// Streaming: placeholders split across chunks are held back.
let mut sr = s.stream_restorer();
let mut out = sr.push(&s, "Charged [CA");
out += &sr.push(&s, "RD_1] ok");
out += &sr.finish(&s);
```

The mapping lives in memory only and is overwritten with zeros when the session is dropped or cleared.

### JavaScript (WASM)

```ts
import init, { Session } from "pii-shield";
await init();
const s = new Session();
const { text, entities } = s.redact("Call +91 98765 43210");   // entities: { type, start, end, placeholder }[] (UTF-16 offsets)
s.restore("Calling [PHONE_1] now");
const sr = s.streamRestorer(); sr.push("[PHO"); sr.push("NE_1]"); sr.finish();
s.free(); // zero the mapping
```

Options: `new Session({ types: ["CARD", "EMAIL"], upiKnownHandlesOnly: false })`.

## Run the web demo

You only need Node.js 22.12 or newer. The built guardrail is included in `pkg/`.

```bash
cd web-agent && ./run.sh   # http://localhost:5173
```

## Build and test everything

Prerequisites: Rust (stable), `rustup target add wasm32-unknown-unknown`, `cargo install wasm-pack`, Node 24+.

```bash
cargo test -p pii-core --release          # unit, integration and property tests
./scripts/build-wasm.sh                   # pkg/ (size build) and pkg-speed/
cd web-agent && npm install && npm run dev   # demo at http://localhost:5173
```

The agent is built with the OpenAI Agents SDK (`@openai/agents-core`): the SDK runs the loop, every tool restores its arguments and redacts its result, and the streamed answer is restored on the way back. The chat remembers earlier turns: placeholders keep their meaning until you start a new conversation, which wipes the mapping. The side panel shows exactly what the model received and replied.

To use OpenAI, copy `web-agent/.env.example` to `web-agent/.env`, set `OPENAI_API_KEY` (and optionally `OPENAI_MODEL`), and restart the dev server. The dev server adds the key to requests, so it never reaches the browser. Without a key, the agent uses a free offline mock model; the static build always does. SDK tracing is turned off. `npm run build` produces a static site in `web-agent/dist/` for GitHub Pages, Cloudflare Pages or Vercel.

## Reproduce the numbers

```bash
cargo run -p pii-bench --release --bin gen        # writes testdata/generated/ (deterministic seeds)
cargo run -p pii-bench --release --bin accuracy   # precision/recall per type → results/accuracy-rust.*
cargo run -p pii-bench --release --bin speed      # native throughput → results/speed-native.json
cargo bench -p pii-bench                          # criterion (detect / redact / restore)
cd bench-js && npm install
node src/parity.ts            # TS port and WASM must find identical spans
node src/bench-node.ts        # Node: JS vs WASM
node src/run-browsers.ts chrome   # headless Chrome (set CHROME_PATH)
node src/run-manual.ts firefox    # opens the page in Firefox (any browser: run-manual.ts <name> <App>)
node src/report.ts            # → results/RESULTS.md
```

## Limits

- Names and postal addresses are **not** detected (no NER). Treat this as a guardrail for structured identifiers, not full anonymisation.
- Formats outside the table above (dotted cards, `(415) 555-2671`, `name [at] example [dot] com`, lower-case PAN/IBAN) are missed; see the hard corpus in `results/RESULTS.md`.
- Text that already contains a placeholder-like string (`[CARD_1]`) cannot round-trip exactly once that token exists in the session.
- Zeroing is best-effort: values that passed through freed heap buffers or JS strings are outside our control.
