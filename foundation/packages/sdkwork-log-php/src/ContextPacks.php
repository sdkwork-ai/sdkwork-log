<?php

declare(strict_types=1);

namespace Sdkwork\Log;

final class ContextPacks
{
    private const REQUIRED_FIELDS = [
        'schemaVersion', 'generatedAt', 'profile', 'budget', 'traceId', 'incident',
        'serviceContext', 'correlation', 'evidence', 'redaction', 'provenance', 'contentHash',
    ];
    private const PROFILES = ['compact', 'standard', 'deep', 'custom'];

    public static function finalizeContextPack(mixed $pack): array
    {
        if (!is_array($pack)) {
            throw new \InvalidArgumentException('context pack must be a JSON object');
        }
        $result = $pack;
        $result['contentHash'] = self::computeHash($pack);
        return $result;
    }

    public static function verifyContentHash(mixed $pack): bool
    {
        if (!is_array($pack) || !is_string($pack['contentHash'] ?? null)) {
            return false;
        }
        return $pack['contentHash'] === self::computeHash($pack);
    }

    public static function validateContextPack(mixed $pack): array
    {
        $value = is_array($pack) ? $pack : [];
        $violations = [];

        foreach (self::REQUIRED_FIELDS as $field) {
            if (!array_key_exists($field, $value) || $value[$field] === null) {
                $violations[] = 'missing:' . $field;
            }
        }

        if (($value['schemaVersion'] ?? null) !== null
            && ($value['schemaVersion'] ?? null) !== 'sdkwork.log-context.v1') {
            $violations[] = 'invalid:schemaVersion';
        }
        if (($value['profile'] ?? null) !== null
            && !in_array($value['profile'] ?? null, self::PROFILES, true)) {
            $violations[] = 'invalid:profile';
        }
        if (($value['redaction'] ?? null) !== null) {
            $redaction = $value['redaction'];
            if (!is_array($redaction) || ($redaction['applied'] ?? null) !== true) {
                $violations[] = 'invalid:redaction.applied';
            }
        }
        if (($value['provenance'] ?? null) !== null) {
            $provenance = $value['provenance'];
            if (!is_array($provenance)
                || ($provenance['contentTrust'] ?? null) !== 'untrusted-data') {
                $violations[] = 'invalid:provenance.contentTrust';
            }
        }
        if (($value['budget'] ?? null) !== null) {
            $budget = $value['budget'];
            $validNumbers = is_array($budget)
                && (is_int($budget['maxTokens'] ?? null) || is_float($budget['maxTokens'] ?? null))
                && (is_int($budget['estimatedTokens'] ?? null) || is_float($budget['estimatedTokens'] ?? null))
                && $budget['estimatedTokens'] <= $budget['maxTokens'];
            if (!$validNumbers) {
                $violations[] = 'invalid:budget';
            }
        }
        if (($value['contentHash'] ?? null) !== null
            && (!is_string($value['contentHash'] ?? null) || !self::verifyContentHash($value))) {
            $violations[] = 'invalid:contentHash';
        }

        return $violations;
    }

    private static function computeHash(array $pack): string
    {
        $copy = [];
        foreach ($pack as $key => $value) {
            if ($key !== 'contentHash' && $key !== 'generatedAt') {
                $copy[$key] = $value;
            }
        }
        return 'sha256:' . Canonical::sha256Hex(Canonical::canonicalJson($copy));
    }
}
