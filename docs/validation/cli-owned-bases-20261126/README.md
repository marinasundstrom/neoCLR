# Implicit owned core bases — 2026-11-26

Tracing the remaining self-core reference identified implicit nominal ancestry:
the extended writer always requested a core TypeRef unless an explicit local base
had been bound. It now selects the matching owned top-level nongeneric TypeDef when
the full core identity equals the output identity. Other identities retain their
existing TypeRef path. Missing owned foundations reject rather than emitting a self
AssemblyRef. No class/struct/enum semantics or constructor behavior changes.

The C# fixture inspects Reference → Object, Payload → ValueType and Choice → Enum
TypeDef bases, checks zero AssemblyRefs and preserves the exact reader/writer snapshot.
It rejects a missing owned ValueType. RootValue constructs/reads the struct and
converts through the enum. The Raven source-core consumer exercises the same behavior,
with its runtime-contract manifest and adjacent minimal foundation/primitive sources.

The initial authored fixture illegally read a private field outside the struct;
verification correctly rejected it. The final fixture makes that field public.
The Raven fixture retains private storage accessed through its own method.

Reproduce with the matching local metadata API and repository SDK environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-bases /tmp/owned-bases-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-bases/OwnedBases.rvnproj
cargo test --test cli_nominal_extended implicit_owned_core_bases
cargo test -p neoclr-codegen --test linking cli_implicit_owned_core_bases_execute_natively
python3 scripts/build-api-docs.py --check
```

Copy generated images to tests/fixtures/cli-owned-bases before Rust tests. The Raven
net10 driver uses the local NeoClrMetadataProject with UseRavenCoreReference=false.
No Raven compiler source or Runtime Contract semantics changed. API fingerprints
pass; no guest API changes or website build.

The full-core retry uses the unchanged source list from
target/cli-method-bounds-20261121/full-core/full-core.rvnproj in a fresh directory.
It advances to `extended core type requires an owned declaration: System.String`.
The next task is the source-owned String operand/reference path. Full-core/library
execution and making extended CLI the default remain incomplete.

Final results: authored and Raven images each return 42 in both execution engines.
The interpreter also verifies reference/value/enum classification. All focused checks pass.
