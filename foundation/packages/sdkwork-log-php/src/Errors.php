<?php

declare(strict_types=1);

namespace Sdkwork\Log;

final class Errors
{
    public static function fingerprint(
        string $code,
        string $type,
        ?string $operationId,
        ?array $firstFrame
    ): string {
        $frame = null;
        if ($firstFrame !== null) {
            $frame = [
                $firstFrame['function'] ?? null,
                $firstFrame['file'] ?? null,
                $firstFrame['line'] ?? null,
            ];
        }
        return 'v1:' . Canonical::sha256Hex(
            Canonical::canonicalJson([$code, $type, $operationId, $frame])
        );
    }

    public static function buildError(mixed $parts, ?string $operationId): ?array
    {
        if (!is_array($parts)) {
            return null;
        }
        $code = $parts['code'] ?? null;
        $type = $parts['type'] ?? null;
        $message = $parts['message'] ?? null;
        if (!is_string($code) || $code === ''
            || !is_string($type) || $type === ''
            || !is_string($message) || $message === '') {
            return null;
        }

        $result = ['code' => $code, 'type' => $type, 'message' => $message];
        foreach (['stack', 'frames', 'causes', 'retryable', 'escaped', 'fatal'] as $key) {
            if (array_key_exists($key, $parts)) {
                $result[$key] = $parts[$key];
            }
        }
        if (($result['fatal'] ?? null) === true) {
            $result['escaped'] = true;
        }

        $firstFrame = null;
        $frames = $parts['frames'] ?? [];
        if (is_array($frames) && count($frames) > 0) {
            foreach ($frames as $candidate) {
                if (is_array($candidate) && ($candidate['inApp'] ?? null) === true) {
                    $firstFrame = $candidate;
                    break;
                }
            }
            if ($firstFrame === null) {
                $firstFrame = is_array($frames[0]) ? $frames[0] : null;
            }
        }

        $result['fingerprint'] = self::fingerprint($code, $type, $operationId, $firstFrame);
        return $result;
    }
}
