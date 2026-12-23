// Run the browser benchmark headless in Chrome and Firefox (stock installs,
// driven by puppeteer-core) and save results/speed-<browser>.json.
//
// Override paths with CHROME_PATH / FIREFOX_PATH. Pass browser names as
// arguments to run a subset: node src/run-browsers.ts chrome
import { writeFileSync, mkdirSync, existsSync } from "node:fs";
import puppeteer from "puppeteer-core";
import { serve } from "./serve.ts";
import { table, type Result } from "./harness.ts";
import { ROOT } from "./corpus.ts";

const BROWSERS = {
  chrome: { browser: "chrome" as const, executablePath: process.env.CHROME_PATH ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" },
  firefox: { browser: "firefox" as const, executablePath: process.env.FIREFOX_PATH ?? "/Applications/Firefox.app/Contents/MacOS/firefox" },
};

const wanted = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(BROWSERS);
const { server, url } = await serve();
mkdirSync(ROOT + "results", { recursive: true });
try {
  for (const name of wanted as (keyof typeof BROWSERS)[]) {
    const cfg = BROWSERS[name];
    if (!existsSync(cfg.executablePath)) { console.log(`skip ${name}: not found at ${cfg.executablePath}`); continue; }
    console.log(`\n== ${name}`);
    const browser = await puppeteer.launch({ ...cfg, headless: true, protocolTimeout: 900_000 });
    try {
      const page = await browser.newPage();
      page.on("console", (m) => console.log("  [page]", m.text()));
      await page.goto(`${url}/bench-js/browser/index.html`);
      await page.waitForFunction("window.__results || window.__error", { timeout: 900_000, polling: 1000 });
      const err = await page.evaluate(() => window.__error);
      if (err) throw new Error(err);
      const data = (await page.evaluate(() => window.__results)) as { env: unknown; results: Result[] };
      const version = await browser.version();
      writeFileSync(`${ROOT}results/speed-${name}.json`, JSON.stringify({ ...data, version }, null, 2));
      console.log(version);
      console.log(table(data.results));
    } finally {
      await browser.close();
    }
  }
} finally {
  server.close();
}
