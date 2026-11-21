# Porting existing neoCLR behavior to extended CLI

Active author-directed goal, 2026-11-20. This is a migration checklist, not a new
language specification. Existing feature documentation and executable contract tests
are the semantic authority; proposals and future enhancements are excluded unless
the author separately requests them. Preserve current behavior while changing
persistence. Standard CLI tables, instructions and behavior are the default where they fit,
including ordinary nullable-reference custom attributes for now (author clarification,
2026-11-20). Extend only where existing neoCLR semantics require it; simplifying
Raven target emission is part of this alignment.

## Acceptance for each slice

1. Identify the existing documented contract and its native tests. Record any
   discrepancy before selecting a persistence mapping; do not quietly redefine it.
2. Implement matching C# authoring/inspection and Rust loading, with explicit
   extension admission and negative tests. Preserve native semantic API identity.
3. Compile a Raven consumer on unified main and run it in both engines. Compare
   ordinary .NET where applicable, recording intentional neoCLR-only behavior.
4. Update API/feature and Raven bridge documentation, record artifact revisions and
   limits, and commit the slice separately with a changelog entry.

## End-to-end completion gate

Author clarification, 2026-11-21: the complete neoCLR class library must compile
through the aligned Raven target. Raven consumers must then compile and run against
that library in both engines. Small fixtures and a minimal selected test core qualify
individual mappings only; they do not establish platform readiness. Use actual full
class-library compilation failures to prioritize the remaining persistence, API and
compiler integration gaps. Preserve target ownership and existing semantics.

## Reviewed coverage and remaining work

| Existing contract | Extended CLI status | Semantic source / next validation |
| --- | --- | --- |
| Namespace/global functions and logical modules | Implemented bounded imports/manifests, including empty modules | [Encoding](extended-cli-v1.md); existing cross-assembly Raven fixtures |
| Function shapes and values | Shapes, static global binding and Invoke supported; instance/captured/generic binding and parameter modes remain gaps | [Function contract](../function-types.md), `tests/function_types.rs`, callback evidence |
| Self | Nongeneric interface-method Self/Self[] declarations now persist; local inherited contracts now persist; extended call bodies and generic contracts remain gaps | [Self contract](../self-types.md), its linked tests and Raven consumers; preserve owner-relative substitution and reject unresolved storage/erased invocation exactly as today |
| Nominal declarations/members and interfaces | Local class/struct Int32 fields, constructors, instance/static methods and virtual/override slots now persist alongside local interface inheritance, bodyless interface methods and globals | Port explicit/default/interface-value and generic contracts; keep Object/ValueType ancestry |
| Generic signatures and constraints | Extended writer remains nongeneric | Audit existing [generic metadata](../generic-metadata.md) and [constraints](../generic-constraints.md) and [generic function methods](generic-function-methods.md), then port declaration/substitution/constraint metadata |
| Tuple, union, intersection and array types | Bounded signature/TypeSpec profiles exist; this does not qualify all component types, operations or storage positions | [Extended CLI coverage](extended-cli-v1.md) and [metadata format](../metadata-format.md); retain existing structural and nominal distinctions |
| Remaining metadata and executable operations | Not comprehensively audited yet | Inventory existing model and feature docs; turn each unsupported existing capability into an explicit tested slice |

This table is an initial audit, not an assertion that unlisted features work or
that existing native capabilities are new proposals. In particular, generic/instance
callback support already exists elsewhere and is being ported, not redesigned.
No wholesale format replacement is complete until supported consumers and their
required metadata have parity. Old transport limitations are not new platform rules.

The interface ownership audit produced the bounded Self declaration port, and the
observed native specialization gap is fixed (2026-11-21). Next, port the nominal,
generic and dispatch prerequisites for complete Self consumers. Existing Self tests
remain the contract; do not invent a replacement Self model.

[Callback qualification](../validation/cli-callbacks-20261120/README.md).

2026-11-20 audit finding (fixed 2026-11-21): the native linker only ran static Self specialization
when generic declarations are present. Direct nongeneric CallSelf therefore reaches
unsupported instruction admission. The [separate fix](../validation/cli-self-direct-20261121/README.md) now qualifies
direct and generic-bound calls against the same persisted declarations.

2026-11-21: Local interface inheritance now uses standard InterfaceImpl rows,
including diamond Self conformance. [Qualification](../validation/cli-inheritance-20261121/README.md).
Generic/external bases and implementation declarations remain pending.

