<?php

declare(strict_types=1);

namespace Sdkwork\Log;

final class Records
{
    private const LEVELS = ['ERROR', 'WARN', 'INFO', 'DEBUG', 'TRACE'];
    private const BASE_FIELDS = [
        'timestamp', 'level', 'message', 'service', 'serviceVersion',
        'environment', 'instance', 'logger',
    ];

    public static function validateRecord(mixed $record): array
    {
        $value = is_array($record) ? $record : [];
        $violations = [];

        foreach (self::BASE_FIELDS as $field) {
            if (!self::nonEmpty($value[$field] ?? null)) {
                $violations[] = 'missing:' . $field;
            }
        }

        $level = $value['level'] ?? null;
        $hasLevel = self::nonEmpty($level);
        if ($hasLevel && !in_array($level, self::LEVELS, true)) {
            $violations[] = 'invalid:level';
        }

        if (array_key_exists('schemaVersion', $value)
            && $value['schemaVersion'] !== null
            && $value['schemaVersion'] !== 'sdkwork.log.v1') {
            $violations[] = 'invalid:schemaVersion';
        }

        if ($hasLevel && ($level === 'WARN' || $level === 'ERROR')
            && !self::nonEmpty($value['event'] ?? null)) {
            $violations[] = 'missing:event';
        }

        if ($hasLevel && $level === 'ERROR') {
            if (!self::nonEmpty($value['traceId'] ?? null)) {
                $violations[] = 'missing:traceId';
            }
            $errorObject = $value['error'] ?? null;
            if (!is_array($errorObject)) {
                $violations[] = 'missing:error';
            } else {
                foreach (['code', 'type', 'message'] as $field) {
                    if (!self::nonEmpty($errorObject[$field] ?? null)) {
                        $violations[] = 'missing:error.' . $field;
                    }
                }
                $stackValid = self::nonEmpty($errorObject['stack'] ?? null)
                    || (($errorObject['stackState'] ?? null) === 'unavailable'
                        && self::nonEmpty($errorObject['stackReason'] ?? null));
                if (!$stackValid) {
                    $violations[] = 'missing:error.stack';
                }
                if (($errorObject['fatal'] ?? null) === true
                    && ($errorObject['escaped'] ?? null) !== true) {
                    $violations[] = 'invalid:error.fatal';
                }
            }
        }

        return $violations;
    }

    public static function serializeRecord(mixed $record): string
    {
        return Canonical::canonicalJson($record) . "\n";
    }

    private static function nonEmpty(mixed $value): bool
    {
        return is_string($value) && $value !== '';
    }
}
