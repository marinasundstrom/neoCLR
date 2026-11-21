# Callable nullable metadata (development, 2026-10-06)

The native GC bootstrap consumer exposes a shared metadata gap: a source
`KeepAlive(object?)` becomes `KeepAlive(object)` after separate compilation and
native import. The user asked whether nullability could be added another way or
should be deferred. The chosen first experiment preserves annotations separately
from physical signatures; new runtime nullability semantics remain deferred.

## Comparison and decision

.NET nullable-reference metadata uses `NullableAttribute` byte/byte[] payloads and
optional context compression. These are compiler conventions encoded in standard
CLI custom attributes, not different runtime reference layouts. Source:
[Roslyn nullable metadata specification](https://github.com/dotnet/roslyn/blob/main/docs/features/nullable-metadata.md),
retrieved 2026-10-06 (living specification, not a pinned runtime implementation).
Explicit annotations alone can express the needed facts without context compression.

Preserving that representation benefits artifact-only import and .NET interoperability.
It costs metadata bytes and requires recursive interpretation of reference positions by
the compiler. A new nullable signature category would require new format and runtime
contracts without solving an additional demonstrated need here. Treating every imported
reference as nullable, or special-casing GC, would lose declaration intent. Deferring all
preservation would leave a valid separately compiled API unusable. No performance
improvement is claimed.

## Implemented bounded slice

The host metadata model now authors and reads explicit parameter/return attributes in
CLI PE files. Builders delegate to definitions; introspection exposes the raw immutable
annotation. Uniform scalar and positional vector forms remain distinct. Validation is
bounded to 4096 flags and rejects malformed explicit attributes. The caller owns matching
the transform to a signature. This fail-closed reader is stricter than Roslyn's handling
of unrecognized payloads. Native encoding rejects authored annotations rather than
silently losing them. Public contracts and exceptions are documented in the
[host API reference](../../api-docs/experimental-metadata.md#explicit-callable-nullable-annotations-development-2026-10-06).

Focused C# tests compare emitted attributes with the host .NET `NullabilityInfoContext`
and execute the emitted identity methods. Array roots and elements, scalar/vector forms,
manual definitions, builder convenience, immutable payloads, clearing, facade access,
invalid authoring and malformed blobs are covered. All 160 C# metadata contract groups
pass, and `scripts/build-api-docs.py --check` passes. This slice changes no Raven compiler,
Runtime Contract configuration, native runtime behavior, bridge mapping or guest API.

## Next integration boundary

Native writer/reader materialization must preserve the same annotation facts and admit
them through the runtime metadata schema without changing storage. Then Raven emission
must use semantic nullable information before physical type erasure; native import must
reconstruct nullable symbols from introspection independently of the emitter. Test nested
generic positions and constructed scopes there. Context, field and property support stay
explicitly pending rather than defaulting missing data to non-null.

Completion remains the existing artifact-only GC consumer compiling and executing its
`KeepAlive(null)` call. The current CLI contract tests do not satisfy that gate and the
primitive bootstrap/retained seed stay unchanged.


## Native transport slice (2026-10-06)

Native format-5 callable origins now optionally carry `nullable_annotations`, an array
of `{ position, flags, uniform }` records. Position -1 identifies the result; other
positions exclude the instance receiver. Payloads retain the explicit .NET transform
semantics described above. The native declaration reader and introspection expose the
same immutable model; the CLI projection emits standard NullableAttribute payloads.

This deliberately extends the native declaration schema, not the CLI signature encoding.
It mirrors existing normalized parameter declaration facts. The alternative of a native
custom attribute would currently require executable constructor declarations in the seed
and expand supported fixed-argument categories solely for compiler facts. This transport
avoids that dependency, at the cost of a native-specific normalized representation that
must be maintained alongside CLI custom attributes. No new null checks or type identity
are introduced. Annotations are not executable runtime attributes.

Older format-5 inputs omit the field and remain valid. Older readers reject annotated
artifacts as an unknown field; producers and consumers must use the matching development
revision. No envelope version change is needed for this additive optional declaration
field. Annotation-free output omits it. Malformed positions, duplicate positions, invalid
flags and oversize vectors reject at both host and runtime boundaries; type origins may
not carry callable annotations.

Validation: all 160 C# contract groups pass; nine metadata-origin Rust tests pass. A
C#-generated binary PE with array parameter/result annotations loads and passes native
typed-stack verification. The tests also cover native round trips and malformed payloads.
Raven emission/import and the GC null-call consumer are the next gate, not yet qualified
by these metadata tests.


## Raven integration completed for the GC gate (2026-10-06)

Raven `d19c6e4a3` emits callable annotations from semantic symbols and independently
reconstructs them from introspection. Physical call references erase annotation-only
wrappers. Shared fix `7ac1fec4a` also preserves the original generic parameter storage
for unconstrained T?; it is isolated because its portable signature layer is absent on
Raven main. No importer definitions are reused by emission and no GC special case exists.

The valid artifact-only KeepAlive(null) consumer now compiles and executes. Both GC
consumers verify and print the expected line. C# symbol tests cover nullable reference,
array element, generic argument, open/constructed method scope, and nonnullable rejection.
All 17 focused .NET nullability checks and seven native consumer executions pass. The
native sweep needed an independently committed test correction (`d1efc68f6`) to expect
sealed-by-default ordinary classes. Nullable context, fields, nullable value storage and
new runtime enforcement remain out of scope. See the updated GC evidence record.

## Extended CLI migration boundary (2026-11-21)

The existing ordinary CLI and native transport above remain the semantic contract.
Extended CLI currently rejects callable annotations, confirmed by the full-core
GCKeepAlive declaration and an isolated signature/annotation boundary test. This is a
migration gap, not a revised nullability rule. Preserve standard NullableAttribute
parameter/return rows and restore the same normalized views in both readers; do not
move annotations into TypeSpec. See the [implementation boundary and evidence](../validation/cli-nullable-audit-20261121/README.md).

## Extended CLI transport implemented (2026-11-21)

The audit gap above is closed for explicit callable annotations. The writer emits standard
NullableAttribute constructor references and CustomAttribute rows, with Param sequence zero
for returns and rows for unnamed annotated parameters. Both readers preserve the existing
normalized annotation model and validate bounded payloads. The runtime treats these markers
as nonexecuting compiler metadata. No new signature code, identity or null check.

Scalar/vector flags, nested array positions, return-only metadata, malformed input and Raven
artifact-only null calls are qualified. Context compression, local marker constructors and
field/property annotations remain outside this bounded transport profile. Full-core now
reaches value.pack. [Evidence](../validation/cli-nullable-20261121/README.md).
