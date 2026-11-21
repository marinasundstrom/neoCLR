# Extended CLI nullable metadata admission audit — 2026-11-21

The next full-core rejection is now identified precisely:

```
extended CLI method metadata outside profile: neoCLR.Runtime.GCKeepAlive (nullable annotations)
```

The writer diagnostic now reports the actual unsupported metadata categories and formats
global method names without a spurious empty declaring-type component. Admission rules
and emitted artifacts are unchanged. This is an audit/diagnostic slice, not nullable
persistence implementation or full-core qualification.

Evidence:
- The full 263-source class-library project with the matching metadata library reports
  nullable annotations as the sole rejected category on GCKeepAlive. Raven compiler
  source baseline is unified main 8b49fc998; no source or Runtime Contract change.
- `NullableAnnotationChecks` emits the same string identity signature successfully in
  extended CLI before adding explicit flags, then verifies a specific rejection after
  adding them. This temporary migration assertion must become a preservation assertion
  when extended nullable support is implemented; rejection is not a permanent contract.
- The existing focused test passes ordinary CLI byte/vector parameter and return
  annotation round-trips, .NET NullabilityInfoContext interpretation, actual CLR
  identity-method execution, legacy native introspection, malformed data and clearing.
- No execution-engine changes; previous terminal-failure engine evidence remains valid.
  No new public API or website capability was introduced.

Reproduce with repository SDK environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --nullable-annotations
dotnet path/to/rvnc.dll neoclr --project fresh/full-core.rvnproj
```

## Next implementation boundary

Reuse [the existing callable-nullability contract](../../design/callable-nullability.md)
and its research. Keep physical reference signatures unchanged and use standard
NullableAttribute byte/byte[] payloads, not new TypeSpec codes or #Nex bits.

1. Extended writer: create Param rows for annotated unnamed parameters and sequence-zero
   returns, deduplicate core-scoped NullableAttribute constructors, preserve scalar versus
   vector payloads, and emit standard CustomAttribute rows.
2. C# reader: admit those parameter attributes and return rows, validate the same bounded
   flags/duplicates/positions as the existing reader, and fill MethodRow.NullableAnnotations.
   Preserve raw snapshot bytes and the existing introspection API. Annotation constructors
   are inspection metadata and must not become executable service dependencies.
3. Runtime reader: parse the standard attributes into existing MetadataOrigin nullable
   annotations; preserve parameter/return tokens, bounds and scope. Current generic
   attribute decoder supports Boolean/Int32/String, so byte/vector compiler metadata
   needs explicit recognition rather than accidental broad admission.
4. Qualification: scalar and vector annotations, nested reference positions, unnamed
   parameters, return-only annotations, malformed inputs, Raven artifact-only import
   and both execution engines. Rebuild the class library and record the next real gap.

The existing API deliberately does not interpret transform shape or treat missing flags
as non-null. Context compression and field/property annotations remain separately tracked
existing limitations; this migration must not introduce new null checks or type identity.
