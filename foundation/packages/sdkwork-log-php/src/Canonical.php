<?php

declare(strict_types=1);

namespace Sdkwork\Log;

final class Canonical
{
    public static function canonicalJson(mixed $value): string
    {
        $normalized = self::normalize($value);
        return json_encode(
            $normalized,
            JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR
        );
    }

    public static function sha256Hex(string $text): string
    {
        return hash('sha256', $text);
    }

    private static function normalize(mixed $value): mixed
    {
        if (is_object($value)) {
            $value = get_object_vars($value);
        }
        if (!is_array($value)) {
            return $value;
        }
        if (array_is_list($value)) {
            return array_map([self::class, 'normalize'], $value);
        }
        ksort($value, SORT_STRING);
        $result = [];
        foreach ($value as $key => $item) {
            $result[(string) $key] = self::normalize($item);
        }
        return $result;
    }
}
