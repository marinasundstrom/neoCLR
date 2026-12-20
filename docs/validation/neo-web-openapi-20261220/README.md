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
  WebDemo declares it for GreetingInput. The full WebDemo JIT export run
  was stopped during compilation before the service registration changes.
  The live sample and schema checks below cover the interpreter.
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

## Scope

[Design comparison](../../design/neo-web.md#openapi-from-endpoint-descriptors-2026-12-20)
and [projection limits](../../../api-docs/neo-web.md#openapi-development).
The sample checks qualify a single document across route versions. They
do not establish exact schemas for arbitrary formatters or runtime mappers.
