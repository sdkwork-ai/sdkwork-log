# sdkwork-log-php

Cross-language SDKWork logging primitives for PHP.

- Contract version: `0.1.0`
- Composer package: `sdkwork/log-php`
- Namespace: `Sdkwork\Log\`
- Runtime dependencies: PHP 8.2+ standard library only

## Install

```bash
composer require sdkwork/log-php
```

For local development from this repository:

```bash
cd packages/sdkwork-log-php
php tests/ConformanceTest.php
```

## Usage

```php
<?php
require 'vendor/autoload.php';

use Sdkwork\Log\Errors;
use Sdkwork\Log\Records;

$error = Errors::buildError([
    'code' => '50001',
    'type' => 'RepositoryError',
    'message' => 'load failed',
], 'datacenter.overview.retrieve');

$record = [
    'timestamp' => '2026-12-22T06:47:24.984Z',
    'level' => 'ERROR',
    'message' => 'datacenter overview query failed',
    'service' => 'example-backend',
    'serviceVersion' => '0.1.0',
    'environment' => 'production',
    'instance' => '7f3c8b7e-2e43-4e2a-9e5e-9c2a1d3f4b6a',
    'logger' => 'example.repository',
    'event' => 'datacenter.overview.load_failed',
    'traceId' => 'a7a462ed-6c34-42d8-9cf7-165b7f40ebc4',
    'error' => $error,
];
echo Records::serializeRecord($record);
```

Exports: `Redaction::isSensitiveKey`, `Redaction::redactText`, `Redaction::sanitizeAttributes`,
`Canonical::canonicalJson`, `Canonical::sha256Hex`, `Errors::fingerprint`, `Errors::buildError`,
`Records::validateRecord`, `Records::serializeRecord`, `ContextPacks::finalizeContextPack`,
`ContextPacks::verifyContentHash`, `ContextPacks::validateContextPack`.

The package performs no I/O and never installs a logger or writes to stdout/stderr.

## Verification

```bash
php tests/ConformanceTest.php
```

Tests load `../../specs/conformance/fixtures.json` and run all 12 shared operations.
