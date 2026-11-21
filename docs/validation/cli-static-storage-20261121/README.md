# Static storage and initialization — 2026-11-21

Static/InitOnly FieldDef flags, ldsfld/stsfld and ordinary .cctor bodies now preserve
existing runtime semantics. See ../../design/readonly-fields.md for the .NET comparison,
invocation-scoped lifetime and exception-free retained-fault policy; none is redesigned.

Validation:
- Authored State.Main returns 42 after repeated reads with one initializer execution,
  on .NET and both engines. Snapshot bytes and readonly/static flags round-trip.
- Authored Derived.Main returns 42 on .NET and both engines. Its base has static fields;
  these must not contribute to the derived instance field offset.
- Raven Main and GenericMain return 42 in both engines, covering explicit initialization
  and independent Cache<int>/Cache<string> storage. Interpreter repeats entry invocation.
- Wrong field opcode and public initializer reject during admission; an ordinary write patched to readonly
  rejects under existing verification. Public writer cannot author such an invalid store.
- Synthetic nominal core adds fieldless canonical Int32/String identities because closed
  static keys require them. Production identity rules are unchanged.
- 83 nominal tests, 203 C# groups and the focused native executions are recorded in logs.
- Full core attempts all 263 sources; first diagnostic is System.Void declaration admission.
  Ordering does not prove other declarations pass. API snapshot check retained.

Raven source remains unified main 5cadb9164 with refreshed metadata library; later main
commits are documentation only. Runtime Contracts are unchanged. No website publication,
format-default switch or full-library qualification. Static addresses/imports and remaining
structural/generic/body gaps stay open.

Reproduce using repository SDK environments and fresh output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-static-storage fresh/authored
dotnet target/cli-static-storage-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenStaticStorage.dll samples/metadata-forwarding/static-storage/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_static_storage
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory for another project-emission attempt.
