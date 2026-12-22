# sdkwork-log specs

Authoritative cross-language contract for the `sdkwork-log` foundation library.

| File | Purpose |
| --- | --- |
| [`log.contract.json`](log.contract.json) | Module and operation definitions (v0.1, 12 operations) and exact semantics |
| [`naming.aliases.json`](naming.aliases.json) | Idiomatic export names per language |
| [`conformance/fixtures.json`](conformance/fixtures.json) | Shared behavioral test vectors (the oracle) |
| [`conformance/coverage-thresholds.json`](conformance/coverage-thresholds.json) | Per-language fixture coverage minimums |

Rules:

- Every contract operation has at least one fixture; every declared language must execute every
  fixture.
- A behavior change updates the contract, fixtures, aliases, all language packages, and package
  READMEs in one change.
- Fixtures use obvious canaries only; no real secrets, tokens, PII, or customer data.
- `sdkwork-specs/LOG_SPEC.md` owns the domain semantics; `sdkwork-specs/FOUNDATION_LIBRARY_SPEC.md`
  owns the repository and conformance form.

Verification:

```bash
node scripts/verify-contract.mjs
node scripts/check-modules.mjs
node scripts/audit-conformance-coverage.mjs
pnpm verify
```
