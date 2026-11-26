# Ordinary parameter attributes — 2026-11-26

DI abstractions previously failed on DynamicallyAccessedMembersAttribute parameters.
The reflection-retention contract already exists; dropping its attribute to admit a
build would lose semantics. Persist ordinary parameter attributes in standard Param
and CustomAttribute rows, and support imported Int32 enum constructor arguments using
VALUETYPE TypeRefs and ordinary fixed argument blobs. Runtime loading validates enums
against explicit providers. No new #Nex tag or compiler/Runtime Contract change is needed.

C# snapshots retain the external reference and read-only fixed/named parameter data.
Dependency validation remains a linking operation. Runtime attributes retain their
original Param target token on the owning method, so existing introspection and
retention analysis can distinguish them from attributes on the method itself.
Parameter-array and nullable marker paths keep their existing special validation.

## Evidence

- Authored provider/consumer fixture: imported enum value42 and identity, Param owner,
  read-only snapshot data and exact extended snapshot roundtrip pass.
- Runtime assertion checks the exact parameter token and scoped enum argument identity.
  Missing providers and a same-named ordinary struct substituted for the enum reject.
  Consumer returns42 in interpreter and native execution.
- Raven sample `samples/metadata-forwarding/parameter-attributes/Consumer.rvn` passes
  typeof(Service) to a parameter annotated for public constructors. It compiles against
  full extended System.Runtime and returns42 in both engines; native emits no diagnostics.
- Existing method-attribute CLR controls and parameter-array CLR controls pass.
- API documentation snapshot and Rust library check pass.
- Complete DI.Abstractions source project now emits. This is not a claim that all DI
  runtime flows or full dependent-library builds are qualified. Logging still reaches
  generic virtual-call persistence; full-library/default-format gates remain open.

## Reproduction

Use repository SDK environment, CARGO_INCREMENTAL=0 and the matching rebuilt metadata
DLL/PDB copied into Raven's driver. Refresh authored fixtures before Rust tests.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-parameter-attributes fresh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-parameter-array fresh/params
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-attributes fresh/methods
cargo test --test cli_nominal_extended ordinary_parameter_attributes
cargo test -p neoclr-codegen --test linking ordinary_parameter_attributes
python3 scripts/build-api-docs.py --check
```

The saved Raven project records exact source/core/contract paths. Compile its copy in
`target/cli-parameter-attributes-20261126` with rvnc `neoclr --project`. Run the resulting
`bin/neoclr/RavenParameterAttributes.dll` with `target/debug/neoclr run`, supplying
`--module` and `--object-root` pointing to
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll`, and
`--system target/cli-full-core-qualification-20261126/Seed.neoil`.
Use `--execution interpreter --show-result`, or `--execution jit` with
`--jit-compiler target/debug/neoclr-codegen` and
`--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Both intentional exit codes are42. No website build is needed for this host metadata change.

Ordinary return/field/property/generic-parameter attributes and type-valued/array
attribute arguments remain separate extended writer gaps; native support is unchanged.
