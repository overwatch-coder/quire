import { request as httpRequest } from "node:http";
import { createGzip } from "node:zlib";
import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";

function quireLocalProxy(): Plugin {
  return {
    name: "quire-local-proxy",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const url = req.url ?? "";
        const isProxied =
          url.startsWith("/quire/") ||
          url.startsWith("/connector/") ||
          url.startsWith("/api/") ||
          url === "/api";
        if (!isProxied) {
          next();
          return;
        }

        const forwardHeaders = {
          ...req.headers,
          host: "127.0.0.1:23120",
          "accept-encoding": "identity",
        };

        const proxyReq = httpRequest(
          {
            hostname: "127.0.0.1",
            port: 23120,
            path: url,
            method: req.method ?? "GET",
            headers: forwardHeaders,
          },
          (proxyRes) => {
            const ct = String(proxyRes.headers["content-type"] ?? "");
            const acceptsGzip = String(req.headers["accept-encoding"] ?? "").includes("gzip");
            if (acceptsGzip && ct.includes("application/json")) {
              const outHeaders = { ...proxyRes.headers };
              delete outHeaders["content-length"];
              outHeaders["content-encoding"] = "gzip";
              outHeaders["vary"] = "Accept-Encoding";
              res.writeHead(proxyRes.statusCode ?? 200, outHeaders);
              proxyRes.pipe(createGzip({ level: 4 })).pipe(res);
            } else {
              res.writeHead(proxyRes.statusCode ?? 200, proxyRes.headers);
              proxyRes.pipe(res);
            }
          }
        );

        proxyReq.on("error", () => {
          if (!res.headersSent) {
            res.writeHead(502, { "Content-Type": "application/json" });
            res.end(JSON.stringify({ error: "Quire local server unavailable" }));
          }
        });

        req.pipe(proxyReq);
      });
    },
  };
}

export default defineConfig({
  plugins: [react(), quireLocalProxy()],
  server: {
    host: "127.0.0.1",
    port: 5173,
    allowedHosts: true,
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
});
