import type { AgentInputItem, Model } from "@openai/agents-core";
import { detect } from "pii-shield";
import { buildAgent, INSTRUCTIONS, runAgent } from "./agent";
import { largeInbox } from "./data";
import { Guardrail, loadGuardrail, type LogEntry } from "./guardrail";
import { MockModel, openAIModel } from "./models";
import { readInbox, setInbox } from "./tools";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);

// Created once the WASM module has loaded (see bottom).
let guard: Guardrail;
let busy = false;
let turn = 0;
/** The conversation as the model knows it (redacted). Sent again on every turn. */
let history: AgentInputItem[] = [];

const KINDS = "CARD|AADHAAR|IBAN|PAN|EMAIL|PHONE|UPI|IP";
const TOKEN = new RegExp(`\\[ *(?:${KINDS})[ _-]?\\d+ *\\]|\\b(?:${KINDS})_\\d+\\b`, "gi");

/** Highlight placeholders (redacted) or raw PII (leaking) in text the LLM sees. */
function highlight(text: string): string {
  if (guard.enabled) return esc(text).replace(TOKEN, (m) => `<mark>${m}</mark>`);
  const found = detect(text, undefined) as { start: number; end: number }[];
  let out = "", last = 0;
  for (const f of found) { out += esc(text.slice(last, f.start)) + `<mark class="leak">${esc(text.slice(f.start, f.end))}</mark>`; last = f.end; }
  return out + esc(text.slice(last));
}

const textOf = (content: unknown): string =>
  typeof content === "string" ? content
  : Array.isArray(content) ? content.map((c) => (c && typeof c === "object" && "text" in c ? String(c.text) : "")).join("")
  : content && typeof content === "object" && "text" in content ? String((content as { text: unknown }).text) : "";

const add = (parent: HTMLElement, html: string) => {
  parent.insertAdjacentHTML("beforeend", html);
  return parent.lastElementChild as HTMLElement;
};
const toEnd = (el: HTMLElement) => { el.scrollTop = el.scrollHeight; };

/** One item in the "What the LLM sees" panel. */
function block(dir: "out" | "in", label: string, text: string): string {
  const arrow = dir === "out" ? "→" : "←";
  return `<div class="msg ${dir}"><div class="role">${arrow} ${esc(label)}</div><pre>${highlight(text)}</pre></div>`;
}

function itemBlock(it: AgentInputItem): string {
  if (it.type === "function_call") return block("in", "LLM asked for a tool", `${it.name}(${it.arguments})`);
  if (it.type === "function_call_result") return block("out", `Tool result sent to LLM: ${it.name}`, textOf(it.output));
  if ("role" in it) {
    const text = textOf(it.content);
    if (!text) return "";
    return it.role === "user" ? block("out", "Your message, as sent to LLM", text) : block("in", "LLM replied", text);
  }
  return "";
}

function renderLog(e: LogEntry) {
  const types = Object.entries(e.types).map(([k, v]) => `${k} ${v}`).join(", ");
  const verb = e.leaked ? `<span class="bad">Guardrail off: ${e.count} items leaked</span>`
    : e.step.startsWith("tool input") || e.step === "final answer" ? `<span class="ok">Restored ${e.count} placeholders</span>`
    : `<span class="ok">Redacted ${e.count} items</span>`;
  add($("log"), `<div class="entry"><b>${esc(e.step)}</b>: ${verb} in <b>${e.ms.toFixed(2)} ms</b>${types ? ` <span class="types">(${esc(types)})</span>` : ""}</div>`);
}

const model = async (): Promise<Model> =>
  $<HTMLSelectElement>("mode").value === "openai" ? openAIModel() : new MockModel();

/** Controls that would change the conversation under a running turn are locked. */
function setBusy(on: boolean) {
  busy = on;
  for (const id of ["send", "mode", "redact", "large", "reset"]) $<HTMLButtonElement>(id).disabled = on;
}

const STARTERS = [
  "Look up the customer with email rahul.rao@example.com",
  "My card is 4111 1111 1111 1111 and my email is asha@example.com",
  "Summarise the inbox and flag anything urgent",
  "Review the November bank statement for suspicious transactions",
];

/** Forget the chat and wipe the placeholder ↔ value mapping (zeroed in WASM memory). */
function newConversation(status = "New conversation. Earlier values were wiped from memory.") {
  guard.reset();
  history = [];
  turn = 0;
  $("chat").innerHTML = `<div class="welcome"><h2>Every tool call passes through a Rust guardrail</h2>
    <p>The LLM works with placeholders. Tools and you get the real values. The panel shows exactly what the model received.</p>
    <div class="starters">${STARTERS.map((q) => `<button type="button">${esc(q)}</button>`).join("")}</div></div>`;
  $("llm").innerHTML = `<p class="empty">Messages to and from the model will appear here.</p>`;
  $("log").innerHTML = "";
  $("status").textContent = status;
}

