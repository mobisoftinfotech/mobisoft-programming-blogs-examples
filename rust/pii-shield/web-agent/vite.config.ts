import { defineConfig, loadEnv, type Plugin } from "vite";

/** Only this page may use the key-holding proxy, and only to call the model. */
const guardProxy: Plugin = {
  name: "guard-openai-proxy",
  configureServer(server) {
    server.middlewares.use("/openai", (req, res, next) => {
      const path = (req.url ?? "").split("?")[0];
      if (req.headers["sec-fetch-site"] === "same-origin" && req.method === "POST" && path === "/v1/responses") return next();
      res.statusCode = 403;
      res.end("Forbidden");
    });
  },
};

export default defineConfig(({ command, mode }) => {
  // Read by the dev server only. The key is added to requests in the proxy
  // below, so it never reaches the browser or the static build.
  const env = loadEnv(mode, import.meta.dirname, "OPENAI_");
  const key = command === "serve" ? env.OPENAI_API_KEY?.trim() : undefined;
  return {
    // Relative base so the build works on GitHub Pages / any sub-path.
    base: "./",
    // pii-shield locates its .wasm with new URL(..., import.meta.url); pre-bundling would break that.
    optimizeDeps: { exclude: ["pii-shield"] },
    plugins: [guardProxy],
    define: {
      __HAS_OPENAI_KEY__: JSON.stringify(Boolean(key)),
      __OPENAI_MODEL__: JSON.stringify(env.OPENAI_MODEL?.trim() ?? ""),
    },
    server: {
      fs: { allow: [".."] },
      proxy: key ? {
        "/openai": {
          target: "https://api.openai.com",
          changeOrigin: true,
          rewrite: (p) => p.replace(/^\/openai/, ""),
          configure: (proxy) => proxy.on("proxyReq", (req) => {
            req.setHeader("authorization", `Bearer ${key}`);
            for (const h of ["cookie", "origin", "referer"]) req.removeHeader(h);
          }),
        },
      } : undefined,
    },
  };
});
