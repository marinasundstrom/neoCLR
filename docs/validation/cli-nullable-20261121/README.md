# Explicit nullable annotation persistence — 2026-11-21

The extended writer now uses the existing .NET-compatible NullableAttribute byte and
byte[] constructors on standard Param rows. Sequence zero identifies return metadata;
unnamed annotated parameters receive rows too. Type signatures and runtime null behavior
are unchanged. No TypeSpec code, #Nex bit, context compression or new public API.

The C# reader restores MethodDefinition.NullableAnnotations and its introspection views.
The runtime reader restores MetadataOrigin.nullable_annotations plus parameter/return
tokens. These compiler markers remain nonexecuting metadata, not constructor dependencies.
Scalar versus vector flags remain distinct; absent annotation does not imply non-null.
This reuses [the existing callable contract and .NET research](../../design/callable-nullability.md).

Validation:
- C# scalar/vector nested array flags, unnamed parameter/return rows, return-only metadata,
  introspection, and exact extended snapshot round-trip. Existing ordinary CLR controls
  still inspect the flags with NullabilityInfoContext and execute identity methods.
- Both readers reject invalid flag values, excessive vector lengths and bad prologs.
  Duplicate owners, constructor shape, positions, row order and payload bounds are
  checked; transform-shape interpretation remains the compiler's responsibility.
- Raven compiles an annotated library and a separate artifact-only consumer calling
  Echo(null), without compiler changes or diagnostic suppression. The consumer returns
  42 in the interpreter and native engine. Nested array annotations are also emitted.
  Compiler source baseline: unified main 8b49fc998, with the matching metadata library.
- Full 263-source class-library emission passes the GCKeepAlive annotation rejection
  and advances to unsupported value.pack. Full-library execution/default-format gates
  remain incomplete. This does not qualify native GC service binding.

The bounded reader currently recognizes external NullableAttribute constructors on
parameter/return rows; local marker declarations, context attributes and field/property
annotation support are not added. Other parameter attributes and defaults remain separate
migration gaps. No .NET language nullability rules or runtime checks are redesigned.

Reproduce with repository SDK environments:

```sh
NEOCLR_NULLABLE_EXTENDED_ARTIFACT=fresh/NullableContracts.dll dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --nullable-annotations
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenNullable.dll samples/metadata-forwarding/nullable-annotations/Library.rvn
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference fresh/RavenNullable.dll -o fresh/RavenNullableConsumer.dll samples/metadata-forwarding/nullable-annotations/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_nullable_annotations
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Results: 116 nominal interpreter tests pass; the native artifact-only consumer returns
42. All 203 C# contract groups passed before adding the final return-only case, followed
by a passing focused nullable group including that case. API snapshot validation passes.
Existing unrelated warnings remain.
