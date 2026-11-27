# Nominal type-valued attributes — 2026-11-27

Extended CLI now carries fixed TypeInfo/System.Type arguments through standard
CustomAttribute serialized type names. No extension tag or language semantic change
is introduced. Metadata scopes, rather than host reflection identities, determine
names. External runtime resolution requires the explicit declaration catalog.
Primitive constants use provider storage bindings without manufacturing imported
primitive TypeRef storage operands.

## Validation

- C# `--extended-type-values`: local/nested/imported/constructed/vector snapshots,
  exact image roundtrip, missing local identity and wrong assembly scope rejection.
- CLR control loads the emitted assembly with System.Type constructor parameters and
  inspects nominal, vector, constructed and primitive-array constants successfully.
- Four `cli_metadata::attributes` unit tests pass, including enum/type descriptor
  discrimination by CLASS versus VALUETYPE and null constant rejection.
- `cargo test --test cli_nominal_extended type_valued_attributes`: one pass; checks
  represented shapes and missing provider/malformed fixtures, then interpreter42.
- `cargo test -p neoclr-codegen --test linking type_valued_attributes`: one pass,
  native42. Fixtures are under `tests/fixtures/cli-type-values`.
- Raven main driver compiles `samples/metadata-forwarding/type-values/Consumer.rvn`
  with the rebuilt metadata DLL/PDB. Full-core interpreter returns Int32(42), exit42;
  native exits42 with the sample reflection-roots file and existing DAM2004 warning.
  The sample reads attribute data for Service[] and int[] and compares TypeInfo identity.
- `python3 scripts/build-api-docs.py --check` passes. No website build required.

Use `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
--extended-type-values OUTPUT` to regenerate fixtures. The saved project uses
`NeoClrRoot` for the repository path; the tested project was under target and used
absolute paths. Raven invocation: `rvnc.dll neoclr --project PROJECT`.
Runtime arguments: `--module CORE --system
 target/cli-full-core-qualification-20261126/Seed.neoil --object-root CORE`.
Interpreter: `--execution interpreter --show-result`. Native: `--execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib
--reflection-roots samples/metadata-forwarding/type-values/reflection-roots.json`.
CORE is the full-core System.Runtime path in sha256.txt. Success exit42 is intentional.
Rust builds use CARGO_INCREMENTAL=0. Host SDKs: local .NET10 target and Xcode macOS26.2.

## Limits and next work

Structural tuple/union/intersection/function constants still need their extended
mapping. Named type constants, null constants, attribute-value arrays, pointer/byref
and multidimensional type names are not admitted. Full external assembly scope must
match the explicit metadata graph; general CLR partial-name binding is unqualified.
The syntax bounds remain65536 UTF-8 bytes,256 nodes and depth16. C# inspection can
preserve unresolved external references; runtime catalog loading checks existence.

An earlier Raven consumer exposed a separate runtime gap: a value narrowed to imported
NominalTypeInfo cannot be passed to an inherited MemberInfo receiver. CLI stack
verification currently traverses local ancestry only. The checked-in sample directly
narrows to MemberInfo; this does not qualify imported implicit upcasts. Fix this in a
separate slice with positive and negative controls. No Raven compiler source or
Runtime Contract changes here; full-library compilation/default-format/handoff gates
remain open.

Comparison: ECMA-335 II.23.3 CustomAttribute serialization and .NET10
System.Reflection.Metadata.TypeName; see the preceding type-name codec evidence.
