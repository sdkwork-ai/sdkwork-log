# sdkwork-log-java

Cross-language SDKWork logging primitives for Java.

- Contract version: `0.1.0`
- Maven coordinates: `com.sdkwork:sdkwork-log-java`
- Java baseline: 21
- Runtime dependency: Jackson databind for JSON

## Install

```xml
<dependency>
  <groupId>com.sdkwork</groupId>
  <artifactId>sdkwork-log-java</artifactId>
  <version>0.1.0</version>
</dependency>
```

For local development:

```bash
cd packages/sdkwork-log-java
mvn -q test
```

## Usage

```java
import com.sdkwork.log.Errors;
import com.sdkwork.log.Records;
import java.util.Map;

var error = Errors.buildError(Map.of(
    "code", "50001",
    "type", "RepositoryError",
    "message", "load failed"
), "datacenter.overview.retrieve");
var record = Map.ofEntries(
    Map.entry("timestamp", "2026-12-22T06:47:24.984Z"),
    Map.entry("level", "ERROR"),
    Map.entry("message", "datacenter overview query failed"),
    Map.entry("service", "example-backend"),
    Map.entry("serviceVersion", "0.1.0"),
    Map.entry("environment", "production"),
    Map.entry("instance", "7f3c8b7e-2e43-4e2a-9e5e-9c2a1d3f4b6a"),
    Map.entry("logger", "example.repository"),
    Map.entry("event", "datacenter.overview.load_failed"),
    Map.entry("traceId", "a7a462ed-6c34-42d8-9cf7-165b7f40ebc4"),
    Map.entry("error", error)
);
System.out.print(Records.serializeRecord(record));
```

Classes: `Redaction`, `Canonical`, `Errors`, `Records`, `ContextPacks`. All operations are static,
pure, and perform no I/O.

## Verification

```bash
mvn -q test
```

Tests load `../../specs/conformance/fixtures.json` and run all 12 shared operations.
