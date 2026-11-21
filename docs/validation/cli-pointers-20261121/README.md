# Typed-pointer persistence — 2026-11-21

Existing signatures use standard CLI PTR followed by the target, including VOID and
owner-scoped VAR. No extension section or new source semantics. See the extended CLI
design entry for ECMA-335 mapping, native limits and deferred operations.

Validation:
- Authored Cell<T> pointer field is zero-initialized, loaded and forwarded through a
  pointer parameter/return. Main returns 42 in the CLR control and both neoCLR engines.
- Void and nested pointer signatures round-trip; their execution is not qualified.
- Public field signature view retains pointer target VAR0; immutable snapshots retain
  exact bytes. Invalid String target and out-of-scope VAR reject in both readers.
- Raven sample reads default Cell.Pointer and passes it to Observe. Both engines
  return 42. Project AllowUnsafeBlocks selects existing unsafe syntax. No dereference,
  pointer arithmetic, ownership transfer or Ptr<T> API redesign occurs.
- Native profile keeps exact pointee identity in an address-width lane. GC tests prove
  raw addresses are neither traced roots nor initialized root slots. Existing native
  pointee restrictions remain; this does not broaden FFI signatures.
- 93 nominal interpreter tests, two focused native consumers, 12 GC-layout tests,
  203 C# metadata groups and API snapshot check pass. Adjacent logs retain evidence.
- Compiler source baseline Raven 8b49fc998 on unified main, refreshed metadata DLL.
  Runtime Contract configuration and compiler source are unchanged.
- Full-core attempts all 263 sources. Current first diagnostic is RuntimeTypeHandle
  nominal admission, not Ptr<T>.pointer storage. This does not qualify the whole core.

Reproduction with repository SDK environments and fresh outputs:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-pointers fresh/authored
dotnet path/to/rvnc.dll neoclr --project sample.rvnproj
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking pointer_storage
cargo test -p neoclr-codegen --lib gc_layout
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy the attached sample/full-core projects to fresh directories before invoking
`neoclr --project`. The sample points to the tested repository Raven source. Output
format selection remains explicit until full-core/default-switch gates pass.
