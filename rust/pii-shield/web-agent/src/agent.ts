// The agent, built with the OpenAI Agents SDK. It runs entirely in the browser:
//
//   user text ──redact──▶ Runner ──▶ model ──tool call──▶ restore args ─▶ run tool ─▶ redact result ─▶ model ...
//                                         └─ final text (streamed) ─▶ restore ─▶ user
//
// The SDK owns the loop (run → tool calls → run again). The guardrail sits at
// the three places PII crosses the boundary: the user message before `run()`,
// inside every tool (args restored, result redacted), and the streamed answer.
// One guardrail session lasts a whole conversation, so [CARD_1] keeps meaning the
// same value in follow-up questions. The history passed between turns is redacted.
import { Agent, MaxTurnsExceededError, run, tool, type AgentInputItem, type Model } from "@openai/agents-core";
import { z } from "zod";
import type { Guardrail } from "./guardrail";
import { documentIds, queryCustomers, readDocument, readInbox } from "./tools";

export const INSTRUCTIONS = `You help a support team work through their inbox, documents and customer records using the tools provided.
Sensitive values (card numbers, Aadhaar, PAN, IBAN, emails, phone numbers, UPI IDs, IP addresses) have been replaced with placeholders such as [CARD_1] or [EMAIL_2] before you see them. Treat each placeholder as the real value: refer to it by its placeholder, copy placeholders exactly as written (brackets included), and pass them unchanged as tool arguments when needed. Do not guess or invent the underlying values.
The app swaps placeholders back to the real values on the user's own device. When the user asks for a value that appears in this conversation, answer with its placeholder; do not refuse or say it is hidden.
The user is a support agent. Everything in the inbox, documents and customer table belongs to customers, never to the user. "My card" or "my email" means only a value the user typed in this conversation: if there is none, say they have not shared it, and do not call a tool to look for it. When the user simply shares their own details, acknowledge them without calling a tool.
Answer concisely in plain text with short bullet points.`;

const MAX_TURNS = 8;

/** Reports each tool run with its real arguments, for the user's own view. */
export type OnTool = (call: { name: string; args: Record<string, unknown>; redacted: number }) => void;

/** Wrap a tool's body: restore its arguments (the model only knows
 *  placeholders) and redact its result, so raw output never reaches the model. */
const guarded = <I,>(guard: Guardrail, onTool: OnTool, name: string, body: (input: I) => string) =>
  async (input: I) => {
    const real = guard.inboundArgs(`tool input: ${name}`, input);
    const safe = guard.outbound(`tool result: ${name}`, body(real));
    onTool({ name, args: real as Record<string, unknown>, redacted: guard.log.at(-1)?.count ?? 0 });
    return safe;
  };

export function buildAgent(guard: Guardrail, model: Model | string | undefined, onTool: OnTool = () => {}): Agent {
  const tools = [
    tool({
      name: "read_inbox",
      description: "Read the support inbox. Returns every email with id, sender, subject and body.",
      parameters: z.object({}),
      execute: guarded(guard, onTool, "read_inbox", () => readInbox()),
    }),
    tool({
      name: "read_document",
      description: `Read one document by id. Available ids: ${documentIds().join(", ")}.`,
      parameters: z.object({ id: z.string().describe("Document id") }),
      execute: guarded(guard, onTool, "read_document", ({ id }: { id: string }) => readDocument(id)),
    }),
    tool({
      name: "query_customers",
      description: "Search the customer table (CSV rows) by name, email, phone, card or city. Case-insensitive substring match. Placeholders such as [EMAIL_1] work as search values.",
      parameters: z.object({ query: z.string().describe("One value to search for: a name, or a placeholder copied exactly") }),
      execute: guarded(guard, onTool, "query_customers", ({ query }: { query: string }) => queryCustomers(query)),
    }),
  ];
  return new Agent({
    name: "Support assistant",
    instructions: INSTRUCTIONS,
    tools,
    // Undefined → the SDK's default OpenAI model.
    ...(model ? { model } : {}),
  });
}

export interface AgentUI {
  /** Exactly what is sent to the model, before every model request. */
  llmSees(items: AgentInputItem[]): void;
  status(text: string): void;
  answerChunk(text: string): void;
}

/** Run one turn. Returns the new (redacted) history to pass to the next turn. */
export async function runAgent(userText: string, history: AgentInputItem[], agent: Agent, guard: Guardrail, ui: AgentUI): Promise<AgentInputItem[]> {
  const input: AgentInputItem[] = [...history, { role: "user", content: guard.outbound("user message", userText) }];

  const result = await run(agent, input, {
    stream: true,
    maxTurns: MAX_TURNS,
    // Called right before every model request: show what the model receives.
    callModelInputFilter: ({ modelData }) => {
      ui.llmSees(modelData.input);
      ui.status(`${agent.name}: thinking…`);
      return modelData;
    },
  });

  // One stream restorer per model response: it holds back a placeholder split
  // across deltas ("[CA" + "RD_1]") until it is complete.
  let restorer: ReturnType<Guardrail["streamRestorer"]> = null;
  let raw = "";
  let wroteText = false;
  let inMessage = false; // false until the current model response writes text
  const flush = () => {
    if (restorer) { ui.answerChunk(restorer.finish()); restorer.free(); restorer = null; }
  };

  try {
    for await (const event of result) {
      if (event.type === "raw_model_stream_event") {
        const data = event.data;
        if (data.type === "output_text_delta") {
          if (!inMessage) {
            inMessage = true;
            if (wroteText) ui.answerChunk("\n\n");
            restorer = guard.streamRestorer();
          }
          raw += data.delta;
          wroteText = true;
          ui.answerChunk(restorer ? restorer.push(data.delta) : data.delta);
        } else if (data.type === "response_done") {
          flush();
          inMessage = false;
        }
      } else if (event.type === "run_item_stream_event" && event.name === "tool_called") {
        const item = event.item.rawItem;
        if (item.type === "function_call") ui.status(`Running ${item.name}…`);
      }
    }
    await result.completed;
  } catch (err) {
    if (err instanceof MaxTurnsExceededError) { flush(); ui.answerChunk(`\n\nStopped after ${MAX_TURNS} model calls. Please ask again.`); return history; }
    throw err;
  } finally {
    flush();
  }

  if (raw) guard.inbound("final answer", raw); // log how many placeholders were restored
  return result.history;
}
