# CLI-authoritative metadata migration

Author-directed work, 2026-11-14. This is a migration plan and extension design,
not a claim that the current native payload is CLI metadata. The author selected
this broader migration ahead of the independent ValueType classification slice.

## Current type-system scope

The author's latest direction on 2026-11-14 is to establish the .NET-like metadata
and type system first: retain Object and ValueType ancestry for value types,
including primitive types, while aligning metadata and adding neoCLR extensions.
Independent classification, ancestry removal and interface-carrier redesign are
**deferred proposals**, not requirements for this migration. Earlier discussion is
retained below with that status. The author explicitly reaffirmed that array-view
and other type-system questions are deferred: metadata alignment and fitting
extensions into its structure are the primary goal. Optionality/interop notes remain design input;
this reader slice changes none of those semantics.

## Authority and compatibility

Ordinary CLI declarations, relationships, heaps, signatures and method bodies
should be authoritative. The runtime may lower them into its internal Module and
instruction model; that model is not a second serialized assembly definition.
Required neoCLR semantics need explicit, versioned extensions. A loader must reject
unsupported required semantics rather than interpreting a conventional projection
as the complete program. Tooling inspection and CLR execution compatibility are
separate properties.

This supersedes the earlier integration-first deferral for this author-directed
work. It does not make unrelated platform milestones prerequisites for migration.
The existing format-5/6 JSON and CBOR payloads remain a legacy development input
until replacement profiles cover their consumers. Do not change their version
numbers or silently reinterpret their fields. Rebuilding artifacts is preferable
to keeping two competing authoritative definitions indefinitely.

## Mapping proposal (ordinary CLI baseline; extended semantics provisional)

| Concept | Authoritative representation |
| --- | --- |
| Ordinary nominal declarations and members | CLI TypeDef, Field, MethodDef, Property, Event and their relationship tables |
| Nominal identity | Definition ownership and scoped references, with existing CLI handles/tokens local to each image |
| Ancestry | TypeDef.Extends and InterfaceImpl relationships |
| Independent nominal category (deferred) | Possible TypeDef-associated extension; current migration retains CLI classification and ancestry |
| Arrays | CLI SZARRAY/ARRAY signatures; the relationship with nominal Array<T> and array-view semantics is deferred |
| Structural tuple, union, intersection | Extended type-expression grammar, usable through TypeSpec and member signature positions; no synthetic nominal TypeDef |
| Nominal union | TypeDef identity plus explicit case relationships and payload signatures |
| Closed hierarchy | Existing inheritance plus a permitted-descendant relationship extension |
| Assembly-level function | Global MethodDef under the CLI module pseudo-type, with namespace/logical-module ownership extensions where needed |
| Managed function value | Extended function signature with managed invocation and parameter modes; not an alias for unmanaged FNPTR |
| Self and structural constraints | Owner-bound signature expressions and explicit constraint relationships |
| Interop reference nullability | Retain ordinary CLI custom-attribute transport for now (author clarification, 2026-11-20); native signature nullability redesign is deferred |
| Native value-or-absence | Existing `Optional<T>` nominal generic type, not an intrinsic nullable-value signature |
| Runtime Value transport | Ordinary nominal runtime type with a separately specified privileged runtime contract |

These are semantic mappings, not assigned production table/section/opcode numbers.
The first [versioned reader/writer profile](extended-cli-v1.md) now assigns tuple
signatures, namespace relationships and scoped function imports. Other structural
encodings still need their own versioned fixtures before use. The author clarified that deliberate reserved-slot reuse and custom flags are
permitted under a defined neoCLR format. Retain ordinary table layouts where
possible; do not invent fake carrier types as canonical structural identities. Whether extension payloads are signature escapes
or references into a checked extension signature section remains a physical-format
decision. Either choice must retain one authoritative signature and reject missing
or stripped required data.

## Deferred classification and type-system exploration

The following records the earlier proposal. The author subsequently deferred this
redesign in favor of validating the .NET-like hierarchy first.

A nominal category describes value/reference semantics, not allocation placement.
It must not be inferred from a name or arbitrary ancestry in the extended profile.
Ordinary CLI import follows CLI declaration rules at the boundary; the resulting
runtime category is explicit. Extended declarations carry their category contract
and retain Extends independently. Signature CLASS/VALUETYPE usages must agree with
the resolved declaration; they cannot reclassify a nominal type at each use.
Interfaces retain their interface declaration flag. Enum and union case semantics
remain additional facts rather than alternative meanings for a value category.
Structural category follows the specified signature form. Storage, boxing,
assignability, lifetime admission and default construction remain separate rules.
Interface conformance is independent of Object ancestry: for an interface Number,
Int32 : Number uses an InterfaceImpl relationship even if Int32 has no Object or
ValueType base. Constrained dispatch can operate on the value; an erased interface
carrier must retain its value and dispatch information without implicitly granting
Object ancestry or nominal object identity on the underlying value. The author
further clarified that the Number interface itself participates in the Object
hierarchy; the implementing value does not. Interface conformance must therefore
not transitively turn that interface ancestry into concrete class ancestry. Its
object-facing view/conversions may require a carrier. That carrier/ABI contract requires
separate qualification. This exchange preceded the author's decision to defer the
type-system redesign.
The deferred ValueType slice preserves observable ancestry; removing it is not part
of this migration decision.

