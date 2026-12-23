// Two model backends for the same Agent:
//  - MockModel (used when there is no key): implements the Agents SDK `Model` interface. It is
//    deterministic, free and offline, and only ever sees what the guardrail
//    lets through, exactly like a real model would.
//  - openAIModel(): the Responses API, through the dev server's proxy that
//    holds the key from .env. Only redacted text is sent.
import {
  Usage, setTracingDisabled,
  type AgentInputItem, type AgentOutputItem, type Model, type ModelRequest, type ModelResponse, type StreamEvent, type StreamEventResponseCompleted,
} from "@openai/agents-core";
import { OpenAIProvider } from "@openai/agents-openai";
import OpenAI from "openai";

// The SDK exports traces to OpenAI by default. Traces would carry only
// redacted text, but this demo sends nothing beyond the model calls.
setTracingDisabled(true);

// ----------------------------------------------------------------- OpenAI

/** OpenAI through the dev server, which adds OPENAI_API_KEY from .env.
 *  The key itself never reaches the browser. */
export async function openAIModel(): Promise<Model> {
  const client = new OpenAI({
    apiKey: "set-by-dev-server",
    baseURL: new URL("/openai/v1", location.origin).href,
    dangerouslyAllowBrowser: true,
  });
  return new OpenAIProvider({ openAIClient: client }).getModel(__OPENAI_MODEL__ || undefined);
}

// ----------------------------------------------------------------- Mock

const PLACEHOLDER = /\[[A-Z]+_\d+\]/g;
const KIND_WORDS: [kind: string, name: string, words: RegExp][] = [
  ["CARD", "card number", /\bcard\b/], ["AADHAAR", "Aadhaar number", /\baadhaar\b/], ["PAN", "PAN", /\bpan\b/],
  ["IBAN", "IBAN", /\biban\b/], ["EMAIL", "email", /\be-?mail\b/], ["PHONE", "phone number", /\b(phone|mobile)\b/],
  ["UPI", "UPI ID", /\bupi\b/], ["IP", "IP address", /\bip\b/],
];
let seq = 0;

const textOf = (content: unknown): string => {
  if (typeof content === "string") return content;
  if (Array.isArray(content)) return content.map(textOf).join("");
  if (content && typeof content === "object" && "text" in content) return String((content as { text: unknown }).text);
  return "";
};

/** A scripted "model". It picks tools from keywords, then summarises the tool
 *  results it was given. It writes some placeholders the way real models
 *  sometimes mangle them (CARD_3, [card 4]) to exercise the tolerant restore. */
export class MockModel implements Model {
  async getResponse(request: ModelRequest): Promise<ModelResponse> {
    await new Promise((r) => setTimeout(r, 250)); // feel like a network call
    return { usage: new Usage(), output: this.respond(request.input), responseId: `mock_${++seq}` };
  }

  /** Streams the text in small random chunks, so placeholders get split
   *  across deltas ("[CA" + "RD_1]") the way they do with a real model. */
  async *getStreamedResponse(request: ModelRequest): AsyncIterable<StreamEvent> {
    const response = await this.getResponse(request);
    yield { type: "response_started" };
    for (const item of response.output) {
      if (item.type !== "message") continue;
      const text = textOf(item.content);
      for (let i = 0; i < text.length; ) {
        const n = 3 + Math.floor(Math.random() * 6);
        yield { type: "output_text_delta", delta: text.slice(i, i + n) };
        i += n;
        await new Promise((r) => setTimeout(r, 8));
      }
    }
    yield {
      type: "response_done",
      response: { id: response.responseId!, usage: { inputTokens: 0, outputTokens: 0, totalTokens: 0 }, output: response.output as StreamEventResponseCompleted["response"]["output"] },
    };
  }