async function ask(q: string) {
  q = q.trim();
  if (busy || !q) return;
  setBusy(true);
  $<HTMLInputElement>("prompt").value = "";
  if (turn === 0) { $("chat").innerHTML = ""; $("llm").innerHTML = ""; }
  turn++;

  const mine = add($("chat"), `<div class="row user"><div class="bubble"></div></div>`);
  mine.firstElementChild!.textContent = q;
  const answer = add($("chat"), `<div class="row bot"><div class="bubble pending"></div></div>`).firstElementChild as HTMLElement;
  toEnd($("chat"));

  const trace = add($("llm"), `<div class="turn"><h3>Turn ${turn}</h3><div class="items"></div></div>`);
  const items = trace.querySelector<HTMLElement>(".items")!;
  let shown = history.length; // earlier turns are already on screen
  const showNew = (all: AgentInputItem[]) => {
    for (const it of all.slice(shown)) add(items, itemBlock(it) || "<span hidden></span>");
    shown = Math.max(shown, all.length);
    toEnd($("llm"));
  };

  let full = "";
  guard.onLog = (e) => {
    renderLog(e);
    if (e.step !== "user message" || !e.count) return;
    const n = `${e.count} value${e.count === 1 ? "" : "s"}`;
    add(mine, `<div class="note${e.leaked ? " bad" : ""}">${e.leaked ? `${n} sent to the LLM unprotected` : `${n} hidden from the LLM`}</div>`);
  };
  try {
    const agent = buildAgent(guard, await model(), ({ name, args, redacted }) => {
      const values = Object.values(args).map(String).join(", ");
      const result = guard.enabled ? `${redacted} redacted in the result` : `${redacted} leaked in the result`;
      answer.parentElement!.insertAdjacentHTML("beforebegin",
        `<div class="tool"><b>${esc(name)}</b>${values ? ` ran on your device with <span>${esc(values)}</span>` : " ran on your device"}<br><i class="${guard.enabled ? "" : "bad"}">${result}</i></div>`);
      toEnd($("chat"));
    });
    history = await runAgent(q, history, agent, guard, {
      llmSees: (sent) => {
        showNew(sent);
        full = [`system: ${INSTRUCTIONS}`, ...sent.map((i) => JSON.stringify(i, null, 1))].join("\n\n");
      },
      status: (t) => { $("status").textContent = t; },
      answerChunk: (t) => { answer.classList.remove("pending"); answer.textContent += t; toEnd($("chat")); },
    });
    showNew(history);
    $("status").textContent = guard.enabled
      ? `${guard.size} real value${guard.size === 1 ? "" : "s"} held in this tab's memory so replies can be restored. New conversation wipes them.`
      : "Redaction is off: the model received the real values.";
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err);
    answer.classList.add("error");
    answer.textContent += `${answer.textContent ? "\n\n" : ""}Error: ${msg}`;
    $("status").textContent = "That message failed and is not part of the conversation. You can send it again.";
  } finally {
    if (full) add(trace, `<details><summary>Full last request, including earlier turns</summary><pre>${highlight(full)}</pre></details>`);
    answer.classList.remove("pending");
    setBusy(false);
    toEnd($("chat"));
    toEnd($("llm"));
    $("prompt").focus();
  }
}

await loadGuardrail();
guard = new Guardrail();
guard.onLog = renderLog;
const openaiOption = $("mode").querySelector<HTMLOptionElement>('[value="openai"]')!;
openaiOption.disabled = !__HAS_OPENAI_KEY__;
openaiOption.textContent = __HAS_OPENAI_KEY__ ? `OpenAI${__OPENAI_MODEL__ ? ` (${__OPENAI_MODEL__})` : ""}` : "OpenAI (no key in .env)";
$<HTMLSelectElement>("mode").value = __HAS_OPENAI_KEY__ ? "openai" : "mock";
newConversation(__HAS_OPENAI_KEY__ ? "Ready. Redaction runs in this browser tab." : "Ready with the offline mock model. Add OPENAI_API_KEY to .env to use OpenAI.");
setBusy(false);

$("ask").addEventListener("submit", (e) => { e.preventDefault(); ask($<HTMLInputElement>("prompt").value); });
$("chat").addEventListener("click", (e) => {
  const b = (e.target as HTMLElement).closest(".starters button");
  if (b) ask(b.textContent!);
});
$("mode").addEventListener("change", () => {
  newConversation("Model changed, so a new conversation was started.");
});
// The history is resent every turn. Switching mid-chat could resend raw text
// after redaction is turned back on, so the switch always starts afresh.
$("redact").addEventListener("change", () => {
  guard.enabled = $<HTMLInputElement>("redact").checked;
  newConversation(`Redaction ${guard.enabled ? "on" : "off: real values will reach the model"}. A new conversation was started.`);
});
$("reset").addEventListener("click", () => newConversation());
$("large").addEventListener("click", () => {
  const emails = largeInbox(5000);
  setInbox(emails);
  const text = readInbox();
  newConversation();
  const t0 = performance.now();
  guard.outbound(`large inbox: ${emails.length.toLocaleString()} emails, ${(text.length / 1e6).toFixed(2)} MB`, text);
  const ms = performance.now() - t0;
  guard.reset();
  $("status").textContent = `Loaded ${emails.length.toLocaleString()} emails in a new conversation. The guardrail ran at ${(text.length / 1048576 / (ms / 1000)).toFixed(1)} MiB/s. Ask about the inbox to use it.`;
});
