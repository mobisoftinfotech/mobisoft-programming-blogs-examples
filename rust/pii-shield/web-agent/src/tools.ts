// Mock tools over synthetic data, as plain functions. They run in the browser;
// agent.ts wraps them as Agents SDK function tools behind the guardrail, so
// their raw output never reaches the model.
import { customersCsv, documents, inbox, type Email } from "./data";

let currentInbox: Email[] = inbox;
export const setInbox = (emails: Email[]) => { currentInbox = emails; };

export const documentIds = () => Object.keys(documents);

export function readInbox(): string {
  return currentInbox.map((e) => `#${e.id} From: ${e.from}\nSubject: ${e.subject}\n${e.body}`).join("\n\n");
}

export function readDocument(id: string): string {
  return documents[id] ?? `No document with id ${JSON.stringify(id)}. Available: ${documentIds().join(", ")}`;
}

export function queryCustomers(query: string): string {
  const q = query.trim().toLowerCase();
  const [header, ...rows] = customersCsv.split("\n");
  const hits = rows.filter((r) => r.toLowerCase().includes(q));
  return hits.length ? [header, ...hits].join("\n") : `No customers matching ${JSON.stringify(query)}`;
}
