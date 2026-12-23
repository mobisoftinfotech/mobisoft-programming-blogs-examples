// Tiny static server for the repo root, cross-origin isolated so browsers
// give full-resolution performance.now().
import { createServer, type Server } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, normalize } from "node:path";
import { ROOT } from "./corpus.ts";

const TYPES: Record<string, string> = {
  ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm",
  ".txt": "text/plain; charset=utf-8", ".json": "application/json", ".css": "text/css",
};

export function serve(port = 0, onResults?: (name: string, body: string) => void): Promise<{ server: Server; url: string }> {
  const server = createServer(async (req, res) => {
    if (req.method === "POST" && req.url?.startsWith("/__results/") && onResults) {
      let body = "";
      for await (const chunk of req) body += chunk;
      onResults(req.url.slice("/__results/".length).replace(/[^a-z0-9-]/gi, ""), body);
      res.writeHead(204).end();
      return;
    }
    const path = normalize(decodeURIComponent((req.url ?? "/").split("?")[0])).replace(/^(\.\.[/\\])+/, "");
    try {
      const body = await readFile(ROOT + path);
      res.writeHead(200, {
        "content-type": TYPES[extname(path)] ?? "application/octet-stream",
        "cross-origin-opener-policy": "same-origin",
        "cross-origin-embedder-policy": "require-corp",
      });
      res.end(body);
    } catch {
      res.writeHead(404).end("not found");
    }
  });
  return new Promise((resolve) => server.listen(port, "127.0.0.1", () => {
    const a = server.address() as { port: number };
    resolve({ server, url: `http://127.0.0.1:${a.port}` });
  }));
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const { url } = await serve(Number(process.env.PORT ?? 8787));
  console.log(`serving ${ROOT} at ${url}/bench-js/browser/index.html`);
}
