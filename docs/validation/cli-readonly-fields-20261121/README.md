# Readonly instance fields — 2026-11-21

Ordinary CLI InitOnly (0x20) now persists into existing readonly-field provenance.
The C# reader retains the flags, and runtime verification enforces existing access
rules. No new semantic, instruction or extension bit. See the readonly section of
[the format contract](../../design/extended-cli-v1.md).

## Validation

- Raven sample samples/metadata-forwarding/readonly-fields/Consumer.rvn initializes
  readonly fields in a generic class and a struct, and reads a readonly contained
  struct. All three entries return 42 in interpreter and native ARM64.
- An authored readonly class returns 42 in both engines and on .NET from the same PE;
  CLR reflection reports IsInitOnly. Snapshot bytes and field flags are unchanged.
- A mutable post-construction store patched to target an initonly field is rejected
  by runtime verification. The C# reader retains the body; it is not a full executable
  verifier. We do not claim the .NET JIT rejects arbitrary unverifiable IL.
- Five existing readonly-field regressions pass, including managed-address writes,
  constructor address initialization and the existing associated init-accessor rule.
- The focused native test executes all four valid entries. All 203 C# metadata groups
  and API fingerprints pass. Unaffected broad runtime suites were not rerun.
- All 263 class-library sources remain in the fresh full-core project. Emission now
  passes Range.start/end and stops at System.Collections.KeyValuePair<K,V> declaration
  admission. This proves writer progress, not full class-library execution.

Raven compiler source remains 5cadb9164 on unified main with the refreshed metadata
DLL. Runtime Contract/AsyncLibrary configuration remains in the retained project.
No source exclusions/edits or source semantics changes. Static-field persistence,
init-accessor metadata, record declarations and full-library/default-format gates
remain open. Fixture SHA-256 values and terminal logs are retained.

## Reproduction

Use repository .NET/Xcode SDK environments and fresh Raven output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-readonly-fields fresh/authored
dotnet target/cli-readonly-fields-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenReadonlyFields.dll samples/metadata-forwarding/readonly-fields/Consumer.rvn
cargo test --test cli_nominal_extended readonly_fields
cargo test -p neoclr-codegen --test linking readonly_fields
cargo test --test readonly_fields
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory and run `neoclr --project <copy>` with
the same compiler bundle for the full-core gate.
