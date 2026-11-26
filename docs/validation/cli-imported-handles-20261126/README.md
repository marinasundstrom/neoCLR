# Imported RuntimeTypeHandle — 2026-11-26

The writer previously required an attached primitive declaration for every
PrimitiveType.RuntimeTypeHandle signature. Consumer assemblies now use standard
VALUETYPE TypeRef signatures scoped to their selected core when no local binding
exists. The nominal reader resolves the explicit provider's validated 0x83 binding
to existing RuntimeTypeHandle storage. No name-based storage inference, new extension,
Object hierarchy change, address semantics or default handle behavior is introduced.
This follows ordinary CLI scoped value-type signatures while retaining neoCLR handles.

## Validation

- Authored local binding tests and cross-assembly handle forwarding pass. Raw signature
  assertions cover VALUETYPE TypeRef result/parameter positions and selected declaration
  name; extended snapshots round-trip exactly.
- Missing provider and forged CLASS signature fail dependency decoding. Existing invalid
  primitive binding checks remain active in the authoring fixture.
- Interpreter handle tests:3 pass; native handle tests:3 pass. Each includes local,
  imported and previous Raven local-binding execution.
- New Raven `samples/metadata-forwarding/imported-type-handle/Consumer.rvn` compiles
  with the full extended System.Runtime. It checks typeof(int).DisplayName and returns42
  in interpreter and native execution. Native emits its existing DAM2004 warning about
  reflection inside dynamic-dispatch implementations; this bounded consumer succeeds.
- Full Localization.Abstractions now emits. DI.Abstractions advances to explicit
  parameter attributes. No full-library execution claim is made.
- Host API snapshot check passes. Compiler source, Runtime Contract and output defaults
  are unchanged; no unrelated website build is required.

## Reproduction

Use repository SDK environment; CARGO_INCREMENTAL=0 for Rust commands.
Rebuild metadata and copy DLL/PDB into Raven's existing driver before Raven compilation.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-type-handle fresh
cargo test --test cli_nominal_extended type_handle
cargo test -p neoclr-codegen --test linking type_handle
python3 scripts/build-api-docs.py --check
```

Refresh imported fixtures before Rust checks. The provider fixture is the existing
TypeHandleBinding.dll (same declaration identity/schema). The executable Raven project
is retained alongside this receipt; replace absolute source/core paths for another
checkout. Its full core is `target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll`.

```sh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-imported-handles-20261126/RavenImportedHandle.rvnproj
target/debug/neoclr run target/cli-imported-handles-20261126/bin/neoclr/RavenImportedHandle.dll --execution interpreter --module target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll --system target/cli-full-core-qualification-20261126/Seed.neoil --object-root target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll --show-result
```

For native execution use `--execution jit`, omit `--show-result`, and pass
`--jit-compiler target/debug/neoclr-codegen` plus
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Both executable checks intentionally return exit42.
