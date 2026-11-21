# Imported Character storage — 2026-11-21

This slice extends exact-provider CLI loading to existing UTF-8 Character storage.
Standard VALUETYPE TypeRefs and box/isinst/unbox.any/ldobj/stobj are retained. The
provider's existing #Nex binding is authoritative; no consumer category hints are added.
Object/ValueType ancestry and Raven semantics are unchanged. Unlike .NET Char, this
explicit neoCLR binding represents a grapheme, not a UTF-16 code unit.

## Validation

- C# `--extended-imported-grapheme` authoring/reader roundtrip passes. It initializes
  managed storage, copies Character through stobj/ldobj, then boxes/tests/unboxes it.
- Raven `--grapheme-driver` builds provider and qualified Character consumer with the
  current compiler and metadata library. The regression checks imported nominal metadata.
- All 57 nominal interpreter tests pass, including authored and Raven Character imports.
  The new test round-trips ASCII, combining marks, ZWJ emoji and flag graphemes and
  rejects missing provider decoding.
- Native ARM64 test executes both PE pairs through UTF-8 Character bindings, expecting 42.
- Primitive owner unit test verifies correct/wrong/missing/unbound/duplicate owners and
  preserves the legacy System scope. Ownership IDs are assigned as they are during linking.
- Six existing Raven Character profile tests passed before and after the change.
- C# extended nominal authoring regression passes, including ordinary CLI comparison.
- API reference fingerprints pass. No public signatures or website build change.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-grapheme fresh/authoring
dotnet run --project <Raven>/tools/NeoClrMetadataProbe -- --grapheme-driver <matching-rvnc.dll> <neoclr-root> <fresh-output>
cargo test --lib primitive_owner_tests
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking imported_grapheme_executes_natively
python3 scripts/build-api-docs.py --check
```

Use repository SDK environments. Rebuild Raven with NeoClrMetadataProject pointing to
this metadata project. The source sample and binary fixtures are committed; transient
build output is under target/cli-imported-grapheme-20261121. Native checks ran on macOS ARM64.

## Limits

Raven forwarding validates qualified bootstrap-to-selected-provider mapping. Its richer
boxing variant encountered an unregistered bootstrap Object dependency; that is a separate
follow-up, not covered by this source sample. Authored boxing is covered in both engines.
Other imported scalar/enum stack mappings, generic/nested operands, unresolved declaration
cycles, uninitialized-local ldloca and generic TaskRunWork<T> source-core compilation remain
open. Full-core build and default-format migration are not qualified by this slice.
