# sdkwork-log Documentation

`sdkwork-log` is a cross-language foundation library implementing canonical SDKWork logging
primitives. The authoritative contract is [`../specs/log.contract.json`](../specs/log.contract.json).

## Canon

- [Product requirements](product/prd/PRD.md)
- [Technical architecture](architecture/tech/TECH_ARCHITECTURE.md)
- [Repository README](../README.md)
- [Contract](../specs/log.contract.json)
- [Shared fixtures](../specs/conformance/fixtures.json)

## Ownership

Owner: sdkwork-log maintainers. Domain semantics are owned by `sdkwork-specs/LOG_SPEC.md`; the
foundation-library project form is owned by `sdkwork-specs/FOUNDATION_LIBRARY_SPEC.md`.

## Non-Goals

This library does not ship logging sinks, transports, storage, retention, application
configuration, or deployment artifacts. Host applications supply those and pass explicit values to
these pure functions.
