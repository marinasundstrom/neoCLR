# Vector-array fields and operations — 2026-11-21

Array-valued instance fields now retain ordinary SZARRAY signatures. Executable bodies
use standard newarr and typed ldelem/stelem, with scalar TypeSpecs or existing nominal/
structural/VAR element tokens. Existing runtime instructions implement allocation,
access, storage, defaults, aliasing and faults. See [the format contract](../../design/extended-cli-v1.md).

## Validation

- Raven samples/metadata-forwarding/array-fields/Consumer.rvn supplies five entries:
  generic class storage and element loads, readonly struct storage, replacement,
  jagged arrays and shared mutable contents. All return 42 in interpreter/native ARM64.
  The arrays are created by the emitted program, not injected by the test host.
- Authored readonly array-field storage returns 42, fresh integer storage returns 0,
  empty-array access faults IndexOutOfRange, and null-array access faults NullReference
  in both engines. The exact PE runs on .NET with matching values and corresponding
  exceptions. The field flag does not freeze the array contents.
- C# snapshots preserve exact bytes and ArrayElement inspection. Void-element fields
  reject in both readers; runtime admission rejects nil newarr element tokens. Decoder
  tests cover complete and truncated operands for all three instructions.
- All 77 nominal tests passed before the final null/generic-element additions; the two
  focused array tests pass on the final fixtures. Three native array tests pass,
  including prior array-forwarding identity coverage. All 203 C# contract groups,
  decoder checks and API fingerprints pass. Logs are retained.
- The fresh full-core project includes all 263 source files. This attempt reports
  System.String declaration admission. First-error ordering varies, so this is not
  evidence that every other declaration passes. No source files were excluded/edited.

Compiler source is 5cadb9164 on unified main with the rebuilt metadata DLL. Runtime
Contract and AsyncLibrary settings are unchanged. The earlier Raven sample's
field/parameter name collision and unsupported array.new emission were resolved by
unambiguous parameter naming and the standard opcode persistence implemented here;
no Raven compiler semantics changed.

The profile currently requires I4 lengths/indices. ldlen/native-sized counts, ldelema,
specialized load/store variants and VAR-bearing array TypeSpecs remain gaps. Scalar
TypeSpecs are an ordinary CLI encoding now accepted by these bounded readers; older
bounded readers can reject them. Wider element/covariance coverage is not claimed.
Constraints and full-core/default-format qualification remain open.

## Reproduction

Use repository .NET/Xcode SDK environments and fresh Raven output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-array-fields fresh/authored
dotnet target/cli-array-fields-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenArrayFields.dll samples/metadata-forwarding/array-fields/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking array_
cargo test --lib cil::array_token_tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and invoke the same compiler with
`neoclr --project <copy>`. Fixture SHA-256 values identify the final inputs.
