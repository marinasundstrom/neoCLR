# Imported values: declaration resolution before body lowering

2026-11-21 audit under the existing extended CLI migration goal. **Implementation
plan with the internal nominal declaration/body split and dependency catalog implemented; imported-value
bounded PE-set admission is implemented; no new wire extension is allocated.** Preserve Raven,
Object/ValueType ancestry, explicit primitive ownership and exception-free failures.

## Original audit evidence (before imported signature emission)

The standalone [probe](../experiments/cli-imported-value-audit/Program.cs) imports
both an ordinary Example.Payload struct and explicitly bound System.Character.
Existing native writing/reading plus an explicit MetadataLoadContext preserves each
return type's provider identity. Extended writing rejects both imported signatures.
This is a general imported-value gap, not just a Character opcode omission.

The previous reduced Choice artifact reaches imported Character isinst after
String.Replace. Local value boxing is now admitted, but it cannot classify an
external type token from a dependency that the decoder has not read.

## Where the current boundary fails

- `metadata_container::decode` selects the format and immediately calls the CLI
  decoder. It receives only the current image; it has no dependency resolver.
- `cli_metadata::nominal::decode` reads declarations and lowers all bodies in one
  pass. `Types::value`, storage-token admission and CLI stack adaptation use only
  local definitions and their required #Nex storage bindings.
- The C# writer already knows imported nominal category and explicit grapheme
  ownership through ImportReference/CreateValueTypeReference/SetNativeGrapheme.
  The extended writer rejects imported signatures before it can persist that
  identity. Do not change the source/compiler contracts merely to pass this guard.
- `AssemblyMetadata.value_type_references` is an existing native projection claim;
  metadata-origin validation checks it against linked declarations. It is not an
  authoritative storage-layout definition or a substitute for dependency resolution.
- `library::resolve_primitive_references` resolves memberless primitive declarations
  and deliberately excludes Character. Extending it by removing that guard would
  conflate memberless TypeDef references with an imported TypeRef.
- `scope::normalize_type_profile` has existing primitive-origin conventions. A raw
  scoped Character cannot simply be substituted into that path with an arbitrary
  provider name. Preserve existing explicit native binding/ownership validation when
  connecting the resolved CLI declaration to runtime Char.

## Standard metadata mapping

Keep ordinary imports as TypeRef under AssemblyRef. Use VALUETYPE/CLASS plus its
TypeDefOrRef coded index in signatures. Structural compositions remain TypeSpec.
A token operand to box/isinst/unbox.any does not itself carry value/reference category;
resolve the referenced declaration and its ancestry before selecting stack behavior.
The provider's existing required #Nex storage binding remains the authority for
neoCLR grapheme storage; do not replace it with CLI UTF-16 CHAR.

