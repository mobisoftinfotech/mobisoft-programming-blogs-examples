# A Rust guardrail for AI agents

Demo: PII is redacted from every tool call, so the LLM never sees card numbers, emails, phones or ID numbers. Tools and the user still get the real values.

You need Node.js 22.12 or newer. On Windows, use WSL or Git Bash.

```bash
./run.sh        # http://localhost:5173
```

It runs offline with a mock model. For OpenAI, set `OPENAI_API_KEY` in `.env` and restart.

The guardrail is already built in `../pkg`, so you do not need Rust to run the demo.

## Change the Rust guardrail

The detection rules are in `../crates/pii-core/src`. To change them:

1. Install [Rust](https://rustup.rs), then the build tools:

   ```bash
   rustup target add wasm32-unknown-unknown
   cargo install wasm-pack
   ```

2. Edit the code, then test and rebuild it from the repository's top folder:

   ```bash
   cargo test -p pii-core --release
   ./scripts/build-wasm.sh
   ```

3. Restart `./run.sh` and reload the page.

## Two-minute demo

1. Send "Look up the customer with email rahul.rao@example.com". This one request shows the whole idea:

   | Step | Value |
   | --- | --- |
   | You type | `rahul.rao@example.com` |
   | LLM calls the tool with | `query_customers({"query":"[EMAIL_1]"})` |
   | Tool runs on your device with | `rahul.rao@example.com` |
   | LLM receives the result as | `1002,Rahul Rao,[EMAIL_1],[PHONE_1],[CARD_1],…` |
   | You see | the real values, restored |

2. Send "Summarise the inbox and flag anything urgent" to see a large tool result redacted.
3. Send your own card number, then ask "What is my card number?". The mapping lasts for the whole chat.
4. Turn Redaction off and repeat step 1. The leaked values show in red.

## Use the guardrail in another agent

```ts
import init, { Session } from "pii-shield";
await init();
const session = new Session(undefined);        // one per conversation

const safe = session.redactText(userMessage);  // also redact every tool result
const reply = await callYourLlm(safe);         // any provider
show(session.restore(reply));                  // also restore tool arguments

session.free();                                // wipe the values when the chat ends
```

`src/guardrail.ts` wraps this with logging; `src/agent.ts` shows it with tools and streaming.

## Limits

Names and postal addresses are not detected, so the LLM does see them. The key stays on the dev server; the static build (`npm run build`) has no server, so it always uses the mock model.
