# Imported reference upcasts — 2026-11-27

The type-valued attribute Raven consumer exposed a CLI verification gap: narrowing a
TypeInfo to imported NominalTypeInfo and calling its inherited MemberInfo API failed
with an evaluation-stack type mismatch. The compiler already records class-base
contracts correctly. Runtime persistence lowering only walked local ancestry.

The loader now retains reference-only ancestry from the explicit, validated dependency
catalog, scoped to the provider module, name and generic arity. It walks transitive
base/interface edges with existing generic/Self substitution. It neither copies provider
bodies nor trusts names as proof of a relationship. Source/target reference-category
admission and later linking/verification remain required. Value types cannot use this
path as implicit boxing. Ambiguous dependency ancestry rejects; graph walks are bounded
to4096 distinct states in addition to existing recursion limits. This fixes ordinary CLI
assignment compatibility (ECMA-335 I.8.7.1); no opcode or persistence extension changes.

## Tests

The C# authoring fixture uses DeclareClassBase for its imported semantic contracts.
Its provider defines Base <- Middle <- Leaf; Upcast takes Leaf and returns Base.
The interpreter/native Main calls this function with null and returns42. A patched
signature reversing the conversion rejects with evaluation-stack type mismatch;
missing dependency loading also rejects. Only the negative control mutates emitted IL.

Reproduce: `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
--extended-reference-upcasts OUTPUT`, then the focused tests
`cargo test --test cli_nominal_extended imported_reference_upcasts` and
`cargo test -p neoclr-codegen --test linking imported_reference_upcasts`.
Both focused tests pass. The existing `raven_generic_interface_variance_dispatches` regression test also passes.

The checked-in Raven consumer in `samples/metadata-forwarding/reference-upcasts`
uses NominalTypeInfo before reading inherited attribute data. The project compiles
with Raven main and the metadata bridge from the preceding slice. Full-core interpreter
returns Int32(42), exit42; native exits42 with existing DAM2004 warning and explicit
reflection roots from `samples/metadata-forwarding/type-values/reflection-roots.json`.
This exercises real non-null objects and inherited receiver conversion, unlike the
small null fixture. Runtime arguments and SDK environments match the preceding
[type-valued attribute validation](../cli-type-values-20261127/README.md); use this
slice's target directory for the consumer image. Hashes record the tested inputs.

No C# API, Raven compiler source, Runtime Contract, type semantics or output-default
change. No public API snapshot or website build is required. Generic imported variance,
all possible cross-provider ancestry graphs and structural type constants are not
qualified by this bounded slice. Full-library/default-format/handoff gates remain open.
