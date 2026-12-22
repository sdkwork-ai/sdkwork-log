import { canonicalJson, sha256Hex } from "./canonical.js";

const REQUIRED_FIELDS = [
  "schemaVersion",
  "generatedAt",
  "profile",
  "budget",
  "traceId",
  "incident",
  "serviceContext",
  "correlation",
  "evidence",
  "redaction",
  "provenance",
  "contentHash",
];
const PROFILES = new Set(["compact", "standard", "deep", "custom"]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function withoutHashAndGeneration(pack: Record<string, unknown>): Record<string, unknown> {
  const copy: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(pack)) {
    if (key !== "contentHash" && key !== "generatedAt") copy[key] = value;
  }
  return copy;
}

function computeHash(pack: Record<string, unknown>): string {
  return `sha256:${sha256Hex(canonicalJson(withoutHashAndGeneration(pack)))}`;
}

/** Return a new pack with its contentHash set. */
export function finalizeContextPack(pack: unknown): Record<string, unknown> {
  if (!isRecord(pack)) {
    throw new TypeError("context pack must be a JSON object");
  }
  return { ...pack, contentHash: computeHash(pack) };
}

/** Return true only when contentHash matches the canonical pack content. */
export function verifyContentHash(pack: unknown): boolean {
  if (!isRecord(pack) || typeof pack.contentHash !== "string") return false;
  return pack.contentHash === computeHash(pack);
}

/** Return ordered context-pack violation codes; an empty list means valid. */
export function validateContextPack(pack: unknown): string[] {
  const value = isRecord(pack) ? pack : {};
  const violations: string[] = [];

  for (const field of REQUIRED_FIELDS) {
    if (!(field in value) || value[field] === undefined || value[field] === null) {
      violations.push(`missing:${field}`);
    }
  }

  if (value.schemaVersion !== undefined && value.schemaVersion !== null && value.schemaVersion !== "sdkwork.log-context.v1") {
    violations.push("invalid:schemaVersion");
  }
  if (value.profile !== undefined && value.profile !== null && !PROFILES.has(String(value.profile))) {
    violations.push("invalid:profile");
  }
  if (value.redaction !== undefined && value.redaction !== null) {
    if (!isRecord(value.redaction) || value.redaction.applied !== true) {
      violations.push("invalid:redaction.applied");
    }
  }
  if (value.provenance !== undefined && value.provenance !== null) {
    if (!isRecord(value.provenance) || value.provenance.contentTrust !== "untrusted-data") {
      violations.push("invalid:provenance.contentTrust");
    }
  }
  if (value.budget !== undefined && value.budget !== null) {
    const budget = value.budget;
    if (
      !isRecord(budget) ||
      typeof budget.maxTokens !== "number" ||
      typeof budget.estimatedTokens !== "number" ||
      !Number.isFinite(budget.maxTokens) ||
      !Number.isFinite(budget.estimatedTokens) ||
      budget.estimatedTokens > budget.maxTokens
    ) {
      violations.push("invalid:budget");
    }
  }
  if (
    value.contentHash !== undefined &&
    value.contentHash !== null &&
    !verifyContentHash(value)
  ) {
    violations.push("invalid:contentHash");
  }

  return violations;
}