2026-11-21: Direct nonvirtual class/struct methods now persist and execute in both
engines. [Qualification](../validation/cli-instance-20261121/README.md). Nominal
callvirt, virtual declarations and external member imports remain gaps.

2026-11-21: Root virtual slots and local class callvirt now persist. Nonvirtual
class callvirt authoring admission is corrected; both engines preserve null checks.
[Qualification](../validation/cli-virtual-20261121/README.md). Derived overrides,
abstract classes and interface invocation remain migration gaps.

2026-11-21: Local concrete inheritance/overrides, base construction, inherited
field offsets, upcasts and class castclass are qualified with Raven in both engines.
[Evidence](../validation/cli-derived-20261121/README.md). Abstract/interface/generic
relationships and broader branch joins remain gaps.

Author clarification, 2026-11-21: each slice should also identify obsolete Raven
neoCLR code-generation workarounds. Prefer shared ordinary CLI emission/API contracts
where semantics agree; preserve explicit mappings for actual platform differences.
Do not count a newly accepted encoding alone as proof that old compiler paths have
been removed. The local inheritance slice needed no compiler changes.

2026-11-21: Abstract classes and reabstracted slots now persist. Raven virtual-slot
authoring is consolidated around standard CLI flags, fixing lost abstractness for
overrides. [Evidence](../validation/cli-abstract-20261121/README.md). The older native
reference-assembly projection still rejects class inheritance explicitly; audit
its replacement alongside the remaining reference API migration.

2026-11-21: Local nominal InterfaceImpl relationships, class-reference interface
casts/calls and inherited virtual dispatch now persist using existing Raven emission.
[Evidence](../validation/cli-interface-20261121/README.md). Implicit final/newslot
implementations project to native nonvirtual methods; general Final support and
runtime-reflection flag parity remain gaps, not a new semantic contract. Boxing,
constrained value calls, explicit MethodImpl/default bodies and generic calls remain.

2026-11-21: Local class/interface reference fields now persist in class and struct
owners using standard FIELD signatures and ldfld/stfld. Both engines qualify Raven
sharing/copy behavior; [evidence](../validation/cli-reference-fields-20261121/README.md).
A null-store lowering gap that spilled unchanged managed receivers is corrected.

Full-library workflow audit: Raven's NeoClrCommand.RunProject and
NeoClrProjectMetadataProvider currently select the native backend format; the
--extended-cli selector belongs to direct-source compilation. Project-level format
selection is an integration prerequisite for qualifying the unchanged library build
graph. The writer also still excludes source-owned Object roots, native primitive
declarations, generics, custom attributes and richer members needed by System.Runtime.
These are migration gaps, not reasons to substitute a minimal test core for the library.

2026-11-21: Project-level extended output now uses the existing backend selection.
The unchanged System.Runtime source set reaches encoding and is rejected by the
initial extended writer guard (assembly attributes/module constants); no output is
published. [Project qualification and full-library attempt](../validation/cli-project-20261121/README.md).
Native default/regressions are preserved while coverage is incomplete.

**Final cutover requirement (author direction, 2026-11-21):** After the full library
and Raven consumers qualify, make extended CLI the default whenever Raven targets
neoCLR, remove redundant format-selection options and clean up legacy-default paths.
The normal user choice is .NET or neoCLR. Temporary selectors are migration tools;
retaining a permanent optional extended format does not complete this goal.

2026-11-21: Existing finite Double module constants now use ordinary literal fields
and Constant rows, with #Nex 0x80 for logical namespace ownership. Constant-only
libraries, exact bits and existing Raven imports/inlining pass; both engines execute
the consumer. [Evidence](../validation/cli-constants-20261121/README.md). Full
System.Runtime now reports assembly custom attributes as its first encoding blocker.

## Assembly and physical-module attribute slice (2026-11-21)

- Complete for the bounded external-constructor/primitive profile: standard
  CustomAttribute rows, distinct Assembly/Module owners, host authoring/inspection,
  Raven emission/import and malformed input rejection. Module annotations do not
  grant assembly friendship. Raven samples run in both engines with explicit fixtures.
- Full-core recheck now reaches the local InternalsVisibleToAttribute constructor,
  which the external-only profile rejects with NEOMETA003. Next work should admit
  local attribute constructor/type prerequisites without discarding annotations.
