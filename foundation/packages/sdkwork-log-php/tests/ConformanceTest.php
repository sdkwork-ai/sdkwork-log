<?php

declare(strict_types=1);

require_once __DIR__ . '/../src/Canonical.php';
require_once __DIR__ . '/../src/Redaction.php';
require_once __DIR__ . '/../src/Errors.php';
require_once __DIR__ . '/../src/Records.php';
require_once __DIR__ . '/../src/ContextPacks.php';

use Sdkwork\Log\Canonical;
use Sdkwork\Log\ContextPacks;
use Sdkwork\Log\Errors;
use Sdkwork\Log\Records;
use Sdkwork\Log\Redaction;

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fwrite(STDERR, "FAIL: {$message}\n");
        exit(1);
    }
}

function sameValue(mixed $expected, mixed $actual): bool
{
    return Canonical::canonicalJson($expected) === Canonical::canonicalJson($actual);
}

$fixtures = json_decode(
    file_get_contents(__DIR__ . '/../../../specs/conformance/fixtures.json'),
    true,
    512,
    JSON_THROW_ON_ERROR
);

foreach ($fixtures['redaction']['is_sensitive_key'] as $fixture) {
    check(
        Redaction::isSensitiveKey($fixture['args']['key']) === $fixture['output'],
        'redaction.is_sensitive_key'
    );
}
foreach ($fixtures['redaction']['redact_text'] as $fixture) {
    check(
        Redaction::redactText($fixture['args']['text']) === $fixture['output'],
        'redaction.redact_text'
    );
}
foreach ($fixtures['redaction']['sanitize_attributes'] as $fixture) {
    check(
        sameValue($fixture['output'], Redaction::sanitizeAttributes($fixture['args']['attributes'])),
        'redaction.sanitize_attributes'
    );
}
foreach ($fixtures['canonical']['canonical_json'] as $fixture) {
    check(
        Canonical::canonicalJson($fixture['args']['value']) === $fixture['output'],
        'canonical.canonical_json'
    );
}
foreach ($fixtures['canonical']['sha256_hex'] as $fixture) {
    check(
        Canonical::sha256Hex($fixture['args']['text']) === $fixture['output'],
        'canonical.sha256_hex'
    );
}
foreach ($fixtures['error']['fingerprint'] as $fixture) {
    $args = $fixture['args'];
    check(
        Errors::fingerprint(
            $args['code'],
            $args['type'],
            $args['operation_id'],
            $args['first_frame']
        ) === $fixture['output'],
        'error.fingerprint'
    );
}
foreach ($fixtures['error']['build_error'] as $fixture) {
    check(
        sameValue(
            $fixture['output'],
            Errors::buildError($fixture['args']['parts'], $fixture['args']['operation_id'])
        ),
        'error.build_error'
    );
}
foreach ($fixtures['record']['validate_record'] as $fixture) {
    check(
        sameValue($fixture['output'], Records::validateRecord($fixture['args']['record'])),
        'record.validate_record'
    );
}
foreach ($fixtures['record']['serialize_record'] as $fixture) {
    check(
        Records::serializeRecord($fixture['args']['record']) === $fixture['output'],
        'record.serialize_record'
    );
}
foreach ($fixtures['context_pack']['finalize_context_pack'] as $fixture) {
    check(
        sameValue($fixture['output'], ContextPacks::finalizeContextPack($fixture['args']['pack'])),
        'context_pack.finalize_context_pack'
    );
}
foreach ($fixtures['context_pack']['verify_content_hash'] as $fixture) {
    check(
        ContextPacks::verifyContentHash($fixture['args']['pack']) === $fixture['output'],
        'context_pack.verify_content_hash'
    );
}
foreach ($fixtures['context_pack']['validate_context_pack'] as $fixture) {
    check(
        sameValue($fixture['output'], ContextPacks::validateContextPack($fixture['args']['pack'])),
        'context_pack.validate_context_pack'
    );
}

echo "sdkwork-log PHP conformance: 12 operations passed\n";
