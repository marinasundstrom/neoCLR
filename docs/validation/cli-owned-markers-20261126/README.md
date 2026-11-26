# Owned parameter marker constructors — 2026-11-26

Full-core tracing identifies NullableAttribute emission through CoreScope as the self
AssemblyRef source. The writer now selects matching public local MethodDefs for nullable
and params marker constructors when it owns the core. External constructors retain
MemberRefs. Both readers preserve existing annotation flags and params metadata.
No changes to Raven semantics, nullable enforcement, or structural type encodings.

The authored fixture exercises scalar and vector constructors, asserts annotation flags,
params index, exact snapshot and no AssemblyRefs. Rust checks both annotations and
scalar/vector representation. Raven compiles object?/string? signatures and calls a
params function without explicit arguments. Its bounded marker declarations add Byte
ownership in the sample Runtime Contract. They are not full class-library attributes.
Both images exercise eight total outcomes per engine: six returns of 42 and two expected
InvalidCast failures. External params (including CLR execution) and nullable/core controls
pass, as do API reference fingerprints. No Raven compiler source changes.

Reproduction with the repository SDK environment and matching metadata DLL/PDB in the
Raven main 1b1697f90 net10 driver:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-strings /tmp/local-marker-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-strings/OwnedStrings.rvnproj
cargo test --test cli_nominal_extended owned_string_casts
cargo test -p neoclr-codegen --test linking cli_owned_string_casts_execute_natively
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-parameter-array /tmp/local-marker-external-params
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-boxing-core /tmp/local-marker-external-nullable
python3 scripts/build-api-docs.py --check
```

Copy emitted fixture images into tests/fixtures/cli-owned-strings before Rust checks.
Full-core retry uses target/cli-method-bounds-20261121/full-core/full-core.rvnproj.
It now reports missing public owned NullableAttribute constructor. The class-library
marker declaration is still required; IsExternalInit ownership remains separate.
The complete class library and default-format migration are not yet qualified.

.NET reference: https://github.com/dotnet/runtime/blob/main/src/libraries/System.Private.CoreLib/src/System/Runtime/CompilerServices/NullableAttribute.cs
The existing scalar byte/vector byte[] contract is retained; no new attribute design.
