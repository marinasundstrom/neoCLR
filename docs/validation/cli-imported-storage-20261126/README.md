# Fields storing imported nominal types — 2026-11-26

Extended field signatures now admit imported nominal types, including constructed
generic class and struct types. They retain ordinary FIELD signatures using
CLASS/VALUETYPE or GENERICINST with AssemblyRef-scoped TypeRefs. No new opcode,
extension flag, layout rule, source semantic or Runtime Contract is introduced.

The writer previously rejected ImportedType storage before writing its already
supported signature. The runtime field reader likewise excluded Type::Scoped.
Both now use the existing signature/dependency validation. The C# reader's local
value-layout traversal no longer indexes its TypeDef list with a TypeRef RID;
external layout validation belongs to resolved loading/linking. This matters for
value holders containing imported reference or value fields.

The metadata test covers imported Box<int>/Cell<int> field signatures, a value holder
containing both, introspection and exact snapshots. An authored consumer stores and
reads a null imported class reference in an ordinary field and returns 42 in both
engines. Struct field layout/signature loading is covered; nonempty imported struct
field mutation is not claimed by that execution test.

The Raven executable stores ArrayList<int> in a private read-only field, allocates
it and reads Capacity through the field. It targets the full production extended
System.Runtime artifact. Both execution modes return 42. This consumer verifies the
actual collection constructor and getter paths with the preserved Raven semantics.
The known Count finality projection issue remains deferred to compiler integration.

This slice is storage of imported types in locally declared fields. Access to fields
declared on an imported owner through MemberRef, including imported constructed field
references, remains migration work. Full dependent-library and default-format gates
remain open. No compiler source change. The prerequisite native owned-member naming fix was
committed separately as 287683828; its direct-allocation evidence isolates that issue.

## Reproduction

Use the repository SDK environment and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-storage target/cli-imported-storage-20261126
cargo test --test cli_nominal_extended imported_nominal_field_storage
cargo test -p neoclr-codegen --test linking imported_nominal_field_storage
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/imported-storage/Consumer.rvnproj
```

Run the produced RavenImportedStorage.dll with the core selected in that project:
`--module target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll`,
`--system target/cli-full-core-qualification-20261126/Seed.neoil` and `--object-root`
pointing to the same core. Interpreter uses `--execution interpreter --show-result`;
native uses `--execution jit --jit-compiler target/debug/neoclr-codegen --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.
Both return process exit code 42. Runtime/codegen binaries must match this source.

API snapshot check passes. No website build is required for this persistence change.
