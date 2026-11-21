# Imported ordinary struct operands — 2026-11-21

Baseline neoCLR da0f7c540 / Raven 0326787a2. Ordinary imported record values now
use TypeRef operands for box/isinst/unbox.any and ldobj/stobj. Provider category,
visibility, enum status and storage binding are resolved before body lowering.
No wire extension or compiler source change. Raven uses unified-main compiler build
548420ba5 with the matching rebuilt metadata DLL; fixture/compiler hashes are recorded.

## Qualification

- `--extended-imported-boxes` C# authoring passes. The fixture copies an imported
  argument through initialized managed storage, boxes/tests/unboxes it, and returns
  its value. .NET execution verifies 42 and isinst box identity/null/mismatch.
- `Boxes.rvn` compiles with explicit RavenValueBoxes provider and native core reference.
  Its successful path requires the imported type test before unboxing; a wrong result
  would reach an invalid String unbox. `Matches` supplies a Boolean type-test consumer.
- Interpreter tests execute both round-trips and guest no-argument probe harnesses for
  null and unrelated String. The host invocation API does not accept Object parameters
  as host records; probes therefore execute calls inside guest code.
- Native macOS ARM64 tests load the actual PE pairs, compile and execute both entry
  functions for each pair (four executions), checking 42 for round-trip and probes.
- All 56 nominal tests pass. Existing C# nominal authoring regression passes, including
  ordinary .NET comparisons. API reference fingerprint check passes; no guest API
  signatures or snapshot generation change, and no website build is required.

The Raven fixture was refreshed with the final metadata DLL and both focused engine
checks rerun against the persisted bytes. The broader regression evidence precedes
that artifact-only refresh; unaffected cases are reused. Facade MVIDs vary per run.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-boxes fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/regression
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-nominal-extended/RavenValueBoxes.dll -o fresh/RavenImportedBoxes.dll samples/metadata-forwarding/imported-values/Boxes.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking imported_struct_boxes_execute_natively
python3 scripts/build-api-docs.py --check
```

Use repository .NET/Xcode SDK environments and fresh output directories.

## Limits and observed follow-up

Imported enum, primitive/Character, generic/nested and structural value operands remain
unsupported. Box classification comes from the provider, not the token spelling.
Castclass value targets remain invalid. Missing-provider decode fails. Existing
local TypeDef behavior and exception-free runtime failures remain unchanged.

The existing verifier rejects taking an uninitialized local's address before stobj;
the fixture initializes that local first. Track this as separate CLI definite-assignment
alignment, not a permanent source-language restriction. No broader imported primitive
or class-library completion is claimed; the existing Character storage and generic
TaskRunWork<T> source-core gates remain. The full migration goal remains active.
