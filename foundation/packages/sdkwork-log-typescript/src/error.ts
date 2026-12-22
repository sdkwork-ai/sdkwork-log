import { canonicalJson, sha256Hex } from "./canonical.js";

export type Frame = {
  function?: string | null;
  file?: string | null;
  line?: number | null;
  column?: number | null;
  inApp?: boolean;
  [key: string]: unknown;
};

export type FirstFrame = {
  function?: string | null;
  file?: string | null;
  line?: number | null;
  [key: string]: unknown;
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function nonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.length > 0;
}

export function fingerprint(
  code: string,
  type: string,
  operationId: string | null | undefined,
  firstFrame: FirstFrame | null | undefined,
): string {
  const frame = firstFrame
    ? [firstFrame.function ?? null, firstFrame.file ?? null, firstFrame.line ?? null]
    : null;
  const tuple = [code, type, operationId ?? null, frame];
  return `v1:${sha256Hex(canonicalJson(tuple))}`;
}

/**
 * Build a canonical error object from a JSON-like parts object. Invalid
 * required parts return null rather than throwing.
 */
export function buildError(
  parts: unknown,
  operationId: string | null | undefined,
): Record<string, unknown> | null {
  if (!isRecord(parts)) return null;
  const { code, type, message } = parts;
  if (!nonEmptyString(code) || !nonEmptyString(type) || !nonEmptyString(message)) {
    return null;
  }

  const result: Record<string, unknown> = { code, type, message };
  for (const key of ["stack", "frames", "causes", "retryable", "escaped", "fatal"]) {
    if (Object.prototype.hasOwnProperty.call(parts, key) && parts[key] !== undefined) {
      result[key] = parts[key];
    }
  }
  if (result.fatal === true) result.escaped = true;

  const frames = Array.isArray(parts.frames) ? (parts.frames as unknown[]) : [];
  const firstFrame = frames.find((frame) => isRecord(frame) && frame.inApp === true) ?? frames[0];
  const frameObject = isRecord(firstFrame) ? (firstFrame as FirstFrame) : null;
  result.fingerprint = fingerprint(code, type, operationId, frameObject);
  return result;
}
