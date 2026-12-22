const SENSITIVE_MARKERS = [
  "password",
  "passwd",
  "secret",
  "token",
  "api_key",
  "apikey",
  "api-key",
  "authorization",
  "cookie",
  "private_key",
  "access_key",
  "credential",
  "verification_code",
  "verificationcode",
  "otp",
];

const BEARER_PATTERN = /\bBearer\s+[A-Za-z0-9._~+/=-]+/gi;
const ASSIGNMENT_PATTERN =
  /\b(password|passwd|secret|token|api[_-]?key|cookie|verification[_-]?code|otp)\b(\s*[:=]\s*)([^\s,;]+)/gi;

export const REDACTED = "[REDACTED]";

export function isSensitiveKey(key: string): boolean {
  const lower = key.toLowerCase();
  return SENSITIVE_MARKERS.some((marker) => lower.includes(marker));
}

export function redactText(text: string): string {
  return text
    .replace(BEARER_PATTERN, "Bearer [REDACTED]")
    .replace(ASSIGNMENT_PATTERN, (_match, name: string, separator: string) => `${name}${separator}${REDACTED}`);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Recursively redact sensitive keys and string values without mutating the input. */
export function sanitizeAttributes(value: unknown): unknown {
  if (typeof value === "string") return redactText(value);
  if (Array.isArray(value)) return value.map((item) => sanitizeAttributes(item));
  if (isRecord(value)) {
    const result: Record<string, unknown> = {};
    for (const [key, item] of Object.entries(value)) {
      result[key] = isSensitiveKey(key) ? REDACTED : sanitizeAttributes(item);
    }
    return result;
  }
  return value;
}
