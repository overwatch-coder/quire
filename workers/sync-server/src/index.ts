import { extractBearerToken, parseVersionHeader, sanitizeR2KeySegment, timingSafeEqualToken } from "./auth";
import { Env, LibraryDO, SyncObjectDelete, SyncObjectWrite } from "./library-do";

export { LibraryDO };

interface BatchRequestBody {
  writes?: SyncObjectWrite[];
  deletes?: SyncObjectDelete[];
}

interface AttachmentCheckBody {
  sha256: string;
  sizeBytes?: number;
  contentType?: string;
}

const CORS_HEADERS: Record<string, string> = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, PUT, DELETE, OPTIONS",
  "Access-Control-Allow-Headers": "Authorization, Content-Type, If-Unmodified-Since-Version",
};

function jsonResponse(body: unknown, status = 200, extraHeaders: Record<string, string> = {}): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      ...CORS_HEADERS,
      ...extraHeaders,
    },
  });
}

async function authorize(request: Request, env: Env): Promise<Response | null> {
  const expected = env.SYNC_TOKEN;
  if (!expected) {
    return jsonResponse({ error: "Server SYNC_TOKEN secret is not configured" }, 503);
  }
  const token = extractBearerToken(request.headers.get("Authorization"));
  if (!token) {
    return jsonResponse({ error: "Missing Bearer token" }, 401);
  }
  const ok = await timingSafeEqualToken(token, expected);
  if (!ok) {
    return jsonResponse({ error: "Unauthorized" }, 403);
  }
  return null;
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: CORS_HEADERS });
    }
    const url = new URL(request.url);
    if (url.pathname === "/sync/v1/health") {
      return jsonResponse({ status: "ok", service: "quire-sync-server" });
    }

    const authError = await authorize(request, env);
    if (authError) {
      return authError;
    }

    const parts = url.pathname.split("/").filter(Boolean);
    // Expected prefix: /sync/v1/libraries/:libraryId/...
    if (parts.length < 5 || parts[0] !== "sync" || parts[1] !== "v1" || parts[2] !== "libraries") {
      return jsonResponse({ error: "Not found" }, 404);
    }

    const libraryId = sanitizeR2KeySegment(parts[3]);
    if (!libraryId) {
      return jsonResponse({ error: "Invalid libraryId" }, 400);
    }

    const stub = env.LIBRARY_DO.getByName(libraryId);
    const action = parts[4];

    if (action === "changes" && request.method === "GET") {
      const sinceRaw = url.searchParams.get("since") ?? "0";
      const since = Number(sinceRaw);
      if (!Number.isInteger(since) || since < 0) {
        return jsonResponse({ error: "Invalid 'since' query parameter" }, 400);
      }
      const changes = await stub.getChangesSince(since);
      return jsonResponse(changes, 200, {
        "Last-Modified-Version": String(changes.libraryVersion),
      });
    }

    if (action === "batch" && request.method === "POST") {
      const expectedVersion = parseVersionHeader(request.headers.get("If-Unmodified-Since-Version"));
      if (expectedVersion === null) {
        return jsonResponse({ error: "Missing or invalid If-Unmodified-Since-Version header" }, 400);
      }
      let payload: BatchRequestBody;
      try {
        payload = (await request.json()) as BatchRequestBody;
      } catch {
        return jsonResponse({ error: "Invalid JSON body" }, 400);
      }
      const writes = Array.isArray(payload.writes) ? payload.writes : [];
      const deletes = Array.isArray(payload.deletes) ? payload.deletes : [];

      const result = await stub.upsertBatch(expectedVersion, writes, deletes);
      if (result.conflict) {
        return jsonResponse(
          { error: "Version conflict", currentVersion: result.currentVersion },
          412,
          { "Last-Modified-Version": String(result.currentVersion) }
        );
      }
      return jsonResponse(
        { ok: true, libraryVersion: result.libraryVersion },
        200,
        { "Last-Modified-Version": String(result.libraryVersion) }
      );
    }

    if (action === "stream" && request.method === "GET") {
      return stub.fetch(request);
    }

    if (action === "attachments" && parts.length >= 7) {
      const attKey = sanitizeR2KeySegment(parts[5]);
      const subAction = parts[6];
      if (!attKey) {
        return jsonResponse({ error: "Invalid attachment key" }, 400);
      }

      if (subAction === "check" && request.method === "POST") {
        let body: AttachmentCheckBody;
        try {
          body = (await request.json()) as AttachmentCheckBody;
        } catch {
          return jsonResponse({ error: "Invalid JSON body" }, 400);
        }
        const sha = sanitizeR2KeySegment(body.sha256 ?? "");
        if (!sha) {
          return jsonResponse({ error: "Invalid sha256" }, 400);
        }
        const r2Key = `blobs/${libraryId}/${sha}`;
        const existing = await env.ATTACHMENTS.head(r2Key);
        if (existing) {
          return jsonResponse({ exists: true, sha256: sha, size: existing.size });
        }
        return jsonResponse({
          exists: false,
          uploadPath: `/sync/v1/libraries/${libraryId}/attachments/${attKey}/blob?sha256=${sha}`,
        });
      }

      if (subAction === "blob") {
        const sha = sanitizeR2KeySegment(url.searchParams.get("sha256") ?? "");
        if (!sha) {
          return jsonResponse({ error: "Missing or invalid sha256 query param" }, 400);
        }
        const r2Key = `blobs/${libraryId}/${sha}`;

        if (request.method === "PUT") {
          if (!request.body) {
            return jsonResponse({ error: "Empty body" }, 400);
          }
          const contentType = request.headers.get("Content-Type") || "application/octet-stream";
          const putResult = await env.ATTACHMENTS.put(r2Key, request.body, {
            httpMetadata: { contentType },
            sha256: sha,
          });
          const sizeBytes = putResult?.size ?? 0;
          await stub.recordAttachmentMeta(attKey, sha, sizeBytes, contentType);
          return jsonResponse({ ok: true, sha256: sha, size: sizeBytes }, 201);
        }

        if (request.method === "GET") {
          const obj = await env.ATTACHMENTS.get(r2Key);
          if (!obj) {
            return jsonResponse({ error: "Blob not found" }, 404);
          }
          const headers = new Headers(CORS_HEADERS);
          obj.writeHttpMetadata(headers);
          headers.set("ETag", obj.httpEtag);
          return new Response(obj.body, { status: 200, headers });
        }
      }
    }

    return jsonResponse({ error: "Not found" }, 404);
  },
} satisfies ExportedHandler<Env>;
