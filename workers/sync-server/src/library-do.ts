import { DurableObject } from "cloudflare:workers";

export interface SyncObjectWrite {
  objectType: "item" | "collection" | "setting";
  key: string;
  dataJson: string;
}

export interface SyncObjectDelete {
  objectType: "item" | "collection" | "setting";
  key: string;
}

export interface SyncChangesResult {
  libraryVersion: number;
  objects: Array<{
    objectType: string;
    key: string;
    version: number;
    dataJson: string;
  }>;
  deleted: Array<{
    objectType: string;
    key: string;
    version: number;
    deletedAt: string;
  }>;
}

export type UpsertBatchResult =
  | { conflict: true; currentVersion: number }
  | { conflict: false; libraryVersion: number };

export interface Env {
  LIBRARY_DO: DurableObjectNamespace<LibraryDO>;
  ATTACHMENTS: R2Bucket;
  SYNC_TOKEN?: string;
}

export class LibraryDO extends DurableObject<Env> {
  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.blockConcurrencyWhile(async () => {
      this.ctx.storage.sql.exec(`
        CREATE TABLE IF NOT EXISTS meta (
          k TEXT PRIMARY KEY,
          v INTEGER NOT NULL
        );
        INSERT OR IGNORE INTO meta (k, v) VALUES ('libraryVersion', 0);

        CREATE TABLE IF NOT EXISTS objects (
          object_type TEXT NOT NULL,
          key TEXT NOT NULL,
          version INTEGER NOT NULL,
          data_json TEXT NOT NULL,
          PRIMARY KEY (object_type, key)
        );
        CREATE INDEX IF NOT EXISTS idx_objects_version ON objects(version);

        CREATE TABLE IF NOT EXISTS deleted_objects (
          object_type TEXT NOT NULL,
          key TEXT NOT NULL,
          version INTEGER NOT NULL,
          deleted_at TEXT NOT NULL,
          PRIMARY KEY (object_type, key)
        );
        CREATE INDEX IF NOT EXISTS idx_deleted_version ON deleted_objects(version);

        CREATE TABLE IF NOT EXISTS attachments_meta (
          attachment_key TEXT PRIMARY KEY,
          sha256 TEXT NOT NULL,
          size_bytes INTEGER NOT NULL,
          content_type TEXT NOT NULL,
          updated_at TEXT NOT NULL
        );
      `);
    });
  }

  getVersion(): number {
    const row = this.ctx.storage.sql
      .exec<{ v: number }>("SELECT v FROM meta WHERE k = 'libraryVersion'")
      .one();
    return row.v;
  }

  getChangesSince(sinceVersion: number): SyncChangesResult {
    const libraryVersion = this.getVersion();
    const objects = this.ctx.storage.sql
      .exec<{ object_type: string; key: string; version: number; data_json: string }>(
        "SELECT object_type, key, version, data_json FROM objects WHERE version > ? ORDER BY version ASC",
        sinceVersion
      )
      .toArray()
      .map((r) => ({
        objectType: r.object_type,
        key: r.key,
        version: r.version,
        dataJson: r.data_json,
      }));

    const deleted = this.ctx.storage.sql
      .exec<{ object_type: string; key: string; version: number; deleted_at: string }>(
        "SELECT object_type, key, version, deleted_at FROM deleted_objects WHERE version > ? ORDER BY version ASC",
        sinceVersion
      )
      .toArray()
      .map((r) => ({
        objectType: r.object_type,
        key: r.key,
        version: r.version,
        deletedAt: r.deleted_at,
      }));

    return { libraryVersion, objects, deleted };
  }

  upsertBatch(
    ifUnmodifiedSinceVersion: number,
    writes: SyncObjectWrite[],
    deletes: SyncObjectDelete[]
  ): UpsertBatchResult {
    const currentVersion = this.getVersion();
    if (ifUnmodifiedSinceVersion !== currentVersion) {
      return { conflict: true, currentVersion };
    }

    const nextVersion = currentVersion + 1;
    const now = new Date().toISOString();

    this.ctx.storage.sql.exec("UPDATE meta SET v = ? WHERE k = 'libraryVersion'", nextVersion);

    for (const w of writes) {
      this.ctx.storage.sql.exec(
        "DELETE FROM deleted_objects WHERE object_type = ? AND key = ?",
        w.objectType,
        w.key
      );
      this.ctx.storage.sql.exec(
        `INSERT OR REPLACE INTO objects (object_type, key, version, data_json) VALUES (?, ?, ?, ?)`,
        w.objectType,
        w.key,
        nextVersion,
        w.dataJson
      );
    }

    for (const d of deletes) {
      this.ctx.storage.sql.exec(
        "DELETE FROM objects WHERE object_type = ? AND key = ?",
        d.objectType,
        d.key
      );
      this.ctx.storage.sql.exec(
        `INSERT OR REPLACE INTO deleted_objects (object_type, key, version, deleted_at) VALUES (?, ?, ?, ?)`,
        d.objectType,
        d.key,
        nextVersion,
        now
      );
    }

    const notification = JSON.stringify({
      event: "libraryUpdated",
      libraryVersion: nextVersion,
    });
    for (const ws of this.ctx.getWebSockets()) {
      try {
        ws.send(notification);
      } catch {
        // Ignore stale sockets during hibernation broadcast
      }
    }

    return { conflict: false, libraryVersion: nextVersion };
  }

  recordAttachmentMeta(
    attachmentKey: string,
    sha256: string,
    sizeBytes: number,
    contentType: string
  ): void {
    this.ctx.storage.sql.exec(
      `INSERT OR REPLACE INTO attachments_meta (attachment_key, sha256, size_bytes, content_type, updated_at)
       VALUES (?, ?, ?, ?, ?)`,
      attachmentKey,
      sha256,
      sizeBytes,
      contentType,
      new Date().toISOString()
    );
  }

  override async fetch(request: Request): Promise<Response> {
    const upgradeHeader = request.headers.get("Upgrade");
    if (upgradeHeader?.toLowerCase() !== "websocket") {
      return new Response("Expected WebSocket upgrade", { status: 426 });
    }
    const pair = new WebSocketPair();
    const [client, server] = Object.values(pair);
    this.ctx.acceptWebSocket(server);
    server.send(
      JSON.stringify({
        event: "connected",
        libraryVersion: this.getVersion(),
      })
    );
    return new Response(null, { status: 101, webSocket: client });
  }

  override webSocketMessage(_ws: WebSocket, _message: string | ArrayBuffer): void {
    // Heartbeat / subscription pings require no state mutation.
  }

  override webSocketClose(ws: WebSocket, code: number, reason: string): void {
    ws.close(code, reason);
  }
}
