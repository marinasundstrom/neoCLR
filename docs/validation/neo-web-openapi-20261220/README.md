# Neo.Web OpenAPI qualification — 2026-12-20

Development work on macOS ARM64 after Preview 20. Rebuilt Neo.Web, the
framework tests and WebDemo against the Preview 20 library set with stable
Raven main compiler `afe025c10`. No bootstrap compiler dependency.

## Contract and consumer

- [Two framework cases](../../../extensions/Neo.Web/test/Neo.Web.Tests/OpenApiTests.rvn)
  exercise default and custom routes, service registration, snapshots,
  escaping, shared response codes, query and body metadata, disabled XML,
  oversized strings and conflicting path templates. Both passed on the
  interpreter and JIT in a focused executable with handler attributes retained.
  JIT analysis warns that GetProperties needs explicit property retention.
  WebDemo declares it for GreetingInput. The full WebDemo JIT export matched the interpreter export
  byte for byte and validated as OpenAPI 3.1.1.
- All 26 Neo.Web tests passed on the interpreter on an unchanged rerun.
  The first run during concurrent builds passed 25 tests including both
  OpenAPI cases. The HTTP consumer reported TimedOut on that run.
- WebDemo on the interpreter emitted one JSON document with `--openapi`.
  Python's openapi-spec-validator accepted it as OpenAPI 3.1.1. There
  were 20 paths and 21 operations. Two live GETs to `/openapi/v1.json`
  returned HTTP 200 application/json with the same parsed document.
  The sample maps the document before the operations it describes.
- [Consumer checks](../../../scripts/validate-neo-web.py) cover the constrained
  version path with GET and POST, operation name and tags, Int32 path capture,
  query alias, JSON and XML request schemas, typed outcomes, dynamic default
  and omission of the document itself and the wildcard echo route.
- The native reference now uses the Preview 20 dependencies with the rebuilt
  Neo.Web library. RavenDoc rendered all three new members. The API snapshot
  check and four native snapshot harness tests passed. The local website build
  checked 8,009 pages including the new reference and guide links.

## Route version selection

The focused interpreter tests passed with additional checks for invalid
selectors, case-sensitive matches, shared endpoints and an independent
offline info.version label. WebDemo maps its version 2 document before
registering the versioned item handlers. The live interpreter returned
19 paths and 20 operations for version 2. Comparing the complete path maps
showed that only the version 1 item path was omitted. The version 2 JSON
passed OpenAPI 3.1.1 validation. Live JIT requests for both the aggregate
and version 2 documents returned byte-identical JSON to the interpreter.
RavenDoc rendered both optional parameters
and the refreshed snapshot passed the source fingerprint check.

## Reusable DTO schemas

The echo sample returns the same GreetingInput type it accepts. The aggregate
document contains 21 paths and the version 2 document contains 20. Both use a
single component for GreetingInput, referenced from JSON and XML request and
response entries. Both live interpreter documents passed OpenAPI 3.1.1 schema
validation. A JSON POST round-tripped the Name property through the handler.
The focused executable covers a recursive array of DTOs, readOnly metadata
and an inline single-use object. Both focused tests passed on the interpreter
and JIT. The live JIT documents matched the interpreter byte for byte for
both URLs. The refreshed API snapshot passed.

## Scope

[Design comparison](../../design/neo-web.md#openapi-from-endpoint-descriptors-2026-12-20)
and [projection limits](../../../api-docs/neo-web.md#openapi-development).
The sample checks cover both the aggregate document and version 2. They
do not establish exact schemas for arbitrary formatters or runtime mappers.