This follows the separation visible in the shipped .NET metadata API:
[TypeReference source](https://source.dot.net/system.reflection.metadata/System/Reflection/Metadata/TypeSystem/TypeReference.cs.html)
contains name/scope, whereas
[TypeDefinition.BaseType](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.typedefinition.basetype?view=net-10.0)
points to declaration ancestry. See also ECMA-335 II.22.38 and II.23.2 in the
[primary specification](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
This is a persistence/loading change, not a change to nominal identity or storage semantics.

## Next implementation boundary

1. Separate CLI declaration/signature collection from executable body lowering.
   Keep the body bytes/tokens associated with their owning image until dependencies
   are resolved. Metadata-only facade inspection must not execute code or require
   bodies from dependencies merely to discover type declarations.
2. Supply an explicit, bounded declaration context to lowering. Resolve exact
   AssemblyRef identity and TypeRef scope, rejecting missing/ambiguous/mismatched
   providers. Use provider declarations, ancestry, visibility and storage bindings.
   Cache by image/snapshot identity plus token, never by unqualified type name.
3. Collect declarations for the dependency set before lowering any dependent bodies.
   Do not recursively decode executable bodies to answer a declaration lookup: that
   introduces cycle/order sensitivity. Cyclic declaration graphs need bounded traversal
   and clear diagnostics; executable verification remains a later phase.
4. Extend the C# reader/writer to preserve imported VALUETYPE/CLASS references with
   the existing explicit resolver contracts. Ordinary unresolved inspection remains
   possible; execution requires the resolved declaration context. Do not introduce a
   competing consumer-side category table just to accommodate the current early pass.
5. Qualify an ordinary external struct first and then imported grapheme storage,
   including return/parameter/local signatures and box/isinst/unbox.any. Carry the
   selected core/Object root and exact provider identity through normal linking.

Keep the first context internal until an executable consumer establishes the shape.
A public dependency-aware decode entry point may be needed, but its API name and
ownership/lifetime contract are not committed by this audit. Existing decode should
continue rejecting unresolved requirements rather than silently choosing a core.

## Alternatives and costs

A consumer-side #Nex category/storage hint would let today's decoder continue early
lowering. It duplicates provider facts, requires mismatch checks anyway, and risks
replacing ordinary CLI resolution with a second classification system. Do not allocate
it for ordinary nominal values. An extension remains appropriate for the provider's
neoCLR-specific intrinsic storage contract, which already exists.

Name-based Character recognition is smaller but loses provider identity and explicit
storage designation. Reconstructing a shadow local TypeDef changes ownership and
reflection. Neither is a faithful port of the current contracts.

Declaration-first resolution adds loader state and bounded dependency traversal.
It addresses ordinary external classes/structs and later generic/enum storage rather
than adding another special case for each primitive. The implementation must measure
or bound retained image memory; this audit makes no performance claim.

## Required qualification

Use separate provider/consumer artifacts and verify exact identities in both facade
inspection and runtime linking. Cover same-name types from different providers,
revision mismatch, missing provider, contradictory CLASS/VALUETYPE, reference type
claimed as value, unbound or wrong-provider Character, and multiple intrinsic owners.
Check box identity, unboxed-copy isolation, mismatch/null tests, and existing terminal
failure behavior. Compile Raven consumers and execute both engines. Rerun the reduced
Choice and actual source-core build only when their relevant admission path changes.

Current [audit evidence](../validation/cli-imported-value-audit-20261121/README.md)
does not establish imported-value execution or complete class-library compilation.

## Implemented prerequisite: deferred nominal bodies — 2026-11-21

`cli_metadata::prepare` now returns an internal prepared image. The nominal branch
calls `nominal::collect`, which validates existing metadata, declarations, signatures,
attributes and entry-point shape without reading executable method instructions.
A private Declarations value retains that metadata and the method RVAs, local signatures,
field maps and external-call contracts needed by its consuming `lower` method.

The stage borrows its original PE image and copies only the four heap slice descriptors;
it does not copy image/body bytes. It cannot be lowered against a different image,
and does not expose an executable Module before lowering. Existing public decode
still performs both phases and rejects invalid body code. The scalar-only legacy CLI
profile has no nominal type declarations and retains its existing eager path.

A focused test corrupts a method opcode: nominal type inspection still succeeds,
while lowering and public decode both reject it. Existing interpreter and native Raven
fixtures retain their behavior. This establishes the phase boundary, not a dependency
catalog, cycle handling or imported-value admission. Exact declaration resolution and
storage binding validation remain the next implementation step. Public APIs are unchanged.
[Evidence](../validation/cli-deferred-declarations-20261121/README.md).

## Implemented prerequisite: dependency catalog — 2026-11-21

The internal borrowed `DeclarationCatalog` indexes already collected nominal images
by exact full assembly identity. It resolves a consumer TypeRef using its AssemblyRef
scope, returns the provider TypeDef/token and nominal value category, and separately
reports any explicit primitive storage binding. String storage does not imply value
classification. Ordinary TypeRef rows remain the persistence contract; no new tables,
feature bits or consumer-side classification assertions are introduced.

Lookup rejects missing/mismatched identities, duplicate providers, missing/ambiguous
names and inaccessible declarations (including nonpublic enclosing types). Its initial
internal resource bounds are 256 providers and 65,536 total nominal definitions.
It borrows declaration snapshots without copying bodies or performing executable linking.
Normal linking and verification remain mandatory; a declaration or primitive reference
alone is not proof of a usable executable provider.

At this prerequisite the catalog was not connected to signature admission; the next
section records that subsequent work. Public decode, cycle orchestration, storage
validation across imports and external value operand lowering remain open. No public API, Runtime Contract configuration,
Raven semantic/emission behavior or format selector changes.
[Focused validation](../validation/cli-declaration-catalog-20261121/README.md).

## Implemented prerequisite: resolved nominal signatures — 2026-11-21

Internal preparation can now take the declaration catalog. Collection resolves ordinary
external nominal references supplied by that catalog and checks CLASS/VALUETYPE
against provider ancestry. The selected assembly identity remains in AssemblyRef and
runtime references; signature types retain scoped ownership. No consumer-side metadata
category table is written. Missing unresolved value imports and contradictory category
tags fail. Explicit primitive storage imports still fail pending binding admission.

A standard ECMA fixture forwards an imported ordinary struct through an IL `ldarg.0;
ret` body. Lowering retains scoped parameter/return types without decoding provider
bodies. Subsequent ordinary linking and verification, with explicit synthetic core and
provider modules, execute it in the interpreter and preserve its field value. Runtime
linking retains its existing internal canonical Named representation; this is not a
change to public nominal identity.

This is an internal path, not a new public decode API. The public loader still supplies
no catalog; dependency-set orchestration (including cycles), imported primitive storage,
value opcode operands, C# writer/Raven emission and native-engine qualification remain
next steps. No source semantic or Runtime Contract configuration change.
[Validation](../validation/cli-imported-signatures-20261121/README.md).

## Implemented prerequisite: PE-set admission — 2026-11-21

`metadata_container::decode_modules` now owns the public batch boundary. It collects
nominal declarations in bounded passes, retries pending consumers after providers
become available, and rechecks every nominal image against the complete exact-identity
catalog before body lowering. Returned modules preserve input order. Both the mixed
assembler loader and native code generator call this path. Bodies are not recursively
lowered to answer declaration queries. Known String binding is preserved; other
imported primitive storage still fails explicitly.

A consumer/provider pair now executes through the real loaders in the interpreter
and native ARM64. A synthetic neoIL caller constructs Payload(42), calls the standard
CLI forwarding method and reads its field. Interpreter tests reverse input order and
reject missing providers, duplicate nominal identities and contradictory CLASS tags.
This does not qualify Raven imported-value emission; the extended writer still needs
that change. Mutually dependent unresolved declaration signatures remain unsupported
(the finite pass loop stops with the pending admission error). No filesystem probing,
new type category hint, nullable encoding or source semantics change.

[Evidence](../validation/cli-pe-set-20261121/README.md). The next slice should connect
C# imported nominal signature emission and compile a Raven consumer through this path,
then handle imported value operands and explicit primitive storage.

## Implemented: imported signature writer/reader and Raven consumer — 2026-11-21

The C# extended writer now emits ordinary top-level nongeneric nominal imports with
standard CLASS/VALUETYPE tokens. The reader accepts scoped TypeRefs in those signatures,
retains consistent category expectations and checks them through the existing explicit
resolver. Importing a nongeneric extended snapshot no longer queries unavailable
loaded generic constraints. This removes a facade gap without changing Raven codegen.

Raven unified-main source is unchanged from the qualified compiler build; supplying
the rebuilt metadata library compiles the new forwarding sample. Both the authored
and Raven consumer/provider pairs execute in interpreter and native ARM64. The C#
authoring check compares struct forwarding on .NET. Expected category is verified
against the actual provider, never inferred from an unqualified type name.

[Evidence](../validation/cli-imported-emission-20261121/README.md). Next remains imported
value opcode operands and explicit primitive storage admission, then mutually dependent
value declaration collection and broader class-library qualification. No generic,
nested, inheritance or source-language redesign is introduced here.

## Implemented: imported ordinary value operands — 2026-11-21

The loader now records whether each selected imported declaration is an ordinary
non-enum, non-primitive value record. Box/isinst/unbox.any and ldobj/stobj TypeRef
operands use this validated storage admission; value classification is still provider
ancestry, not an operand guess. The writer emits the same standard CLI instructions
with imported TypeRef operands. Missing and unsupported storage fails before execution.

The C# and newly compiled Raven consumer round-trips and guest null/mismatch probes
pass in both engines. The authored fixture also tests managed storage copying and .NET
box identity/null/mismatch. [Evidence](../validation/cli-imported-boxes-20261121/README.md).
Imported Character/primitive bindings, imported enum stack mapping, generic/nested
operands and unresolved declaration cycles remain open. The next main dependency is
explicit imported primitive storage. The source-core TaskRunWork<T> gate is unchanged.

Additional observed CLI gap: current definite-assignment admission rejects ldloca on
an uninitialized local even when followed by stobj. The storage fixture initializes its
local first. Track address-taking for initialization as separate verifier alignment;
this is not a new language or permanent runtime semantic rule.


## Implemented: imported Character storage — 2026-11-21

The declaration catalog now admits explicit Character runtime storage alongside ordinary
value records. Scoped signatures and operands retain provider identity until linked scope
normalization validates the unique Runtime owner. The writer uses ordinary TypeRef tokens;
no extension or source semantic change is added. Raven qualified bootstrap Character
references use the explicitly selected provider during emission. Authored storage/boxing
and Raven forwarding pass both engines. Other primitive/enum mappings and the generic
source-core gate remain open. Bootstrap-source Object boxing is an additional observed gap.
[Evidence](../validation/cli-imported-grapheme-20261121/README.md).


## Implemented: selected Object boxing — 2026-11-21

The earlier bootstrap Object error is a deliberate missing-owner rejection. Supplying
an explicit Object provider exposed real writer scope/cast gaps and a Raven special-type
assumption for its co-owned ValueType foundation. Those are fixed without changing runtime
ancestry checks. Authored and Raven Character boxing now pass both engines with the same
Object/ValueType/Character provider. Full core qualification remains open.
[Evidence](../validation/cli-selected-object-boxing-20261121/README.md).