  private respond(input: string | AgentInputItem[]): AgentOutputItem[] {
    const items: AgentInputItem[] = typeof input === "string" ? [{ role: "user", content: input }] : input;
    let lastUser = items.length - 1;
    while (lastUser >= 0 && !("role" in items[lastUser] && (items[lastUser] as { role: string }).role === "user")) lastUser--;
    const results = items.slice(lastUser + 1).filter((i) => i.type === "function_call_result");
    if (results.length) return [message(this.summarise(results.map((r) => textOf("output" in r ? r.output : ""))))];

    const said = textOf(lastUser >= 0 ? (items[lastUser] as { content: unknown }).content : "");
    const q = said.replace(PLACEHOLDER, " ").toLowerCase();
    const calls: AgentOutputItem[] = [];
    const use = (name: string, args: Record<string, unknown>) =>
      calls.push({ type: "function_call", callId: `call_mock_${++seq}`, name, arguments: JSON.stringify(args), status: "completed" });
    if (/\b(inbox|emails|mails|tickets?)\b/.test(q)) use("read_inbox", {});
    if (/\b(statement|bank|transactions?)\b/.test(q)) use("read_document", { id: "stmt-2026-11" });
    if (/\b(claim|form|medical|health)\b/.test(q)) use("read_document", { id: "form-claim-77" });
    const cust = q.match(/customers? (?:named |called )?([a-z]+)/);
    const value = said.match(PLACEHOLDER)?.[0] ?? said.match(/[^\s@]+@[^\s@]+/)?.[0]; // the second form only when redaction is off
    if (value && /\b(customers?|look ?up|find)\b/.test(q)) use("query_customers", { query: value });
    else if (cust) use("query_customers", { query: cust[1] });
    if (!calls.length) return [message(this.chat(said, q, items.slice(0, lastUser)))];
    return calls;
  }

  /** No tool needed: note values the user shares, or recall ones seen earlier. */
  private chat(said: string, q: string, earlier: AgentInputItem[]): string {
    const shared = [...new Set(said.match(PLACEHOLDER) ?? [])];
    if (shared.length) return `Thanks, I've noted ${shared.join(", ")}. Ask me about ${shared.length > 1 ? "them" : "it"} any time in this chat.`;

    const raw = said.match(/\d(?:[ -]?\d){9,18}|[^\s@]+@[^\s@]+/g);
    if (raw) return `I received these real values, with no placeholders: ${raw.join(", ")}.`;

    const wanted = KIND_WORDS.filter(([, , re]) => re.test(q));
    if (wanted.length) {
      const texts = earlier.filter((i) => "role" in i && i.role === "user").map((i) => textOf((i as { content: unknown }).content));
      return wanted.map(([kind, name]) => {
        const seen = [...new Set(texts.flatMap((t) => t.match(PLACEHOLDER) ?? []))].filter((p) => p.startsWith(`[${kind}_`));
        return seen.length ? `Your ${name} is ${seen.join(", ")}.` : `You haven't shared a value I can recognise as your ${name} in this chat.`;
      }).join("\n");
    }
    return "I'm the offline mock model, so I only follow a few scripts: share a card, email or phone number and ask for it back, or ask about the inbox, the bank statement, the claim form, or customers by name. Pick OpenAI above for real answers.";
  }

  private summarise(outputs: string[]): string {
    let n = 0;
    const mangle = (p: string) => {
      n++;
      const [, kind, num] = p.match(/\[([A-Z]+)_(\d+)\]/)!;
      if (n % 5 === 0) return `[${kind.toLowerCase()} ${num}]`;
      if (n % 4 === 0) return `${kind}_${num}`;
      return p;
    };
    const lines: string[] = [];
    for (const text of outputs) {
      const chunks = text.split(/\n\n|\n(?=\d{4},)/).filter((c) => c.trim() && !c.startsWith("id,name")).slice(0, 25);
      for (const c of chunks) {
        const title = c.match(/Subject: (.*)/)?.[1] ?? c.match(/^\d{4},([^,]+)/)?.[1] ?? c.split("\n")[0].slice(0, 60);
        const ph = [...new Set(c.match(PLACEHOLDER) ?? [])];
        lines.push(ph.length
          ? `- ${title}: involves ${ph.map(mangle).join(", ")}`
          : `- ${title}: (no placeholders; any personal data here was visible to me)`);
      }
    }
    return `Here is a summary of what the tools returned:\n${lines.join("\n")}`;
  }
}

const message = (text: string): AgentOutputItem => ({
  type: "message", role: "assistant", status: "completed", id: `msg_mock_${++seq}`,
  content: [{ type: "output_text", text }],
});