## Optionality and interop nullability

The author clarified that neoCLR already has `Optional<T>`, its native absence
model. Nullable reference types exist for interop. On 2026-11-20 the author directed
retaining ordinary .NET nullable-reference custom attributes for now, favoring
familiar behavior and simpler Raven emission. Port their existing transport and
interpretation; do not introduce new signature encodings or runtime null checks.

The earlier proposal placed nullability at each applicable signature node,
including nested generic arguments, rather than a declaration-wide Boolean.
That physical-format redesign is deferred. Unknown/oblivious states and context
defaults must remain intact during the current custom-attribute port.

Do not add a native Nullable<T> intrinsic or silently identify Optional<T> with
System.Nullable<T>. CLI nullable-value import still needs a separately specified
adapter or rejection policy. Changing annotation persistence must not change
default initialization or make all references non-null.

## Research and alternatives

Reviewed 2026-11-14:

- [ECMA-335 sixth edition](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf),
  II.22.37, II.23.1.15, II.23.2 and II.24: TypeDef has flags and Extends, but no
  ordinary independent value-type flag. Signatures distinguish CLASS and VALUETYPE.
  Reusing its table/heap/signature structure preserves established ownership and
  reference conventions. Independent classification is therefore an explicit
  neoCLR semantic extension, not an undocumented interpretation of standard flags.
- [.NET 10 ECMA addendum](https://github.com/dotnet/runtime/blob/v10.0.0/docs/design/specs/Ecma-335-Augments.md#signatures):
  distinguish signature syntax from semantic admission. CLASS/VALUETYPE references
  do not in practice admit an arbitrary TypeSpec after their prefix. Structural
  signatures must not exploit that position as an undocumented escape.
- [Prior project research](extended-cli-metadata.md) records CLI projection, required
  extension handling and stream-stripping hazards. The current duplicate payload
  is an integration bridge, not the intended permanent architecture.

Keeping CBOR as authoritative is simpler in the short term, but duplicates ordinary
metadata and perpetuates a tooling boundary. Replacing CLI with unrelated tables
would discard established encodings without resolving type-system semantics.
Changing standard CLI table layouts would obstruct ordinary table enumeration.
The selected direction instead reuses standard constructs and explicitly extends
unsupported semantics. Costs include new admission checks, coordinated readers and
writers, artifact rebuilds and limited compatibility for extended programs. No
size, allocation or throughput improvement is claimed.

## Bounded implementation sequence

1. Admit a checked ordinary CLI executable profile directly from PE tables, heaps,
   signatures and method bodies, without #Neo or generated JSON. Exercise local
   method tokens, signatures, entry point and stack validation with independently
   emitted fixtures. Reject unsupported tables and instructions explicitly.
2. Local nominal slice implemented: TypeDef/TypeRef/AssemblyRef, Int32 instance
   fields, constructors and exact nominal signatures. Existing Object/ValueType
   hierarchy is retained; explicit native core foundations are required. Broader
   dependencies, instance dispatch and interface relationships remain pending.
   See [profile](../cli-metadata-profile.md#local-nominal-profile-2026-11-14).
3. Specify and implement required extension negotiation while preserving the
   .NET-like type system. Independent category/ancestry changes require the later
   type-system review requested by the author.
4. Extend signature/type relationships for structural forms and nominal unions;
   migrate producer and introspection paths with matching reader/writer fixtures.
5. Migrate the runtime library and Raven producer cohort; retire executable native
   payload authority only when affected consumers and both engines are qualified.

Each step is a separate bounded commit. This sequence starts the broader migration;
it does not claim complete CLI loading, CLR compatibility or extension support in
the first executable profile. Existing native consumers remain usable meanwhile.

## Baseline and deferred array discussion (2026-11-14)

The author reaffirmed .NET metadata and behavior for ordinary concepts, except where
neoCLR already deliberately differs (such as structural types), before pursuing
further improvements. Arrays should likewise retain familiar CLI encoding. The
author clarified that neoCLR arrays are structural and existing generic Array<T>
is their nominally typed form for member access. Proposed array admission should
therefore use SZARRAY/ARRAY for structural shapes and ordinary generic signatures
for Array<T>, with an explicit runtime relationship. This clarification does not add
array admission to the nominal slice or change array identity/storage behavior.

Nominal implementation uses ECMA-335 II.22 (AssemblyRef, TypeRef, TypeDef, Field,
MethodDef, MemberRef), II.23.2 (signatures) and III newobj/ldfld/stfld semantics as
reviewed 2026-11-14. It rejects unsupported metadata instead of silently flattening
Extends or inferring a field from an ordinal on an unrelated receiver. The source
scope fix in native selection is a general metadata-resolution correction exposed
by this importer; it does not change Raven's CLI bridge or runtime contract options.

The author further clarified Array<T> as a nominal view over the managed reference
produced by runtime array creation. The runtime array remains structural; the
compiler exposes the reference through Array<T> for language-level member access.
The view does not imply an element copy or a second array allocation. The author subsequently deferred these type-system and view questions. This remains
design discussion, not a selected contract or implementation requirement. Future
metadata work should preserve existing semantics while aligning array encoding.

The author requested subsequent structural union/intersection persistence slices
after the tuple/function commit. Existing language and runtime semantics remain the
reference; this direction does not resume deferred type-system redesign.
