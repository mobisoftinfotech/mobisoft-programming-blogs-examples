// Benchmark in any installed browser without automation: serve the page,
// open it in the named macOS app, and save what the page posts back.
//
//   node src/run-manual.ts firefox            (opens Firefox.app)
//   node src/run-manual.ts safari Safari
//   NO_OPEN=1 node src/run-manual.ts edge     (prints the URL; open it yourself)
import { writeFileSync, mkdirSync } from "node:fs";
import { execFile } from "node:child_process";
import { serve } from "./serve.ts";
import { table, type Result } from "./harness.ts";
import { ROOT } from "./corpus.ts";

const name = (process.argv[2] ?? "firefox").toLowerCase();
const app = process.argv[3] ?? ({ firefox: "Firefox", safari: "Safari", chrome: "Google Chrome" } as Record<string, string>)[name] ?? name;

mkdirSync(ROOT + "results", { recursive: true });
let done!: () => void;
const finished = new Promise<void>((r) => (done = r));
const { server, url } = await serve(0, (n, body) => {
  const data = JSON.parse(body) as { results: Result[]; version: string };
  writeFileSync(`${ROOT}results/speed-${n}.json`, JSON.stringify(data, null, 2));
  console.log(`\n${data.version}\n${table(data.results)}\nsaved results/speed-${n}.json`);
  done();
});
const page = `${url}/bench-js/browser/index.html?report=${name}`;
console.log(`Benchmark page: ${page}\nKeep the tab in front until it finishes (1-3 minutes); background tabs are throttled.`);
if (!process.env.NO_OPEN) execFile("open", ["-a", app, page], (err) => err && console.log(`Could not open ${app}: ${err.message}. Open the URL yourself.`));
await finished;
server.close();