- Legacy native reference assemblies use hashed module/type identities; direct
  linking with extended AssemblyRef identities remains unqualified. Test providers
  do not close that gap. Other targets, enum/type/array arguments and general metadata
  parity remain pending; no change to the default-format readiness gate.
- [Exact evidence](../validation/cli-attributes-20261121/README.md).

## Local constructor follow-up (2026-11-21)

Standard MethodDef attribute constructors and a fieldless selected-core Attribute
base now pass C#/.NET inspection and explicit construction, plus Raven execution in
both engines. Full-core assembly attribute selection advances to source-owned
System.Object admission. Next work: root definitions and their actual signatures/
bodies, preserving source-library behavior; no stub substitution for that gate.
The earlier local-constructor blocker is superseded for supported declarations;
String storage/properties/type attributes, general external inheritance and mixed
legacy/extended dependency identities still need migration.
[Evidence](../validation/cli-local-attributes-20261121/README.md).

## String prerequisite for the source Object root (2026-11-21)

Standard STRING signatures and #US/ldstr literals now preserve valid Unicode through
both engines, with exact UTF-8 behavior and malformed/bounded-input checks. The writer
also accepts explicit selected-core fieldless Object ancestry from Raven's native
core reference. No compiler special case or Runtime Contract change was added.
Source-owned Object still needs admission and its actual members/body dependencies;
reuse the preceding full-core rejection until that guard is changed. This prerequisite
does not claim full-core readiness or change the eventual default-format gate.
[Evidence](../validation/cli-strings-20261121/README.md).

2026-11-21: Source-owned baseless Object declarations and protected constructor
access now persist. Explicit root selection, complete slot validation and derived
virtual dispatch pass C# and Raven in both engines. No root marker is inferred from
input. Full System.Runtime progresses to the HebrewCalendar nominal-profile guard;
properties and broader source-core metadata/body support remain unported.
[Evidence](../validation/cli-object-root-20261121/README.md).

2026-11-21: Standard property tables, accessor associations, supported indexed/structural
signatures and Property origin tokens now persist. C#/.NET comparison and Raven in both
engines pass. Init-only/property attributes, generic/external members and full-core
support remain gaps. Full System.Runtime now reaches the System.SByte native declaration
guard. [Evidence](../validation/cli-properties-20261121/README.md).

2026-11-21 audit (no new admission): source-owned primitive migration has an explicit
[dependency plan](extended-cli-primitives.md). A narrow-integer Raven probe confirms
the extended signature gap independently of the System.SByte declaration guard;
existing primitive-reference linking tests retain the one-owner/memberless constraints.
The proposed required storage-binding section is not yet allocated or implemented.

2026-11-21: The narrow-integer prerequisite now persists I1/U1/I2/U2 signatures and
conv.i1/u1/i2/u2/i4 for I4 inputs. Typed call/local/result boundaries match .NET and
Raven executes in both engines. The earlier isolated probe now emits extended CLI.
Source primitive storage bindings and local ValueType declaration support remain
pending; the full-core System.SByte declaration guard is unchanged.
[Evidence](../validation/cli-narrow-20261121/README.md).

## Local struct storage prerequisite (2026-11-21)

Completed local value TypeDef ldobj/stobj persistence and checked lowering, reusing
existing engine semantics. Raven Copy and authored whole-value replacement pass
both engines. Primitive storage bindings, non-local storage tokens and broader
managed-reference provenance remain pending.
[Evidence](../validation/cli-storage-20261121/README.md).

## Primitive bindings (2026-11-21)

Completed the bounded scalar-binding section and local ValueType foundation, including
memberless-reference linking and Raven SByte methods in both engines. Nine binding
kinds round-trip; execution covers SByte. Full-core/default-format qualification is
still open: this 263-source build stops at System.ObsoleteAttribute, and additional
primitive kinds, generic contracts and bodies remain unsupported.
[Evidence](../validation/cli-binding-20261121/README.md).

## Type-level annotations (2026-11-21)

Completed standard CustomAttribute TypeDef ownership with existing primitive arguments,
immutable inspection and runtime TypeDef data. Classes/structs/interfaces compare with
.NET and Raven runs in both engines. This is one prerequisite exposed by the
ObsoleteAttribute guard: AttributeUsage enum arguments, other attribute owners,
readonly String/Boolean fields and general source-core declarations remain gaps.
[Evidence](../validation/cli-type-attributes-20261121/README.md).
