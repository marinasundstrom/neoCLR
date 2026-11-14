# JSON token/converter foundation — 2026-11-14

Qualified on macOS ARM64 with companion Raven commit `68481835e`. This is a
bounded development slice, not complete System.Text.Json parity or release evidence.
See the [member contract](../../../api-docs/json-converters.md),
[design comparison](../../design/json-api-foundation.md) and [sample](../../../samples/json-converters/README.md).

## Results

- Nine native converter tests pass: root/property/array/map selection, exactly-once
  reads, nested delegation, reader consumption boundaries, incomplete writer output,
  frozen/copy options, token spelling/ownership, writer structure, attribute precedence,
  scalar overrides, null-token consumption and incompatible converter selection.
  Unsupported built-in scalars/interfaces still return mapping failures without
  requiring attribute retention.
- The public sample passes, including typeof-based type/property attributes and
  awaited MemoryStream serialization/deserialization.
- Existing suites pass: 24 JSON DOM tests and 21 JSON stream tests. Their unaffected
  evidence is reused after the final unsupported-interface lookup guard.
- The expanded object/array/collection/node mapper consumer passes in native and
  interpreter execution with explicit model custom-attribute retention. Its earlier
  whole-tree semantic prevalidation assertions were migrated to the documented
  exactly-once mapping contract; malformed syntax still precedes all model code.
- Metadata SDK round-trip passes for nominal/array type constants and malformed
  parameter rejection. Two runtime attribute-contract tests pass, including invalid
  represented-type rejection without executing constructors. A native empty-policy
  reflection test passes without granting model construction access.
- The compiler's generic-base consumer returns 42 in the interpreter; independent
  symbol import preserves type/property converter attribute identities.
- Native API rendering, source fingerprints, four snapshot tests, four layout tests
  and nine project-retention tests pass. No full website build or publication ran.

## Reproduction and provenance

`scripts/prepare-json-foundation-bundle.py` rebuilds System.Data against a verified
base bundle. Pass the matching Raven compiler directory/revision, current runtime
via `--runtime`, and native backend via `--aot`; the output manifest records hashes.
Then run `scripts/validate-json-converters.py` with that bundle and backend. Its
optional `--case tests`/`--case sample` supports focused revalidation.

The mapper corpus uses `scripts/validate-native-json.py --case json --packaged-tools`;
JSON regression suites use `scripts/test-runtime-library.py --suite json-dom
--suite json-streams --mode native`. Full local logs are under
`target/json-converters-20261114`; [evidence.json](evidence.json) records exact input,
artifact and report hashes. The final bundle is `build11/bundle`; the unchanged
async sample is qualified by `validation3`, final converter tests by `validation4`,
mapper corpus by `mapper-regression4`, and DOM/stream suites by `regression3`.

The foundation remains buffered, with current output quotas and no general nullable
model support, generic attribute declarations, converter factories, incremental
streaming, union/hierarchy defaults or CLI type-attribute blob projection. The author
requested subsequent converter slices; those are separately qualified and committed.
