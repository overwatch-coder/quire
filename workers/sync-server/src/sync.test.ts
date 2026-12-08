import { describe, expect, it } from "vitest";
import {
  extractBearerToken,
  parseVersionHeader,
  sanitizeR2KeySegment,
  timingSafeEqualToken,
} from "./auth";

describe("sync-server auth and validation helpers", () => {
  it("validates bearer tokens in constant time", async () => {
    expect(extractBearerToken("Bearer secret-123")).toBe("secret-123");
    expect(extractBearerToken("Basic abc")).toBeNull();
    expect(extractBearerToken(null)).toBeNull();

    expect(await timingSafeEqualToken("secret-123", "secret-123")).toBe(true);
    expect(await timingSafeEqualToken("secret-124", "secret-123")).toBe(false);
    expect(await timingSafeEqualToken("", "secret-123")).toBe(false);
  });

  it("parses If-Unmodified-Since-Version headers strictly", () => {
    expect(parseVersionHeader("0")).toBe(0);
    expect(parseVersionHeader("42")).toBe(42);
    expect(parseVersionHeader("-1")).toBeNull();
    expect(parseVersionHeader("1.5")).toBeNull();
    expect(parseVersionHeader(null)).toBeNull();
  });

  it("sanitizes R2 key segments against path traversal", () => {
    expect(sanitizeR2KeySegment("lib-01_main")).toBe("lib-01_main");
    expect(sanitizeR2KeySegment("../etc/passwd")).toBeNull();
    expect(sanitizeR2KeySegment("a/b")).toBeNull();
    expect(sanitizeR2KeySegment("")).toBeNull();
  });
});
