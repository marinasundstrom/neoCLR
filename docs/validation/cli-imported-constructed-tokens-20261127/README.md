# Imported constructed type tokens — 2026-11-27

RuntimeTypeToken previously rejected imported generic constructions even though the
shared TypeToken writer and runtime ldtoken decoder already support them. It now uses
a standard GENERICINST TypeSpec, preserving CLASS/VALUETYPE and the exact TypeRef scope.
No runtime implementation, new opcode or metadata extension is needed.

## Validation

- Public fixture writes Box<Int32>, Box<Double>, Cell<Int32> and Box<method T> tokens.
  Raw assertions require ldtoken TypeSpec with the correct CLASS/VALUETYPE category;
  the snapshot round-trips exactly. A missing-TypeSpec token rejects during decoding.
- Interpreter inspection verifies each constructed handle identifies the explicit
  ConstructedTokenProvider definition and has one generic argument. Different arguments
  and class/struct definitions remain distinct; forwarding T=Int32 equals direct Box<Int32>.
- The minimal fixture declares primitive Int32/Double identities explicitly, like the
  existing nominal-token tests. Its initial missing-primitive failure was a test setup
  error, not a new runtime contract.
- Raven compiles typeof(Box<int>), typeof(Box<double>) and typeof(Cell<int>) against
  full production core. Equality, GetGenericArgument, IsConstructedGenericType and
  IsValueType checks return42 in both engines (interpreter result42, native exit42).
  Native emits existing DAM2004 about reflection in dynamic-dispatch implementations.
- DisplayName intentionally exposes the declaration name for these metadata-backed
  types; an initial DisplayName comparison returned0. The sample was corrected to use
  semantic identity APIs, preserving current introspection behavior.
- Native authored Main returns42, and the API snapshot check passes. Existing dead-code
  warnings remain.

The fixture test uses the selected minimal core plus explicit local primitive bindings;
the Raven executable uses the full extended System.Runtime and authored provider.
This bounded full-core consumer does not establish all class-library builds. No compiler
source, Runtime Contract settings or format defaults changed.

## Reproduction

Use the repository SDK environment and CARGO_INCREMENTAL=0. Copy matching metadata
DLL/PDB into Raven's compiler driver and refresh authored executable fixtures.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-constructed-tokens target/cli-imported-constructed-tokens-20261127
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-imported-constructed-tokens-20261127/RavenConstructedTokens.rvnproj
cargo test --test cli_nominal_extended imported_constructed_type_tokens
cargo test -p neoclr-codegen --test linking imported_constructed_type_tokens
python3 scripts/build-api-docs.py --check
target/debug/neoclr run target/cli-imported-constructed-tokens-20261127/bin/neoclr/RavenConstructedTokens.dll --execution interpreter --module target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll --module target/cli-imported-constructed-tokens-20261127/ConstructedTokenProvider.dll --system target/cli-full-core-qualification-20261126/Seed.neoil --object-root target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll --show-result
```

For native execution replace the last command's execution/show-result options with
`--execution jit --jit-compiler target/debug/neoclr-codegen --jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Both executions intentionally exit42. Full-library/default-format gates and final
integration handoff remain open.
