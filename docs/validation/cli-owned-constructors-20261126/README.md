# Owned implicit Object constructor calls — 2026-11-26

Full-core tracing identified ExtendedCliWriter's implicit base-constructor injection
as the next owned Object TypeRef request. The fix selects a local MethodDef for an
owned native Object parameterless constructor; external roots keep MemberRefs.
Existing CLI constructor semantics and Raven source semantics remain unchanged.
The writer reports a missing owned constructor explicitly. No reader changes.

The existing OwnedBases fixture now constructs an implicit-base reference class
before returning the struct/enum result 42. The Raven fixture likewise constructs
Reference and checks that the reference is nonnull. Both authored and Raven images
return 42 in each execution engine. Authored exact snapshot and absence of AssemblyRefs
checks pass. API reference fingerprints pass. No public guest API changes.

Validation commands (repository SDK environment):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-bases /tmp/owned-ctor-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-bases/OwnedBases.rvnproj
cargo test --test cli_nominal_extended implicit_owned_core_bases
cargo test -p neoclr-codegen --test linking cli_implicit_owned_core_bases
python3 scripts/build-api-docs.py --check
```

Copy emitted fixture DLLs into tests/fixtures/cli-owned-bases before Rust tests.
Raven main 6dd8c1529 driver uses the newly built metadata DLL/PDB. No Raven compiler
source changes in this slice. Source-core runtime-contract ownership configuration
is unchanged. Reused existing CLI local-method/constructor research and contracts.

Full-core retry uses target/cli-method-bounds-20261121/full-core/full-core.rvnproj.
It advances to `duplicate/self assembly reference`; its origin is not yet traced.
Nullable attribute self-scoping is separately known to remain open. Full class-library
execution, default-format migration and the overall goal are not complete.
