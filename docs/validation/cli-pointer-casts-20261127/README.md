# Extended pointer casts — 2026-11-27

## Unmanaged pointer-cast persistence (2026-11-27)

Existing pointer-to-pointer casts now persist through standard `conv.u` followed by
a private local whose CLI PTR signature records the destination type. Slots are
reused by target signature and bounded by the existing local budget. No new opcode,
feature flag or nominal pointer wrapper is introduced. Nominal stack adaptation
retargets pointer values at typed storage/call/return boundaries using the existing
`PointerCast` operation. Pointer `conv.u` preserves its address/tracking representation
until that typed boundary; general pointer/native-integer interchange remains a gap.
Managed references and integers do not gain implicit unmanaged-pointer conversions.
Mixed-pointee equality remains rejected unless the source explicitly casts to a
common type, preserving the existing verifier contract.

Qualification exposed a native backend gap: PointerCast was rejected despite existing
interpreter/runtime support. Native raw-pointer admission now requires a raw-pointer
operand and supported destination; emission preserves the address lane without
allocation or dereferencing. This fills existing operation support rather than adding
a new language cast. Full unsafe memory access and tracking behavior are not newly
qualified by address-only tests.

Five .NET controls compare zero/nonzero addresses after an Int32*/Byte*/Int32* round
trip. Authored and Raven libraries pass the same five cases in interpreter and native
execution. A full-core Raven executable also returns 42 on .NET and both neoCLR engines.
Existing pointer storage/equality/signature tests and integer-fabrication rejection
pass. Compiler source, Runtime Contracts and output defaults are unchanged; unsafe
source remains explicitly enabled.

All active direct cases in the audited native-writer operation inventory now have
extended mappings. `array.reserve` remains deliberately retired. This bounded inventory
does not prove every guard/type/import combination or full-platform readiness.
Full-library compilation, default-format simplification and final integration handoff
remain open.

## Validation and reproduction

- Authoring: five .NET address controls and exact extended snapshot round trip.
- Six pointer-focused nominal tests: authored/Raven casts, malformed signatures,
  generic storage, equality and rejected integer-to-pointer fabrication.
- Four pointer-focused macOS ARM64 native backend tests, including authored/Raven
  casts using all five address pairs. No dereference or performance claim.
- Full-core Raven executable and the same source on .NET return 42; native-library
  host controls provide the separate nonzero-address execution evidence.
- API reference/source fingerprints checked; no website build.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-pointer-casts target/cli-pointer-casts-20261127/authored
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended pointer
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking pointer
python3 docs/validation/cli-pointer-casts-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Build runtime/codegen binaries and sync the matching metadata DLL/PDB into Raven's
driver first. The runner uses recorded checkout-specific core/seed/JIT paths and
artifact hashes. Copy the authored PointerCasts.dll and separately compiled library
RavenPointerCasts.dll into the fixture directory when regenerating. Executable Main
cannot be loaded as a dependency; Library.rvnproj emits the same source without an
entry point. An initial host test used the executable and was corrected accordingly.
The initially rejected native PointerCast is fixed in this slice; final logs show the
passing reruns.

Reuse the [pointer equality research](../cli-pointer-equality-20261126/README.md) and
[existing pointer contract](../../heap-and-pointers.md). This is a bounded persistence
and backend-support change, not complete .NET pointer/native-int stack interoperability.
