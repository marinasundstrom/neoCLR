# Source-owned Object boxing — 2026-11-26

A source-core build exposed a self AssemblyRef created by the writer's Object-scope
request. A direct authored fixture reproduced it in the box/unbox.any path. Those
paths and value-test paths now reuse the owned native root; the runtime reader
resolves either a local Object TypeDef or one external Object TypeRef and rejects
ambiguity. The executable host still explicitly selects the Object identity.
No Object/ValueType hierarchy, boxing semantics, IL instructions or extension flags
change. External-scope behavior remains covered by existing tests.

Validation:
- C# authored source-owned Object/ValueType/Int32 boxing emits without self references
  and preserves the exact read/write snapshot.
- The Raven source-core project compiles using its own primitive/unit ownership
  manifest. Roundtrip<T> boxes/unboxes T; RootValue returns 42.
- Authored and Raven consumers return 42 in both interpreter and native execution.
- All 11 focused interpreter boxing tests pass, including imported roots, value and
  unconstrained generic boxes, constructed/generic tests and projected boxing.
- API reference fingerprints pass. No guest public signatures or compiler source
  changed; no website build was needed.

Reproduce with the matching local metadata API and repository SDK environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-owned-box /tmp/owned-box-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/owned-boxes/OwnedBoxes.rvnproj
cargo test --test cli_nominal_extended box
cargo test -p neoclr-codegen --test linking cli_source_owned_object_boxing_executes_natively
python3 scripts/build-api-docs.py --check
```

Copy generated images to tests/fixtures/cli-owned-boxes before Rust tests. Raven is
built with the local NeoClrMetadataProject and UseRavenCoreReference=false. Its sample
reuses the adjacent bounded source-core declarations, not the full class library.

Full-core retry still encounters another external Object request, now reported as
`extended core type requires an owned declaration: System.Object`. The writer gives
this actionable diagnostic before emitting an invalid self AssemblyRef. This slice
therefore fixes and qualifies the boxing path, not every self-reference source.
The retry uses the unchanged source list from
target/cli-method-bounds-20261121/full-core/full-core.rvnproj in a fresh directory.
Full-core/class-library execution, remaining persistence gaps and the default-format
switch remain unqualified. The next task is locating the remaining Object request.
