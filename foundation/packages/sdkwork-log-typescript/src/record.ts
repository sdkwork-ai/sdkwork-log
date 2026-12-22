import { canonicalJson } from "./canonical.js";

const LEVELS = new Set(["ERROR", "WARN", "INFO", "DEBUG", "TRACE"]);
const BASE_FIELDS = [
  "timestamp",
  "level",
  "message",
  "service",
  "serviceVersion",
  "environment",
  "instance",
  "logger",
];

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function nonEmptyString(value: unknown): value is string {
  return typeof value === "string" && value.length > 0;
}

/** Return ordered canonical-record violation codes; an empty list means valid. */
export function validateRecord(record: unknown): string[] {
  const value = isRecord(record) ? record : {};
  const violations: string[] = [];

  for (const field of BASE_FIELDS) {
    if (!nonEmptyString(value[field])) violations.push(`missing:${field}`);
  }

  const level = value.level;
  const hasLevel = nonEmptyString(level);
  if (hasLevel && !LEVELS.has(level)) violations.push("invalid:level");

  if (
    Object.prototype.hasOwnProperty.call(value, "schemaVersion") &&
    value.schemaVersion !== undefined &&
    value.schemaVersion !== null &&
    value.schemaVersion !== "sdkwork.log.v1"
  ) {
    violations.push("invalid:schemaVersion");
  }

  if (hasLevel && (level === "WARN" || level === "ERROR") && !nonEmptyString(value.event)) {
    violations.push("missing:event");
  }

  if (hasLevel && level === "ERROR") {
    if (!nonEmptyString(value.traceId)) violations.push("missing:traceId");
    if (!isRecord(value.error)) {
      violations.push("missing:error");
    } else {
      const error = value.error;
      for (const field of ["code", "type", "message"]) {
        if (!nonEmptyString(error[field])) violations.push(`missing:error.${field}`);
      }
      const stackValid =
        nonEmptyString(error.stack) ||
        (error.stackState === "unavailable" && nonEmptyString(error.stackReason));
      if (!stackValid) violations.push("missing:error.stack");
      if (error.fatal === true && error.escaped !== true) {
        violations.push("invalid:error.fatal");
      }
    }
  }

  return violations;
}

/** Return one canonical JSONL record (with its terminating LF). */
export function serializeRecord(record: unknown): string {
  return `${canonicalJson(record)}\n`;
}
