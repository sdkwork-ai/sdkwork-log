<?php

declare(strict_types=1);

namespace Sdkwork\Log;

final class Redaction
{
    public const REDACTED = '[REDACTED]';

    private const SENSITIVE_MARKERS = [
        'password', 'passwd', 'secret', 'token', 'api_key', 'apikey', 'api-key',
        'authorization', 'cookie', 'private_key', 'access_key', 'credential',
        'verification_code', 'verificationcode', 'otp',
    ];

    private const BEARER_PATTERN = '/\bBearer\s+[A-Za-z0-9._~+\/=-]+/i';
    private const ASSIGNMENT_PATTERN = '/\b(password|passwd|secret|token|api[_-]?key|cookie|verification[_-]?code|otp)\b(\s*[:=]\s*)([^\s,;]+)/i';

    public static function isSensitiveKey(string $key): bool
    {
        $lower = strtolower($key);
        foreach (self::SENSITIVE_MARKERS as $marker) {
            if (str_contains($lower, $marker)) {
                return true;
            }
        }
        return false;
    }

    public static function redactText(string $text): string
    {
        $result = preg_replace(self::BEARER_PATTERN, 'Bearer [REDACTED]', $text);
        if ($result === null) {
            $result = $text;
        }
        $replaced = preg_replace_callback(
            self::ASSIGNMENT_PATTERN,
            static fn (array $match): string => $match[1] . $match[2] . self::REDACTED,
            $result
        );
        return $replaced ?? $result;
    }

    public static function sanitizeAttributes(mixed $value): mixed
    {
        if (is_string($value)) {
            return self::redactText($value);
        }
        if (!is_array($value)) {
            return $value;
        }
        if (array_is_list($value)) {
            return array_map([self::class, 'sanitizeAttributes'], $value);
        }
        $result = [];
        foreach ($value as $key => $item) {
            $result[$key] = self::isSensitiveKey((string) $key)
                ? self::REDACTED
                : self::sanitizeAttributes($item);
        }
        return $result;
    }
}
