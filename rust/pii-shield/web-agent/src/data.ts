// Synthetic data for the mock tools. Every name, number and address here is
// fake; card and Aadhaar numbers are random with valid checksums so the
// guardrail treats them like real ones.

let seed = 20261221;
const rand = () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
const pick = <T,>(a: T[]) => a[Math.floor(rand() * a.length)];
const digits = (n: number) => Array.from({ length: n }, () => Math.floor(rand() * 10)).join("");

function luhnDigit(payload: string): string {
  let sum = 0;
  for (let i = 0; i < payload.length; i++) {
    let d = +payload[payload.length - 1 - i];
    if (i % 2 === 0) { d *= 2; if (d > 9) d -= 9; }
    sum += d;
  }
  return String((10 - (sum % 10)) % 10);
}

const VD = [[0,1,2,3,4,5,6,7,8,9],[1,2,3,4,0,6,7,8,9,5],[2,3,4,0,1,7,8,9,5,6],[3,4,0,1,2,8,9,5,6,7],[4,0,1,2,3,9,5,6,7,8],[5,9,8,7,6,0,4,3,2,1],[6,5,9,8,7,1,0,4,3,2],[7,6,5,9,8,2,1,0,4,3],[8,7,6,5,9,3,2,1,0,4],[9,8,7,6,5,4,3,2,1,0]];
const VP = [[0,1,2,3,4,5,6,7,8,9],[1,5,7,6,2,8,3,0,9,4],[5,8,0,3,7,9,6,1,4,2],[8,9,1,6,0,4,3,5,2,7],[9,4,5,3,1,2,6,8,7,0],[4,2,8,6,5,7,3,9,0,1],[2,7,9,3,8,0,6,4,1,5],[7,0,4,6,9,1,3,2,5,8]];
const VINV = [0,4,3,2,1,5,6,7,8,9];
function verhoeffDigit(payload: string): string {
  let c = 0;
  for (let i = 0; i < payload.length; i++) c = VD[c][VP[(i + 1) % 8][+payload[payload.length - 1 - i]]];
  return String(VINV[c]);
}

const card = () => { const p = pick(["4", "51", "55", "6011"]) + digits(15); const b = p.slice(0, 15); const n = b + luhnDigit(b); return `${n.slice(0, 4)} ${n.slice(4, 8)} ${n.slice(8, 12)} ${n.slice(12)}`; };
const aadhaar = () => { const b = String(2 + Math.floor(rand() * 8)) + digits(10); const n = b + verhoeffDigit(b); return `${n.slice(0, 4)} ${n.slice(4, 8)} ${n.slice(8)}`; };
const phone = () => `+91 ${pick(["98", "97", "88", "77", "63"])}${digits(3)} ${digits(5)}`;
const pan = () => Array.from({ length: 3 }, () => String.fromCharCode(65 + Math.floor(rand() * 26))).join("") + "P" + String.fromCharCode(65 + Math.floor(rand() * 26)) + digits(4) + String.fromCharCode(65 + Math.floor(rand() * 26));
const FIRST = ["Asha", "Rahul", "Priya", "Vikram", "Meera", "Arjun", "Kavya", "Rohan", "Sneha", "Aditya", "Emma", "Liam"];
const LAST = ["Rao", "Sharma", "Iyer", "Patel", "Nair", "Gupta", "Reddy", "Das", "Kulkarni", "Menon", "Smith", "Brown"];
const email = (f: string, l: string) => `${f.toLowerCase()}.${l.toLowerCase()}@example.com`;
const upi = (f: string) => `${f.toLowerCase()}${digits(2)}@${pick(["okaxis", "ybl", "oksbi", "paytm"])}`;

export interface Email { id: number; from: string; subject: string; body: string }

function makeEmail(id: number): Email {
  const f = pick(FIRST), l = pick(LAST);
  const kinds = [
    () => ({ subject: "Duplicate charge", body: `Hi, my card ${card()} was charged twice for order ORD-${digits(8)}. Please refund. You can reach me on ${phone()}.` }),
    () => ({ subject: "KYC update", body: `Please update my KYC. Aadhaar ${aadhaar()}, PAN ${pan()}. Thanks!` }),
    () => ({ subject: "Refund via UPI", body: `Could you send the refund of Rs. ${digits(4)} to my UPI ${upi(f)} instead of the card ending ${digits(4)}?` }),
    () => ({ subject: "Login alert", body: `I got a login alert from 192.168.${Math.floor(rand() * 255)}.${1 + Math.floor(rand() * 250)} that was not me. My backup email is ${f.toLowerCase()}${digits(2)}@example.org.` }),
    () => ({ subject: "Wire transfer", body: `Please wire the deposit to IBAN DE89 3704 0044 0532 0130 00 and confirm at ${phone()}.` }),
    () => ({ subject: "Delivery delayed", body: `My delivery for invoice INV-2026-${digits(6)} is delayed again. Ticket #${digits(7)}.` }),
  ];
  const k = pick(kinds)();
  return { id, from: `${f} ${l} <${email(f, l)}>`, ...k };
}

export const inbox: Email[] = Array.from({ length: 20 }, (_, i) => makeEmail(i + 1));

export function largeInbox(n: number): Email[] {
  return Array.from({ length: n }, (_, i) => makeEmail(i + 1));
}

export const documents: Record<string, string> = {
  "stmt-2026-11": `ACME BANK (fictional) - Statement for November 2026
Account holder: Meera Nair    PAN: ${pan()}    Customer ID: CUST-${digits(6)}
Registered mobile: ${phone()}    Email: meera.nair@example.com
Card on file: ${card()}

Date        Description                          Amount (Rs.)
2026-11-02  UPI to ${upi("ravi")}                      -1,250.00
2026-11-05  Salary credit                             +85,000.00
2026-11-09  Card ${card()}  Grocery mart              -3,410.50
2026-11-14  IMPS from IBAN GB82 WEST 1234 5698 7654 32  +12,000.00
2026-11-21  UPI to ${upi("anita")}                     -640.00
2026-11-28  Login from 10.24.${Math.floor(rand() * 255)}.7 (new device)            0.00

Closing balance: Rs. 1,42,318.40`,
  "form-claim-77": `HEALTH CLAIM FORM (fictional)
Patient: Arjun Iyer    Aadhaar: ${aadhaar()}    PAN: ${pan()}
Phone: ${phone()}    Alt phone: +1 415 555 2671
Email: arjun.iyer@example.com
Refund account (UPI): ${upi("arjun")}
Diagnosis code: J45.909    Policy no. 4410-${digits(6)}
Notes: Patient reports follow-up visit on 2026-12-03 at 10:30.`,
};

export const customersCsv = ["id,name,email,phone,card,city"]
  .concat(Array.from({ length: 40 }, (_, i) => {
    const f = pick(FIRST), l = pick(LAST);
    return `${1001 + i},${f} ${l},${email(f, l)},${phone()},${card()},${pick(["Pune", "Mumbai", "Chennai", "Delhi"])}`;
  }))
  .join("\n");
