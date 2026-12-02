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

<a id="current-checkpoint--2026-11-26"></a>

## Current checkpoint — 2026-11-27

## Remaining operation-family audit (2026-11-27)

**Update:** [Checked arithmetic is qualified](../validation/cli-checked-arithmetic-20261127/README.md); [checked conversions](../validation/cli-checked-conversions-20261127/README.md) and [constrained interface calls](../validation/cli-constrained-20261127/README.md) are also qualified. [Tuple stores](../validation/cli-tuple-stores-20261127/README.md) are also qualified. [Pointer casts](../validation/cli-pointer-casts-20261127/README.md) now close the active direct-case inventory; guard/type combinations and full-platform gates remain open. The audit narrative below preserves the pre-fix finding.

A source comparison finds 30 of the native writer's 115 named operation cases absent
from direct extended emission: six checked arithmetic operations, twenty checked
conversions, constrained calls, pointer casts, tuple stores and array reserve. This
is an authoring-facade inventory, not a complete ISA/semantic-equivalence audit.
Array reserve is retired by author direction and must not be restored as checked storage.
The other families need persistence qualification with existing semantics.

A direct Raven checked-add probe compiles to Native and returns 42 in both engines;
ExtendedCli fails in the writer at `add.checked`. Format-matched full cores avoid
mixing native and extended dependency identities. This concrete persistence gap is
independent of the deferred compiler admission failures. Prioritize checked arithmetic,
then checked conversions and the remaining inventoried families. Full-library,
format-default and handoff gates remain open; no compiler/runtime implementation changed.

See [audit](../validation/cli-operation-audit-20261127/README.md).

### Latest gate check after constructed ancestry

- [Inherited generic-interface consumer](../validation/cli-inherited-generic-interface-20261127/README.md): direct Raven compilation and execution return 42 in both engines, preserving inherited interface conformance and leaf override dispatch.
- [Full implementation-library rebuild](../validation/cli-library-checkpoint-20261127/README.md): all four source sets still fail compiler admission. Configuration's first error is now MemoryConfiguration.entries.Count; Logging's is NullLogger.BeginScope<TState>. DI and Options still fail member/call admission. Earlier diagnostic sites are not proven fixed.
- Imported/local constructed ancestry now has writer/reader/layout qualification; the full nominal suite passed 233 tests in the preceding slice. That does not establish complete class-library execution.
- Full-library compilation/execution, default-format cleanup and final handoff remain **incomplete**. Compiler source changes remain with the agreed integration owner; no handoff has occurred.

The following checkpoint narrative and dated records retain earlier evidence; the
latest linked library results supersede their first-failure locations.


Imported generic globals now persist with MemberRef-owned MethodSpec and pass authored/Raven execution in both engines ([evidence](../validation/cli-imported-generic-calls-20261127/README.md)). Imported generic interface methods on nongeneric owners now also pass authored/Raven execution in both engines ([evidence](../validation/cli-imported-generic-interface-20261127/README.md)). Generic methods on imported nongeneric reference classes now also pass, including static/direct/final virtual calls ([evidence](../validation/cli-imported-generic-class-20261127/README.md)). Constructed class generic methods now also pass local/imported and Raven execution with separate owner/method parameter scopes ([evidence](../validation/cli-constructed-generic-methods-20261127/README.md)). Constructed generic interface dispatch now also passes local/imported and Raven tests, including null receivers ([evidence](../validation/cli-constructed-generic-interfaces-20261127/README.md)). Imported generic value receivers now pass mutation and constructed-forwarding tests in both engines ([evidence](../validation/cli-generic-value-receivers-20261127/README.md)). Constructed-import ldtoken now preserves TypeSpec/identity and passes a full-core Raven typeof consumer in both engines ([evidence](../validation/cli-imported-constructed-tokens-20261127/README.md)). The [current implementation re-audit](../validation/cli-implementation-audit-20261127/README.md) confirms four compiler admission failures persist before writing. Imported constructed value isinst now passes identity/null/mismatch and Raven tests in both engines ([evidence](../validation/cli-imported-constructed-isinst-20261127/README.md)). Remaining combinations still need audit; compiler discrepancies and full-library/default-format gates stay open.

The [implementation-library audit](../validation/cli-implementation-audit-20261126/README.md) now tests full Configuration, DI, Logging and Options source sets with explicit extended dependencies. They reach compiler member/call admission gaps before writing. Separate public API probes establish imported generic interface admission and imported generic MethodSpec persistence as the next metadata tasks. Preserve CLI final/virtual flags and deferred compiler-integration ownership.

Local generic interface calls now persist via callvirt/MethodSpec and pass CLR controls,
interpreter/native tests and a full-core Raven consumer
([evidence](../validation/cli-generic-virtual-20261126/README.md)). Logging abstractions
now emit. Together with the preceding qualified slices, Configuration, Options,
Localization, DI and Logging abstraction projects have emitted successfully. This does
not establish full implementation-library builds or runtime consumer coverage.

The preceding parameter-attribute and imported-handle blockers are resolved:
[parameter arrays](../validation/cli-indexer-attributes-20261126/README.md),
[imported handles](../validation/cli-imported-handles-20261126/README.md), and
[ordinary parameter attributes/imported enums](../validation/cli-parameter-attributes-20261126/README.md).
Full dependent-library build/execution and default-format gates remain open.

The original November 20 inventory is superseded by this checkpoint. The dated
entries below remain historical evidence, not current unsupported-feature lists.
Each bounded qualification proves its recorded scope only.

| Existing contract | Current evidence | Remaining gate |
| --- | --- | --- |
| Namespace/global functions and logical modules | [Module/import encoding](extended-cli-v1.md), including separate-provider consumers | Complete library/consumer coverage; do not infer all imports from global-call tests |
| Function shapes and values | [Callback qualification](../validation/cli-callbacks-20261120/README.md), [method-scoped Invoke](../validation/cli-scoped-callable-20261126/README.md) | Audit unqualified combinations rather than treating all instance/generic callbacks as absent |
| Self | [Direct dispatch](../validation/cli-self-direct-20261121/README.md), [interface properties](../validation/cli-self-properties-20261126/README.md) | Preserve contextual identity through remaining imported paths; known Raven discrepancies stay separate |
| Nominal declarations, generics and interfaces | [Generic declarations](../validation/cli-generic-declarations-20261121/README.md), [method bounds](../validation/cli-method-bounds-20261121/README.md), [generic explicit implementations](../validation/cli-generic-explicit-20261126/README.md) | Imported value-field reads now qualify; broader imported dispatch remains |
| Structural shapes and operations | [Coverage](extended-cli-v1.md), [tuple construction](../validation/cli-tuple-construction-20261126/README.md), [array backing](../validation/cli-array-backing-20261126/README.md) | Complete existing-operation inventory; bounded shape support does not establish every operation/storage combination |
| Imported nominal signatures, calls and storage | [Signatures](../validation/cli-imported-generics-20261126/README.md), [constructed calls](../validation/cli-imported-methods-20261126/README.md), [storage](../validation/cli-imported-storage-20261126/README.md) | [Imported reference-class fields](../validation/cli-imported-fields-20261126/README.md) now qualify; [value-field reads](../validation/cli-imported-value-fields-20261126/README.md) now qualify; broader imported dispatch remains |
| Production System.Runtime | [Full emission/load/verification and Raven execution](../validation/cli-full-core-load-20261126/README.md), [collection allocation](../validation/cli-constructor-identity-20261126/README.md), [collection holder](../validation/cli-imported-storage-20261126/README.md) | Does not establish execution of every core API or all dependent libraries |
| Dependent libraries | System.Data advanced past empty constraint views; [Count finality diagnosis](../validation/cli-property-import-20261126/README.md) identifies a Raven symbol-projection discrepancy | Full library build and executable consumers remain incomplete; preserve correct CLI flags, defer compiler fix to agreed integration chat |
| Default format and handoff | Not complete | Qualify required library/consumer paths, simplify format selection, then hand off to Plan Raven branch bootstrapping; no claim of migration completion |

The imported field-member checkpoint is now qualified for reference-class loads/stores,
including generic instance and nongeneric static owners. [Evidence](../validation/cli-imported-fields-20261126/README.md)
closes the earlier [authoring audit](../validation/cli-field-import-audit-20261126/README.md).
[Value-owner field reads](../validation/cli-imported-value-fields-20261126/README.md) now qualify too. [Nongeneric concrete struct calls](../validation/cli-imported-value-methods-20261126/README.md) now use the existing managed receiver contract. [Imported struct construction](../validation/cli-imported-value-constructors-20261126/README.md) now uses the existing newobj contract. [Constructed imported structs](../validation/cli-imported-generic-values-20261126/README.md) now have constructor/instance-call qualification with open VAR signatures. [Imported interface dispatch](../validation/cli-imported-interfaces-20261126/README.md) now covers nongeneric interface slots and null receivers. [Constructed interface imports](../validation/cli-imported-generic-interfaces-20261126/README.md) now cover owner substitution and null receivers. Broader imported dispatch remains migration work. The dependent-library/default-format gates remain unchanged.

The [dependent-library checkpoint](../validation/cli-dependent-audit-20261126/README.md)
confirms a second compiler projection/admission case in System.Networking (Dispose).
Nongeneric imported constructor persistence is now [qualified](../validation/cli-imported-constructors-20261126/README.md)
with a separate provider in both engines. The full-core CancellationTokenSource probe
passes the interpreter. [Native local initialization](../validation/cli-constructor-locals-20261126/README.md)
is now qualified independently. The subsequent duplicate-type failure came from
reloading bundled System during native projection verification; the
[selected-core fix](../validation/cli-native-type-identity-20261126/README.md) now lets
the full-core cancellation probe execute natively. Compiler discrepancy ownership
and the full-library/default-format completion gates are unchanged.

The [foundation-library checkpoint](../validation/cli-foundation-libraries-20261126/README.md)
identified imported interface relationships as a shared persistence blocker.
[Nongeneric support](../validation/cli-imported-interface-edges-20261126/README.md),
[generic TypeSpecs](../validation/cli-imported-generic-edges-20261126/README.md) and
[nested imported scopes](../validation/cli-imported-nested-20261126/README.md) now
advanced Configuration and Options through emission. The subsequently observed
Localization indexer attributes, DI handle/parameter attributes and Logging local generic
virtual-call gaps are now qualified by the linked current checkpoint above. Native uncaptured lexical owners
are now projected without closing unused generic fields. Full-library execution is
not established. Compiler Count/Dispose discrepancies retain their separate ownership.

## Historical slice records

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

## Return attributes (2026-11-27)

Existing return attributes now persist in standard sequence-zero Param/CustomAttribute
rows, with immutable C# inspection and runtime return-token ownership. Imported enum
arguments use existing dependency validation. Authored and full-core Raven return
retention consumers pass both engines; no compiler source or Runtime Contract change.
Field/property/generic-parameter attributes and broader payloads remain migration gaps.
Full-library/default-format gates remain open.

## Ordinary field attributes (2026-11-27)

Existing instance/static field attributes now persist in standard Field/CustomAttribute
rows, with immutable C# projections and exact runtime field-token ownership. Authored
and full-core Raven retention consumers pass both engines. No compiler source, Runtime
Contract or format-default change. Enum/literal-field attributes remain unsupported;
reject enum-member annotations rather than silently dropping them. Property/generic-
parameter attributes, broader payloads and full-library/default-format gates remain open.
Evidence: neoCLR `docs/validation/cli-field-attributes-20261127/README.md`.

## Property attributes (2026-11-27)

Existing instance/static property attributes now persist in standard Property and
CustomAttribute rows. C# projections remain immutable; runtime Property tokens retain
ownership independently from accessor MethodDef annotations. Authored and full-core
Raven retention consumers pass both engines. No compiler source, Runtime Contract or
format-default change. Generic-parameter attributes, broader payloads and full-library/
default-format gates remain open.
Evidence: neoCLR `docs/validation/cli-property-attributes-20261127/README.md`.

Unqualified Raven property attributes also emit on getter MethodDef; explicit property
targeting is qualified. Keep the compiler targeting discrepancy for integration handoff
(see the property-attribute evidence above).

## Generic-parameter attributes (2026-11-27)

Type and method generic-parameter annotations now persist through standard GenericParam
and CustomAttribute rows; the extended writer previously omitted them. C# collections
remain immutable and runtime token ownership distinguishes type/method parameters with
the same ordinal. Authored and full-core Raven retention consumers pass both engines.
No compiler source, Runtime Contract or output-default change. Broader attribute payloads,
literal-field attributes and full-library/default-format gates remain open.
Evidence: neoCLR `docs/validation/cli-generic-parameter-attributes-20261127/README.md`.

## Type-valued attribute checkpoint (2026-11-27)

Return, ordinary field, property and generic-parameter owners now have focused
qualification in both engines. The [payload audit](../validation/cli-type-attribute-audit-20261127/README.md)
confirms five existing native type-constant shapes all still reject in extended CLI.
Next: standard serialized nominal type names with explicit identity/catalog resolution,
then the necessary structural mapping. Do not mark type-valued annotations or broader
payload support complete from owner-table coverage. Full-library/default-format gates
and the recorded Raven compiler discrepancies remain open.

## Serialized type-name codec foundation (2026-11-27)

An internal Rust parser/encoder now preserves escaped nominal names, per-argument
assembly scopes, nested generic constructions and vector depth. Twelve .NET TypeName
projections and malformed/bounded-input tests qualify syntax only. It is not connected
to attribute loading yet; type-valued payloads still reject. Catalog resolution, C#
payload integration, structural mapping and Raven execution qualification remain next.
No compiler source, Runtime Contract or format-default change.
Evidence: neoCLR `docs/validation/cli-type-name-codec-20261127/README.md`.

## Nominal type-valued attributes (2026-11-27)

Extended CLI now persists nominal/nested/imported/constructed, primitive and vector
fixed type constants through standard serialized type names and explicit catalog
resolution. C# authoring/inspection and CLR controls pass; authored and full-core Raven
consumers pass both engines. Primitive constants preserve provider storage binding.
No new extension tag, compiler source, Runtime Contract or output-default change.
Structural constants still need mapping; full-library/default-format gates remain open.
The Raven sample also exposed imported NominalTypeInfo-to-MemberInfo receiver upcasts
being rejected by runtime CLI verification; fix this separately, without changing Raven.
Evidence: neoCLR `docs/validation/cli-type-values-20261127/README.md`.

## Imported reference upcasts (2026-11-27)

Runtime CLI lowering now walks explicit dependency reference ancestry when checking
stack assignments and inherited receivers. This closes the NominalTypeInfo-to-MemberInfo
failure discovered by the preceding Raven sample. Transitive upcast and reverse-conversion
negative fixtures pass; the full-core Raven consumer passes both engines. C# authoring
uses existing DeclareClassBase contracts. No compiler source, Runtime Contract, opcode,
format default or language semantic changes. Structural constants and full-library gates
remain open. Evidence: neoCLR `docs/validation/cli-reference-upcasts-20261127/README.md`.

## Structural type constants in attributes (2026-11-27)

Closed structural tuple/vector, union, intersection and function type-valued arguments
now persist using a required 0x8000 feature and tagged TypeSpec operand in the fixed
attribute payload. Existing semantic APIs and signature rules stay intact; nominal
constants retain standard serialized names. C# snapshots preserve shapes and exact
images; malformed feature/token/open-signature controls reject. Authored consumers
and the full-core Raven tuple/function inspection sample pass both engines.
No compiler source, Runtime Contract or format-default change. Older readers reject
the required feature; stock CLR does not interpret structural payloads. Full-library
and default-format/handoff gates remain open. Evidence: neoCLR
`docs/validation/cli-structural-attributes-20261127/README.md`.

## Whole dependent method-signature blocker (2026-11-27)

A complete Neo.Signals build now isolates an additional persistence gap: SignalSource<T>.Emit
uses T as its whole method signature. Native metadata supports the public function shape
and boxed implementation ABI; extended CLI does not yet preserve this pair. Corrected the
writer diagnostic so it reports the unsupported method instead of querying unresolved
parameter/result views. Native materialization tests remain green. No compiler source,
Runtime Contract, runtime behavior or output-default change. The next mapping must retain
both public signature and transport ABI through required metadata, then qualify Raven
in both engines. [Evidence/proposed mapping](../validation/cli-signals-library-20261127/README.md).

## Dependent method-signature persistence (2026-11-27)

Required feature0x10000 now preserves dependent public FunctionType separately from
abstract/boxed MethodDef transport signatures. C# snapshots and Rust loading restore
existing native contracts; closed local owner calls validate the materialized public
shape. Authored and full-core Raven forwarding consumers pass both engines, with malformed
relationship/ABI/call rejection. Complete Neo.Signals and SignalsDemo now emit; their
execution exposes initial TypeRef admission for a constructed SignalSource<T> member
owner as the next gap. No compiler source, Runtime Contract or default-format change.
Open/method-generic dependent calls and full-library/imported execution remain unqualified.
Evidence: neoCLR `docs/validation/cli-dependent-signatures-20261127/README.md`.

## Imported unit binding and Signals diagnosis (2026-11-27)

The explicit provider binding now admits imported inhabited System.Void storage and
initobj. Authored and full-core Raven unit consumers pass both engines. Missing scope
and wrong CLASS categories still reject. No compiler source, Runtime Contract or
format selection changes. The earlier Signals TypeSpec-owner diagnosis was incomplete:
provider unit admission was the underlying blocker. Signals now reaches a duplicate-type
validation error. Imported unit-valued function results also require an independent
no-result discriminator in FunctionImport; this remains open.
Evidence: neoCLR `docs/validation/cli-imported-unit-20261127/README.md`.

## Imported result shape (2026-11-27)

Extended CLI import lowering now preserves the signature's no-result discriminator
in FunctionImport. Unit-valued calls remain value-returning after generic substitution.
Legacy native imports without the optional field retain their earlier inference.
Authored calls and a two-assembly Raven Identity<unit> sample return 42 in both engines.
No compiler source, Runtime Contract, CLI extension or instruction changes. Signals
duplicate-type validation and full-library/default-format/handoff gates remain open.
Evidence: neoCLR `docs/validation/cli-unit-import-calls-20261127/README.md`.

## Assembly-owned internal CLI declarations (2026-11-27)

Internal top-level types and their nested descendants now receive assembly-qualified
execution keys while preserving source names, metadata origins and identities. This
reuses the native writer's separation of execution keys and introspection names.
Authored and Raven two-assembly callback consumers pass both engines; complete Signals
passes the interpreter and reaches native unit-boxing admission as the next gap.
Public same-name assembly types and friend imports remain separate qualification gaps.
No compiler source, Runtime Contract, CLI encoding or instruction change.
Evidence: neoCLR `docs/validation/cli-internal-owners-20261127/README.md`.

## Native unit boxing (2026-11-27)

The native backend now admits inhabited unit through its existing scalar-box and
exact-tag query paths. Authored round-trip, distinct-reference, wrong-type and null
controls agree with the interpreter and a CLR fieldless-value control. A full-core
Raven generic unit-boxing sample returns 42 in both engines. No compiler source,
Runtime Contract, CLI encoding or instruction changes. Signals native compilation
now reaches metadata-origin validation; complete native execution remains open.
Evidence: neoCLR `docs/validation/cli-unit-boxes-20261127/README.md`.

## Dependent signature parameter origins (2026-11-27)

Native specialization now rebuilds parameter-origin slots for the closed public
function signature. The boxed implementation's one Object[] transport parameter
cannot describe a zero- or two-argument callback. Source metadata and persisted
Param rows remain unchanged; synthesized execution slots use zero tokens. Origin
validation remains strict and now identifies the failing member and slot counts.

The Raven zero/two-argument forwarding sample returns 42 in both engines. Complete
SignalsDemo now passes both engines, including ordered subscriptions, duplicate
handles, nullable arguments and removal. No compiler source, Runtime Contract,
CLI encoding or calling-convention changes. Boxed dependent implementations remain
a neoCLR extension; their transport representation is not a new .NET semantic rule.
Broader open/method-generic combinations, full-library/default-format and handoff
gates remain open. Evidence: neoCLR
`docs/validation/cli-dependent-arities-20261127/README.md`.

## Imported init-only setter audit (2026-11-27)

The C# authored imported constructed setter preserves standard IsExternalInit modreq,
round-trips exactly, and executes on .NET. Both neoCLR engines reject that modifier
at the shared reader. Raven's equivalent source compiles and executes in both engines,
but its consumer MemberRef omits the modifier retained by the provider MethodDef.
Execution alone therefore does not establish signature preservation. Next work must
admit and validate exact imported modifier agreement; compiler emission discrepancy
ownership remains separate. No executable/API/Runtime Contract changes in this audit.
Evidence: neoCLR `docs/validation/cli-imported-init-audit-20261127/README.md`.

## Imported init-only setter admission (2026-11-27)

Direct generic/nongeneric imported setters now admit standard IsExternalInit return
modifiers and validate agreement with provider properties. Authored controls pass
.NET and both neoCLR engines; malformed/missing/extra modifiers reject. The complete
nominal suite passes 212 tests. Raven-authored provider bodies execute through a
correctly authored import in both engines. The unchanged Raven consumer now rejects
its missing modifier, preserving the integration gap instead of silently ignoring it.
Int32Emitter's symbol-only CreateMethodReference path lacks init-only propagation;
its API/interop contract needs a subsequent slice. No compiler or Runtime Contract
change here. Evidence: neoCLR `docs/validation/cli-imported-init-20261127/README.md`.

## Symbol-authored init-only references (2026-11-27)

CreateMethodReference now accepts isInitOnly, validates setter shape, preserves the
standard required return modifier and rejects conflicting interned contracts. Explicit
semantic-fact authoring passes C#/.NET and both engines; a symbol-authored harness over
Raven provider bodies also returns 42 in both engines. Binary API consumers must rebuild;
the unchanged Raven driver rebuild and source-consumer compilation pass. Its emitter
still needs to pass MethodKind.InitOnly to the new parameter in the agreed integration
work. No compiler source or Runtime Contract changes. Evidence: neoCLR
`docs/validation/cli-symbol-init-20261127/README.md`.

## Imported enum conversion audit (2026-11-27)

The rebuilt Raven driver still fails four implementation libraries before writing;
Logging now reports DefaultLoggerFactory member access. A separate imported Int32-enum
conversion probe passes ordinary CLI/.NET and Raven Native output in both engines,
but ExtendedCli fails at the local-only conversion writer guard. Next work must retain
CLI I4 stack semantics and provider-scoped nominal enum storage without a new opcode.
No implementation/API/compiler changes in this checkpoint. Evidence: neoCLR
`docs/validation/cli-imported-enum-audit-20261127/README.md`.

## Imported enum conversion (2026-11-27)

Explicit imported Int32 enum conversions now use the existing CLI I4 evaluation-stack
semantics, with provider-classified nominal storage/call adaptation. Authored snapshot,
.NET, interpreter/native and full-core Raven consumers pass, including named, undefined
and Int32 boundary values. Wrong-category and wrong-scope decoy controls reject.
No compiler source, Runtime Contract, opcode or feature-bit changes. Other imported enum
storage/boxing combinations and full-library/default-format gates remain open.
Evidence: neoCLR `docs/validation/cli-imported-enums-20261127/README.md`.

## Imported enum managed storage (2026-11-27)

Provider-validated Int32 enums now admit standard initobj/ldobj/stobj with exact nominal
managed-address identity. Authored .NET and both neoCLR engines preserve zero default,
undefined values and independent copies; a full-core Raven ref/default sample returns
42 in both engines. A distinct enum address rejects even with the same underlying type.
No compiler source, Runtime Contract or encoding changes. Other enum operation
combinations and full-library/default-format gates remain open. Evidence: neoCLR
`docs/validation/cli-imported-enum-storage-20261127/README.md`.

## Imported enum boxing (2026-11-27)

Explicit imported Int32 enum references now persist box, unbox.any and isinst using
standard scoped TypeRef operands. Provider classification and existing nominal enum
storage remain authoritative; no opcode, extension feature, Runtime Contract or
compiler emission change is needed. C# snapshots and stock .NET controls cover exact
type tests, identity, null and unrelated-value failures. Focused engine tests and a
full-core Raven pattern consumer qualify the corresponding neoCLR paths.

A deliberate existing semantic difference remains visible: .NET unbox.any accepts
a box of another enum with the same underlying type, whereas neoCLR requires exact
enum identity and returns InvalidCast. This slice preserves that documented behavior;
it does not claim complete .NET enum-unboxing alignment. Wider enum storage, remaining
operation combinations, full-library compiler blockers and default-format/handoff
qualification remain open. See [evidence](../validation/cli-imported-enum-boxes-20261127/README.md).

Native selection also retains types used only by unbox.any; CLI string operands
receive their Object reference view before boxed-value queries. Negative tests compile
each entry independently, including consumers with no matching box producer.

## Imported enum arrays (2026-11-27)

The existing standard newarr/ldelem/stelem encoding now has explicit imported Int32
enum qualification: provider-scoped TypeRefs retain nominal array storage, zero
initialization and undefined enum values. C# snapshot and .NET controls, focused
interpreter/native tests and a full-core Raven Array<StringComparison> consumer cover
these paths. Null and empty-array indexed reads preserve NullReference and
IndexOutOfRange faults. Native newarr now admits Int32 enums and allocates initialized
pointer-free scalar storage, retaining nominal array and element identities. Typed
stores use the corresponding primitive-storage path rather than tracing numeric bits
as references. No writer, reader, opcode, Runtime Contract or compiler-source change.

This qualification does not cover enum array covariance/equivalence, managed element
addresses, wider enum underlying types or every generic array member. Full-library
compiler blockers, init-only emitter propagation, default-format cleanup and final
handoff remain open. See [evidence](../validation/cli-imported-enum-arrays-20261127/README.md).

## Managed array element addresses (2026-11-27)

The metadata API now persists existing Ldelema authoring as CLI opcode 0x8f with its
scoped type token. The reader validates complete operands, exact array element types
and I4 indices, then produces the existing typed managed address. Native execution
adds initialized scalar/Int32-enum element addresses to the previously supported byte
path, checking null and bounds before exposing the address. No feature bit, guest API,
Runtime Contract or new native service is needed.

C# snapshot/.NET controls and both engines cover typed ref writes, default reads,
ordinary indexed reads and null/bounds faults. Raven rejects ref values[0] before
emission (NEOMETA001: only owned locals or ref/out parameter addresses). A separate
metadata-authored caller exercises a Raven-authored ref function in both engines;
that does not qualify the rejected source consumer. Raven emitter integration must
lower supported array-element lvalues to Ldelema rather than requiring copied locals.

Readonly prefixes, reference-element covariance, general record/structural element
addresses and GC stress with interior borrows are not newly qualified. Existing
reserved-array borrow restrictions remain. Full-library/default-format/handoff gates
remain open. See [evidence](../validation/cli-array-addresses-20261127/README.md).

## Compact I4 array instructions (2026-11-27)

The extended reader now accepts standard ldelem.i4 (0x94) and stelem.i4 (0x9e),
without type-token operands. It derives exact storage identity from the array and
uses existing I4 stack adaptation for Int32, UInt32 and provider-validated Int32 enums.
Literal-null receivers retain null faults; incompatible element widths reject.
No new runtime instruction, feature bit or metadata table is introduced.

C# snapshot/.NET controls and both engines cover scalar and enum reads/writes plus
null/bounds failures. A Raven Int32-array program is tested after a controlled rewrite
of its five token-bearing operations to compact forms (four nops preserve offsets).
This qualifies reader/runtime compatibility; Raven's neoCLR writer still emits typed
element operations. Its ordinary .NET emitter already selects compact forms. No
compiler source or Runtime Contract changes; other compact array opcodes, reference
covariance and remaining compiler/default-format/handoff gates remain open.
See [evidence](../validation/cli-compact-arrays-20261127/README.md).

## Compact I8 and floating array instructions (2026-11-27)

The extended reader now also accepts ldelem.i8/stelem.i8, ldelem.r4/stelem.r4 and
ldelem.r8/stelem.r8. Int64/UInt64 retain the I8 stack category; Single/Double retain
separate storage while using the existing CLI floating-stack promotion/rounding.
Storage is derived from the actual array; incompatible kinds reject. Literal null
is adapted to the instruction's expected storage without allocating an array.

.NET and both-engine controls cover integer extremes, unsigned high-bit patterns,
Single/Double values, NaN/infinities and null/bounds faults. A Raven Double-array probe
passes both engines after controlled normalization of five typed operations to compact
R8 forms. Compiler emission and writer defaults remain token-bearing; this is reader
compatibility qualification. No new native operation, feature bit or Runtime Contract.
Other compact forms, native-sized indices and full-library/default-format/handoff
gates remain open. See [evidence](../validation/cli-wide-compact-arrays-20261127/README.md).

## Compact narrow integer array instructions (2026-11-27)

The extended reader now accepts ldelem.i1/u1/i2/u2 and stelem.i1/i2. It retains the
array's Byte/SByte/Int16/UInt16 storage identity, applies the load opcode's signed or
unsigned extension independently, and reuses existing narrow storage truncation.
.NET and both-engine controls cover all eight storage/load-signedness combinations,
13 boundary values per combination, and null/bounds faults.

A Raven byte-array program passes both engines after controlled normalization of
five typed operations to ldelem.u1/stelem.i1. Writer defaults, compiler source and
Runtime Contracts are unchanged. Boolean/Char aliases, native-int/reference compact
forms, native-sized indices and full-library/default-format/handoff gates remain open.
No new runtime operation or metadata extension. See [evidence](../validation/cli-narrow-compact-arrays-20261127/README.md).

## Compact native-integer and U4 arrays (2026-11-27)

The extended reader now accepts ldelem.i/stelem.i for IntPtr/UIntPtr arrays and
ldelem.u4 for the existing I4 storage family. U4 loads retain I4 stack bits; subsequent
unsigned widening remains an explicit conversion. Native-integer loads/stores reuse
the native stack category and preserve the array's signed/unsigned storage identity.

.NET and both-engine controls cover high-bit values, values beyond 32 bits, unsigned
U4-to-I8 widening and null/bounds faults. A normalized Raven nint-array consumer passes
both engines on the tested 64-bit platform. Writer defaults, compiler source and
Runtime Contracts remain unchanged. Raw pointer arrays, Boolean/Char aliases,
reference compact forms, native-sized indices and full-library/default-format/handoff
gates remain open. See [evidence](../validation/cli-native-compact-arrays-20261127/README.md).

## Compact reference arrays (2026-11-27)

The extended reader accepts standard ldelem.ref/stelem.ref and derives the element
contract from the array operand. Existing typed reference-array operations handle
initialized nulls, identity, replacement, null-array and bounds faults. Scalar
storage is rejected. No new runtime opcode, metadata extension or public API.

.NET controls and both engines cover local class, Object, string and jagged arrays.
The Object fixture explicitly casts its local class instance to the bootstrap Object
view; implicit bootstrap-root assignment is not qualified by this test. A Raven
string-array sample executes in both engines after five typed operations are
normalized to compact reference operations. This test-only rewrite preserves method
offsets and is restricted to this known homogeneous probe. Compiler source, writer
defaults and Runtime Contracts remain unchanged.

Array covariance and runtime-checked incompatible reference stores remain alignment
gaps, not newly defined semantics. This slice preserves the existing exact array
contract. Native-sized indices, remaining compact aliases and full-library/default-
format/handoff qualification also remain open.

See [evidence](../validation/cli-reference-compact-arrays-20261127/README.md).

## Compact Boolean arrays (2026-11-27)

Boolean element storage now admits ldelem.i1/ldelem.u1 and stelem.i1 in the extended
reader, reusing existing byte truncation and noncanonical Boolean storage. Signed
loads sign-extend; unsigned loads zero-extend. The array keeps its Boolean identity.
No new runtime instruction, writer encoding, public API or Runtime Contract change.

.NET and both-engine controls cover signed/unsigned loads, 16 boundary/noncanonical
values, and null/bounds faults. A Raven bool[] sample compiles unchanged; a test-only
copy normalizes six typed operations to ldelem.u1/stelem.i1 and returns 42 in both
engines. The normalizer is restricted to this known homogeneous probe.

This closes the compact Boolean alias gap without changing source Boolean semantics.
Character storage is not reinterpreted here. Native-sized indices, reference-array
covariance/dynamic incompatible stores and full-library/default-format/handoff gates
remain open.

See [evidence](../validation/cli-boolean-compact-arrays-20261127/README.md).

## Native-sized array indices (2026-11-27)

Metadata authoring and extended body loading now accept Int32 and native integer
indices for array reads, writes and element addresses. Native execution checks all
index bits before adapting to the existing Int32-bounded array layout. Interpreter
and shared verification already supported these index types. Literal-null compact
reference stores now retain the stored reference category and reach the null fault.

Typed/compact Int32 and String fixtures pass .NET and both engines, including
4294967296, negative indices, nulls and scalar addresses on the 64-bit host. Raven's
direct nint-index sample still reports NEOMETA001; a metadata-authored caller using
a Raven nint-returning provider passes both engines. This does not qualify direct
source indexing. Compiler source, Runtime Contracts and format defaults are unchanged.

Native-sized allocation lengths, broader array covariance/store checks, compiler
emission gaps and full-library/default-format/handoff gates remain open.

See [evidence](../validation/cli-native-indices-20261127/README.md).

## String scope audit correction (2026-11-27)

Isolated controls show that same-reference String equality works in both engines
without Object TypeRef. The missing-scope error reported during native-index testing
comes from compact literal-null array loads, which currently request an Object
element contract. That loader gap remains open. Repeated equal string literals have
fresh identities in both engines, consistent with the existing platform design;
automatic literal interning remains unselected and is not changed by this migration.
No implementation or new Raven-source qualification is claimed by this audit.

See [isolated evidence](../validation/cli-string-scope-audit-20261127/README.md).

## Literal-null compact reference arrays (2026-11-27)

Compact reference loads and null stores through a literal-null array no longer
require an Object TypeRef. Lowering uses the existing internal null storage and
retains a null analysis marker for the unreachable load result. No assembly scope
is guessed, no public type is added, and an actual runtime array operation still
produces the NullReference fault. Non-null arrays retain their element contracts.

.NET controls and both engines cover discarded loads, null stores and a String
return consumer without any Object TypeRef. Raven's typed and normalized compact
null-array consumers retain the terminal fault. Existing fresh literal identity,
compiler semantics, Runtime Contracts and writer defaults are unchanged.

See [evidence](../validation/cli-null-reference-arrays-20261127/README.md).

## Array fault ordering (2026-11-27)

The interpreter now checks a null array receiver before converting/validating a
negative index. This aligns its terminal fault with .NET controls and native code:
null plus an invalid index produces NullReference; a non-null array still produces
IndexOutOfRange for invalid indices. Operand expressions are still evaluated before
the array instruction. No catchable exceptions or compiler semantics are introduced.

Typed/compact Int32 and String controls cover negative I4/native and high-bit native
indices on null arrays, including scalar element addresses. Both engines pass. Raven
original/compact negative-index null-array consumers retain NullReference. Compiler
source, Runtime Contracts and format defaults remain unchanged.

See [evidence](../validation/cli-array-fault-order-20261127/README.md).

## Native-sized array allocation lengths (2026-11-27)

NewArray/newarr authoring and extended loading accept I4 and native-integer counts,
including a direct ldlen result. Native execution checks the full count before calling
its existing Int32-length allocator ABI. Negative values retain RuntimeError; counts
above the existing Int32 array limit retain ArrayLimitExceeded. The .NET controls
report OverflowException for the tested invalid values; neoCLR retains terminal faults.

Byte, Int32, String and jagged-array controls pass both engines, including zero/one,
ldlen-to-newarr and a high count whose low 32 bits are zero. A metadata-authored
caller allocates using a Raven nint-returning provider and passes both engines.
Array<T>.Create retains its existing Int32 public parameter; no new source overload,
compiler emission, Runtime Contract or format-default change is implied.

Full-library compiler blockers, array covariance/store checks and default-format/
handoff qualification remain open. The Raven driver hash matches the prior library
audit, so those unchanged failing builds were not repeated in this slice.

See [evidence](../validation/cli-native-lengths-20261127/README.md).

## Native stack authoring normalization (2026-11-27)

The metadata body validator now uses one native-integer evaluation category for
IntPtr and UIntPtr, matching the existing runtime reader. Raw ldlen uses that category
instead of a special marker. It can feed array indices/addresses, native locals,
arguments and returns without an artificial conversion. Declared storage signatures
retain their signed/unsigned identity; returning a native value as Int32 still needs
conversion. The obsolete conv.i4-only length diagnostic is removed.

.NET and both-engine controls cover raw length flows and signed/unsigned calls with
all high bits set, while reflection checks retain IntPtr/UIntPtr signatures. A Raven
nuint-returning count consumer executes in both engines. No runtime opcode, compiler
source, Runtime Contract or output-format change. Mixed-width arithmetic and broader
full-library/default-format qualification are not established by this slice.

See [evidence](../validation/cli-native-stack-20261127/README.md).

## Full-core array API qualification (2026-11-27)

A direct Raven consumer now executes Array<T>.Create, Empty, ForEach with a bound
instance callback, and GetIterator/MoveNext/Current/Dispose from full extended core.
Initialized elements and matching callback/iterator totals return 42 in both engines.
No opcode normalization, compiler source, Runtime Contract, public API or runtime
change is involved. This qualifies actual library implementation paths beyond direct
array instruction fixtures; it does not close full-library or format-default gates.

See [evidence](../validation/cli-array-api-20261127/README.md).

## Imported class-base audit (2026-11-27)

A two-assembly Raven program with an open provider class, private base storage,
constructor chaining and an inherited call returns 42 in both engines using Native
format. ExtendedCli emits the provider but rejects the consumer in nominal writer
admission. Existing .NET external-base controls pass. This is a persistence gap,
separate from the deferred compiler member-projection/admission discrepancies.

The next slice must preserve TypeDef.Extends/TypeRef dependency identity and provider
layout across the writer and both readers; simply removing the writer guard would
misencode arbitrary bases. Native APIs already support external class bases, including
constructed forms. Start with nongeneric ownership and qualify constructor/storage/
virtual behavior; constructed inheritance remains tracked follow-up. No semantics,
Runtime Contract, compiler source or default-format change is made by this audit.

See [evidence](../validation/cli-external-base-audit-20261127/README.md).

## Imported nongeneric class bases (2026-11-27)

Extended CLI now persists existing nongeneric external class-base contracts through
ordinary TypeDef.Extends/TypeRef/AssemblyRef identity. C# inspection preserves the
scoped base; runtime dependency loading checks exact provider declarations and
retains inherited field prefixes without copying fields into the derived definition.
Missing, sealed, interface and value bases reject. Existing constructor chaining,
object/value ancestry and virtual dispatch semantics remain unchanged.

.NET controls, transitive provider storage and override fixtures, and a direct
full-core Raven two-assembly inheritance consumer qualify both engines. Constructed
external ancestry and imported abstract-class method combinations remain migration
gaps. No compiler source, Runtime Contract or format-default change; full-library and
handoff gates stay open.

See [evidence](../validation/cli-external-bases-20261127/README.md).

## Imported abstract class slots (2026-11-27)

Extended CLI now writes public abstract-class callvirt references using ordinary
TypeRef/MemberRef identity. The provider owns the abstract declaration; derived
classes retain normal override metadata. Definition-based ImportReference admits
nongeneric, public, instance, virtual, abstract, nonfinal slots on nongeneric abstract
reference classes. Symbol-authored references remain supported. IsInterfaceMethod
now reflects the declaring interface, not abstractness; use RequiresVirtualDispatch
for call selection. Direct abstract calls still reject before body mutation.

.NET snapshots/dispatch/null controls, interface regressions, both-engine authored
fixtures and a direct two-assembly Raven sample pass. Null retains neoCLR's terminal
fault semantics. No runtime implementation, compiler source, Runtime Contract or
format-default change. Constructed external ancestry, other generic abstract
combinations and full-library/handoff qualification remain open.

See [evidence](../validation/cli-abstract-bases-20261127/README.md).

## Local constructed class bases (2026-11-27)

Extended CLI now persists a local generic base through GENERICINST TypeSpec in
TypeDef.Extends, retaining the derived declaration's VAR scope. Both readers validate
constructed ancestry after signatures are available. Runtime layout follows local
base definitions by name and arity, preserving generic inherited storage and virtual
overrides. Out-of-scope VAR, method parameters and inheritance cycles reject.

.NET controls, transitive storage/override and same-name/different-arity fixtures,
and a direct full-core Raven derived-class consumer qualify both engines. This closes
a prerequisite found while examining external generic bases. Constructed external
ancestry remains unported, including imported classes with generic ancestors. No
compiler source, Runtime Contract, type semantics or format-default change; full-library
and handoff gates remain open.

See [evidence](../validation/cli-constructed-base-20261127/README.md).

## Imported constructed class bases (2026-11-27)

Extended CLI now persists external generic ancestry using GENERICINST TypeSpec
Extends with scoped TypeRef identity and declaring-type argument origins. The C#
reader admits reference constructions and validates scope. Runtime declaration
loading checks provider class kind/arity, follows generic provider ancestry for field
prefixes, and preserves the full generic base signature for linking and substitution.
Missing/sealed/interface/value bases and invalid argument scopes reject; ambiguous
scoped references reject. No provider fields are copied into derived TypeDefs.

.NET controls cover forwarded VAR 1, a generic provider ancestor, inherited storage
and virtual overrides. Both engines and a direct two-assembly Raven generic-base
consumer pass. This closes the identified constructed-external-ancestry persistence
gap without changing Raven/compiler source, Runtime Contracts, type semantics or
format defaults. Full-library and final handoff qualification remain open.

See [evidence](../validation/cli-imported-constructed-base-20261127/README.md).

## Imported generic abstract-class slots (2026-11-27)

Definition-based `AssemblyBuilder.ImportReference(MethodDefinition, ...)` now accepts
public nongeneric abstract instance slots declared by generic abstract reference
classes. Construct the returned method reference with the declaring-type arguments
before emitting `callvirt`. The previous generic-owner guard rejected these definitions
even though symbol-authored references already executed correctly. Method-generic
abstract class slots remain outside this admission change. Static, final, nonvirtual
and nonabstract-owner contracts retain their existing validation.

Ordinary CLI TypeSpec/MemberRef signatures preserve owner VAR substitution. The same
API-authored image passes .NET and both neoCLR engines, including null-receiver checks;
direct calls to abstract slots reject. Reader/writer snapshots round-trip exactly.
A separate Raven provider/consumer passes both engines against full extended core.
No runtime opcode, compiler source, Runtime Contract or format-default change is needed.
Full-library compiler admission failures and final handoff gates remain open.

See [validation](../validation/cli-generic-abstract-base-20261127/README.md).

## Static interface helpers (2026-11-27)

Extended CLI now preserves public static interface helper methods with bodies,
including imports from separate providers. These are existing native API contracts,
not default instance interface implementations or static abstract dispatch. The
provider uses ordinary static MethodDef flags and an IL body; a consumer uses
TypeRef/MemberRef and `call`. No new extension flag or opcode is needed. Both readers
retain the static/helper distinction, and classes implementing the interface need
only implement its abstract instance contracts.

Writer and readers admit public, nonvirtual, nonabstract static helpers with bodies.
Instance interface bodies remain rejected; the malformed fixture clears the static
flag and is rejected by both readers. Existing static abstract contract handling is
unchanged. The scope does not qualify every generic or dependent helper combination.

.NET execution and exact reader/writer snapshots pass for API-authored provider and
consumer images. Interpreter and native execution tests plus direct Raven compilation
and both-engine execution cover the same helper behavior. Native interface obligation
and constrained-call controls retain their previous semantics. No compiler source,
Runtime Contract or format-default change is made; full-library/handoff gates remain open.

See [validation](../validation/cli-static-interface-import-20261127/README.md).

## Generic interface helper qualification (2026-11-27)

The static-helper persistence path also supports a nongeneric static method on an
invariant generic interface owner. The API fixture uses `Reader<T>.Answer(T) -> T`,
imports it from a separate provider, constructs the owner with Int32, and returns 42
through the ordinary TypeSpec/MemberRef `call` path. .NET, both neoCLR engines and exact
reader/writer snapshots pass; the nongeneric fixture still passes. No further reader,
writer or runtime implementation change was needed. Method-generic helpers and
variance combinations are not qualified by this test.

Direct Raven source does not reach metadata writing: both Native and ExtendedCli
reject the generic provider with NEOMETA001. `SourceInterfacePlan.TryCreate` currently
requires `type.Arity == 0` in both `AllowsStaticBody` and nonabstract-method admission.
This is a compiler admission gap, not a persistence restriction or a new language
rule. Removing those checks alone is not claimed sufficient; downstream emission and
both-target behavior still need validation by the agreed compiler integration owner.
The failing Raven probe is retained as diagnostic evidence, not a working sample.
No compiler source, Runtime Contract or format-default change is made here.

See [evidence](../validation/cli-generic-interface-helper-20261127/README.md).

## Static interface property accessors (2026-11-27)

The extended writer now accepts the CLI SpecialName flag on static interface helpers
when they are associated property accessors. It uses the same association-aware flag
normalization as ordinary class properties; the flag is not admitted indiscriminately
on unrelated helpers. Existing Property/PropertyMap/MethodSemantics rows, static
PROPERTY signatures and ordinary MemberRef `call` instructions preserve the contract.
Both readers and engines already handle these rows and need no implementation change.

The API fixture verifies a read-only static property through .NET reflection and a
separate imported accessor call, exact reader/writer snapshots, and malformed instance
accessor rejection. API-authored and direct Raven provider/consumer images return 42
in both engines against full extended core. Ordinary and generic-owner helper controls
still pass. This test qualifies the read-only case; static setter and broader generic
property combinations are not claimed as executed coverage. No compiler source,
Runtime Contract, type semantics or format-default change; full-library/handoff gates
remain open.

See [validation](../validation/cli-static-interface-property-20261127/README.md).

## Checked arithmetic persistence (2026-11-27)

Extended CLI now emits and decodes the six standard checked arithmetic instructions:
add.ovf/add.ovf.un (D6/D7), mul.ovf/mul.ovf.un (D8/D9), and sub.ovf/sub.ovf.un (DA/DB).
Rust `cil::Operation` exposes AddChecked/AddCheckedUnsigned,
MultiplyChecked/MultiplyCheckedUnsigned and SubtractChecked/SubtractCheckedUnsigned.
Both CLI lowering paths use existing runtime checked operations. Nominal verification
requires matching I4, I8 or native-integer evaluation categories and rejects floating
operands and stack underflow. Signedness comes from the opcode, not the storage type.
There is no new extension feature, runtime arithmetic policy or instruction encoding.
.NET reports OverflowException; neoCLR preserves terminal ArithmeticOverflow.

The existing 108-case .NET matrix now emits extended fixtures, covering six operations
across signed/unsigned 32-bit, 64-bit and native-width signatures with success, overflow
and signedness-sensitive bit patterns. Extended snapshots round-trip exactly. The same
fixtures are exercised by interpreter and native backend tests. A direct Raven sample
covers all six operations through Int32/UInt32/Int64/UInt64 plus terminal overflow in
both interpreter and JIT execution against full extended core.

Raven's full-core nint/nuint arithmetic source probe is rejected with RAV0024 before
emission; retain that compiler diagnostic rather than claiming direct Raven coverage
of those widths. Native-width API/backend coverage remains explicit. Compiler ownership
is unchanged. Checked conversions, constrained calls, pointer casts and tuple stores
remain inventoried follow-up; full-library/default-format/handoff gates remain open.

See [validation](../validation/cli-checked-arithmetic-20261127/README.md).

## Checked conversion persistence (2026-11-27)

Extended CLI now writes and reads all twenty standard `conv.ovf.*` and
`conv.ovf.*.un` instructions using the existing checked-conversion runtime operations.
The destination is signed/unsigned 8/16/32/64-bit or native-sized integer; `.un`
controls source interpretation. Nominal loading accepts I4, I8, native int and F,
rejects reference operands and underflow, and normalizes results to CLI stack widths.
No extension flag or numerical engine policy changes. .NET OverflowException remains
neoCLR terminal ArithmeticOverflow, preserving exception-free semantics.

The 852-case .NET reference matrix covers bounds, signedness, fractional floating
inputs, NaN and infinities. Extended snapshots round-trip exactly; all cases pass
interpreter and native backend execution on macOS ARM64. Direct Raven samples qualify
26 nonidentity checked casts and overflow in interpreter and JIT against full extended
System.Runtime. Raven currently rejects double-to-nint/nuint casts before emission;
API-authored native-width cases qualify persistence independently. Runtime Contract
configuration and compiler source are unchanged. No 32-bit qualification is claimed.

Constrained calls, pointer casts and tuple stores remain inventoried follow-up.
Retired array reserve is not restored. Full-library, default-format and handoff gates
remain open.

[Evidence](../validation/cli-checked-conversions-20261127/README.md).

## Constrained interface-call persistence (2026-11-27)

Existing `CallConstrained` authoring now persists as standard `constrained.` (FE16)
with a TypeDef/TypeRef/TypeSpec operand, followed by static `call` or instance
`callvirt`. Constructed targets retain MemberRef composition. The CIL reader exposes
an atomic `Operation::ConstrainedCall { implementing_type, method, instance }` and
rejects truncation, nil/wrong token categories, separated prefixes and branches into
the call interior. Nominal loading checks target mode and stack operands, substitutes
owner-bound Self, and emits existing `CallSelf`; normal runtime verification enforces
interface conformance and bounded generic dispatch. No new extension flag or dispatch
policy is introduced. MethodSpec/TypeSpec representation and Runtime Contracts remain
unchanged. The legacy nonnominal CLI reader does not acquire nominal dispatch support.

Qualification covers local interface/value receiver mutation and copy independence,
static generic dispatch, and static owner-bound Self through a generic method. Ordinary
.NET executes the comparable nominal cases; Self retains neoCLR's existing extension.
Exact extended snapshots and interpreter/native backend execution pass. A Raven generic
consumer runs both value and reference implementations against full extended core in
interpreter and JIT. Compiler source and target defaults are unchanged.

This ports the existing explicit implementing-type interface contract; it does not
claim broader CLR Object-method/boxing fallbacks or qualify every imported/constructed
constraint combination. Existing writer/declaration limits remain gaps for subsequent
migration. Pointer casts, tuple stores and full-library/default-format/handoff gates
remain open. Retired checked-array reserve stays retired.

See [validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-constrained-20261127/README.md).

## Structural tuple-store persistence (2026-11-27)

`StoreTupleElement` now persists in extended CLI without changing its value-returning
contract. The writer spills the incoming tuple and replacement element to private
locals, updates the tuple through `ldloca`/`stfld`, then reloads the resulting value.
The original tuple copy is untouched. Temporary slots are reused for each tuple/element
pair and bounded by the local budget; the public authoring graph is unchanged.
Field references retain their structural TypeSpec owner, positional name and exact
element signature. No new opcode or extension feature is introduced.

The nominal reader now accepts structural tuple `stfld` with an addressed receiver,
using existing runtime field storage. Ordinary tuple reads share the standard field
lowering path. Unaddressed stores reject; static tuple fields and tuple field-address
operations remain outside this slice. Compared with .NET's nominal ValueTuple, the
instruction mechanics are the same while neoCLR retains structural tuple identity.

Native and extended authored controls preserve copy independence, nested values and
reference-element updates in interpreter and native execution. The same Raven tuple
assignment/copy sample returns 42 on .NET and in both neoCLR engines against full
extended System.Runtime. Compiler source, Runtime Contracts, target defaults and
runtime tuple semantics are unchanged. Pointer casts remain the direct writer gap;
retired array reserve stays retired. Full-library/default-format/handoff gates remain
open, and matched writer cases do not prove every supported type combination.

See [validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-tuple-stores-20261127/README.md).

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

See [validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-pointer-casts-20261127/README.md).

## Full-library checkpoint after operation persistence (2026-11-27)

Fresh complete Configuration/DI/Logging/Options builds still exit 1 in Raven emission
admission before metadata writing. Count/member-access and virtual/callable admission
failures remain; Logging now first reports SyncFileLoggerProvider.rvn:79, which does
not establish an earlier failure was fixed. Preserve source contracts and CLI flags;
compiler discrepancies retain integration ownership. No default switch or handoff.
The direct-operation inventory is closed except retired reserve, but imported nominal
constraints remain a concrete metadata guard limitation for the next qualification.

Evidence: [library checkpoint](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-library-operations-20261127/README.md).

## Imported nominal method constraints (2026-11-27)

Extended method generic parameters now retain a single nongeneric imported class or
interface bound using the ordinary GenericParamConstraint TypeDefOrRef coded index:
local bounds use TypeDef and external bounds use assembly-scoped TypeRef. No new
signature code or extension flag is introduced. Existing native constraints and Raven
language rules are unchanged; constructed/multiple/structural bounds and imported
bounds on authored declaring-type parameters remain separate migration work.

The C# reader preserves the scoped reference in MethodDefinition.TypeConstraints and
requires reference-category resolution. Its explicit resolver rejects a value type
supplied for an external bound. The Rust reader retains the scoped TypeBound and,
when loading the dependency set, validates the provider's category, arity and class/
interface status. Class bounds still conflict with value-category constraints;
interface bounds can constrain value types. Missing dependencies reject. Descriptive
standalone snapshots do not establish a provider's complete semantics without resolution.

Authored class/interface bounds pass .NET execution, exact snapshots, scoped facade
resolution and interpreter/native execution. Both dependency orders pass. A provider
that changes the expected interface into a value type rejects. A two-assembly Raven
consumer with imported class and interface bounds executes against full extended core
in interpreter and JIT. Compiler source, Runtime Contracts and target defaults are
unchanged. This qualifies method-bound persistence; complete implementation-library
builds and default-format/handoff gates remain open.

See [validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-imported-constraints-20261127/README.md).

## Multiple nominal method bounds (2026-11-27)

Extended GenericParamConstraint tables now permit repeated parameter owners with
distinct nominal targets, using ordinary CLI rows. Method authoring retains the full
list of class/interface requirements. Both readers reject duplicate owner/target pairs,
unsorted owners and multiple resolved class bounds; existing category conflicts and
runtime generic-argument conformance remain enforced. A class plus two interfaces
round-trips and executes on .NET and both neoCLR engines. No new extension flag,
constraint semantics or opcode is introduced.

Raven imports the API-authored three-bound method and calls it with a conforming
imported class in interpreter and JIT against full extended core. Source-level Raven
conjunction declarations are a separate remaining gap: NeoClrCallableDefinitionBuilder
uses a structural intersection constraint for multiple source bounds. The retained
probe returns 42 on .NET but extended writing rejects its structural bound. Do not
flatten it into nominal rows and erase its native structural representation merely
to pass this slice. Structural TypeSpec constraint persistence is the next mapping.

The old DuplicateOwner negative fixture now duplicates the target as well: repeating
only the owner with a distinct interface/class bound is valid. Updated tests still
reject real duplicates, conflicting class bounds and an argument satisfying only the
class requirement. Compiler source, Runtime Contracts and output defaults are unchanged.
Full-library/default-format/handoff gates remain open.

See [validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-multiple-constraints-20261127/README.md).

## Structural method bounds (2026-11-27)

Closed local nongeneric reference union/intersection method bounds now persist as
GenericParamConstraint -> TypeSpec, with existing 0x51/0x52 signatures and #Nex feature
bits. This keeps the ECMA-335 table/owner structure and neoCLR's structural constraint
identity: conjunctions are not flattened into unrelated nominal rows. .NET does not
interpret these extension signatures; the benefit is preserving existing neoCLR bounds,
with the cost of requiring an extended reader. Ordinary nominal constraints retain CLI
semantics. No new opcode or runtime value representation is introduced.

The writer and C# reader now admit these closed local reference composition operands;
the Rust reader resolves constraint TypeSpecs after signature decoding. Both reject
nil/invalid targets and special-category combinations. All intersection constituents
must be satisfied; any union alternative suffices. The native specialization gate now
uses the existing runtime constraint validator for closed structural bounds, closing a
JIT admission gap found by the direct Raven probe. Symbolic arguments still reject.

Raven's existing emitter needs no source change: its source conjunction and union
bounds already call AddExperimentalStructuralConstraint. Matching metadata DLL/PDB
must be deployed beside rvnc. Runtime Contract ownership/configuration, nullable
annotations and output defaults are unchanged. This is a bounded persistence profile:
imported/constructed/mixed nested structural constraints, full implementation-library
compilation, default-format cleanup and integration handoff remain open. Temporary
carrier bridges elsewhere are unchanged; this mapping is native extended persistence.

Evidence: [structural bounds](../validation/cli-structural-constraints-20261127/README.md).

## Imported structural method bounds (2026-11-27)

Extended CLI structural union/intersection method bounds now admit closed nongeneric
imported reference constituents. GenericParamConstraint still points to a TypeSpec;
its existing 0x51/0x52 composition contains CLASS signatures with TypeRef-coded leaves.
The TypeRef/AssemblyRef retains the dependency identity. No new flag, table or opcode
is introduced. This follows CLI scoping while preserving neoCLR structural semantics;
ordinary .NET cannot interpret the structural signature extensions.

The C# writer/reader retain scoped constituent identities and expected reference
categories. Inspection can retain unresolved references; explicit resolver use checks
provider identity/category, and full linking/verification checks actual definitions,
including intersection extension eligibility. The Rust reader now preserves scoped
reference constituents for that existing validation path. Missing/value providers and
a sealed intersection constituent reject; an unused generic method does not bypass
intersection validation. Authoring imported intersections still requires definition
snapshots, and explicit DeclareClassBase facts remain necessary for host-side class
conformance where required by that existing API.

Raven needs no compiler source change. The source sample separately compiles the
provider, a direct importing caller, and a consumer that declares imported structural
bounds and forwards its generic parameter. Both consumers return 42 in both engines;
a caller supplying Root alone to the intersection is rejected by RAV0320. Synchronize
the matching metadata DLL/PDB beside rvnc. Runtime Contracts, nullable annotations,
ordinary .NET emission and format defaults are unchanged. This is native extended
persistence, not a new temporary carrier encoding.

Constructed/open and mixed nested structural bounds, full implementation-library
compilation, default-output cleanup and final integration handoff remain open.

Evidence: neoCLR `docs/validation/cli-structural-imports-20261127`; samples in `samples/metadata-forwarding/structural-imports`.

## Constructed structural method bounds (2026-11-27)

Closed reference constructions now persist as constituents of extended union/
intersection method bounds, both local and imported. GenericParamConstraint still
points to the structural TypeSpec; a constructed leaf uses ordinary GENERICINST
(0x15), CLASS (0x12), its TypeDefOrRef-coded definition, argument count and argument
signatures. Existing composition feature bits and scoped identity remain unchanged.
This reuses .NET's construction encoding while retaining neoCLR's structural grouping;
ordinary .NET readers still cannot interpret the structural composition tags.

C# authoring validates closed constituent ownership/scopes, the reader retains generic
arguments in the facade, and the Rust decoder admits closed local/scoped constructions
for existing constraint verification. No new opcode, runtime representation or generic
variance is introduced. The qualification checks that First<Int64> does not satisfy
First<Int32>, rejects value providers and unused sealed intersection constituents,
and preserves the current rejection of open structural bound persistence.

Raven local, importing and generic-forwarding samples compile unchanged against full
extended core and return 42 in both engines. The local source also returns 42 on .NET;
a missing intersection requirement still produces RAV0320. No compiler source,
Runtime Contract, nullable-reference or default-output change. Synchronize the matching
metadata DLL/PDB beside rvnc. This is native extended persistence, not a carrier bridge.

Open and mixed nested structural bounds, nominal constructed-bound paths, full
implementation-library compilation, default-format cleanup and handoff remain open.

Evidence: neoCLR `docs/validation/cli-constructed-structural-20261127`; sources in `samples/metadata-forwarding/constructed-structural`.

## Mixed structural grouping (2026-11-27)

Extended CLI now preserves closed mixed union/intersection groups already supported
by the native metadata API, such as Root & (First | Second) and (Root & First) | Second.
The existing structural TypeSpec tags recursively encode the groups. There is no
flattening across different operators, distributive rewrite, synthetic definition,
new opcode or feature bit. This reuses the CLI TypeSpec/table envelope; unlike ordinary
.NET nominal constraint lists, interpreting these structural groups requires neoCLR's
existing extension semantics. Intersections still require eligible reference leaves,
including through a nested union; scalar alternatives nested below an intersection
reject. Runtime constraint semantics and both execution engines are unchanged.

API-authored native and extended versions both return 42 in interpreter and JIT.
Exact snapshots retain the opposite-kind child, and tests reject incomplete arguments
and malformed scalar-under-intersection metadata. Previous scalar-union and interface-
intersection authoring regressions also pass.

Raven qualification is incomplete and is recorded without a workaround: source
Root & (First | Second) rejects with RAV0364; (Root & First) | Second rejects with
RAV0103. Importing the authored mixed provider fails in NativeAssemblySymbol.MapView,
which calls CreateIntersectionTypeSymbol; IntersectionTypeSymbol currently requires
nominal interface/extendable-class bounds and rejects the nested union. The checked-in
probes reproduce these failures. They are compiler source/import gaps retained for
the author-directed integration work, not successful Raven consumers. No compiler
source, Runtime Contract, nullable-reference or format-default change is made.

Open structural bounds, nominal constructed bounds, these mixed Raven gaps and the
full-library/default-format/handoff gates remain open. The native/extended comparison
qualifies persistence only, not complete platform or compiler support.

Evidence: neoCLR `docs/validation/cli-mixed-structural-20261127`.

## Structural reference cast operands (2026-11-27)

Existing union/intersection casts and tests now persist as `castclass`/`isinst` with
structural TypeSpec tokens. Literal-null casts preserve null; canonical union null
checks lower to existing ReferenceIsNull without admitting general union reference
equality. Conformance, terminal failure and Raven source semantics are unchanged.
See [validation](../validation/cli-composition-casts-20261127/README.md). Runtime Contract
configuration and explicit ExtendedCli selection remain unchanged. The C# writer and
Rust reader own this mapping; it needs no temporary nominal wrapper or new opcode.
Direct Raven widening and API-authored narrowing/null/failure controls qualify this
bounded migration, not arbitrary compiler structural conversions.

## Structural function cast operands (2026-11-27)

Existing Object-to-function casts and tests now persist through `castclass`/`isinst`
with the existing function TypeSpec. The C# writer and Rust reader own this mapping;
there is no temporary nominal delegate wrapper, extra opcode or new runtime behavior.
Exact function-signature matching, invocation, nulls and terminal InvalidCast are
preserved. API-authored Native/ExtendedCli controls qualify both engines; Raven's
Object-to-function pattern consumer also runs on both engines and .NET. Runtime
Contract configuration, compiler source and format defaults are unchanged.
See [validation](../validation/cli-function-casts-20261127/README.md). Functions inside
union signatures and broader callable profiles remain separate qualifications.

The full-core function-pattern probe also exposed native codegen's rejection of
general ReferenceEqual with Callable operands. Canonical function null comparisons
now retain the native ReferenceIsNull operation. General callable identity remains
a separate backend qualification/fix, not a new prohibition in runtime semantics.

## Callable equality backend qualification (2026-11-27)

Native codegen now admits callable ReferenceEqual and the existing Equal operation.
Identity compares managed descriptor addresses; value equality compares matching
shapes' closed targets and retained receiver identities, with safe null handling.
This preserves the existing runtime contract and descriptor layout. The runtime
fixture qualifies copies, separate bindings, methods, generic targets, receivers and
nulls in both engines. Raven Object.ReferenceEquals consumers qualify Native and
ExtendedCli output in both engines and .NET. Direct Raven function `!=` still fails
before either writer (NEOMETA001), while its .NET control runs; compiler integration
and callable value-equality persistence remain separate qualifications. No Runtime
Contract, compiler source, public API, format-default or instruction change.
See [evidence](../validation/cli-callable-identity-20261127/README.md).

## Closed function union alternatives (2026-11-27)

Extended union signatures now include closed function alternatives, recursively using
existing union/function TypeSpec encodings and feature bits. Local/argument/return
storage, nested function results, retained class receivers, nulls and narrowing keep
their native semantics. Literal-null body lowering uses the destination union
default instead of an incompatible temporary array view. No new opcode, carrier, runtime representation, compiler
source, Runtime Contract or default-output change. Host snapshots/import forwarders,
Native/ExtendedCli execution and a Raven consumer qualify the slice; the same Raven
source runs on .NET with its existing Raven.Core dependency.

Open callable alternatives and function intersections remain outside the profile.
Structural method constraints still require closed nominal reference constituents;
expanding ordinary union signatures does not expand that constraint contract.
See [validation](../validation/cli-function-unions-20261127/README.md). Full-platform,
default-format and handoff gates remain open.

## Primitive union payloads (2026-11-27)

Extended union TypeSpecs now compose all 14 supported primitive/String signatures.
Standard isinst/unbox.any and literal-null comparisons preserve the existing native
union pattern/extraction contract. Native payloads now retain exact signed/unsigned
and native-integer identity across compact/banked layouts, including widening;
Boolean/narrow extraction follows CLI Int32 stack semantics. No language, Runtime
Contract, nullable-reference, feature-bit or default-format changes.

The Raven sample passes Native/ExtendedCli in both engines. Host snapshots/imports,
exact-identity execution and GC/union regressions pass. The full .NET control fails
in Raven's Test_nint IL; a separately compiled subset excluding native-integer calls
passes. Compiler source is unchanged; that discrepancy remains for integration.
See [evidence](../validation/cli-primitive-unions-20261127/README.md). Full-platform,
default-format and handoff gates remain open.

## Generic function union alternatives (2026-11-27)

Function alternatives inside union signatures/TypeSpecs can now retain method or
declaring-type VAR/MVAR scope. This supersedes the earlier closed-function-only
persistence restriction. The C# reader/writer and Rust reader share the mapping;
actual declaration/use scopes still reject invalid indices. Generic locals, casts,
method specialization and invocation preserve native behavior. Nominal constituents
and structural method bounds retain their closed-reference restrictions.

No new metadata tag, feature bit, carrier, instruction, compiler source, Runtime
Contract or default-format change. Authored Native/ExtendedCli controls and a Raven
method/type-generic sample qualify both engines; the same Raven source runs on .NET.
See [evidence](../validation/cli-open-function-unions-20261127/README.md). Broader open
structural shapes and full-library/default-format/handoff gates remain open.

## Nominal value union alternatives (2026-11-27)

Closed nominal values now use ordinary VALUETYPE/GENERICINST leaves inside extended
union TypeSpecs, preserving local/imported identity and exact arguments. Intersections
and structural method bounds remain reference-only. The C# metadata reader/writer owns
the signature mapping; the shared linker binds ancestry before validating constructed
union constituents against its context. Invalid base ownership still rejects, and the
Object/ValueType hierarchy remains intact. No extra tags, carriers, opcodes, Runtime
Contract changes or default-format changes are introduced.

Local and importing Raven struct consumers execute in both formats and both engines;
the local .NET control passes. Host enum-signature snapshots are inspection coverage,
not qualification of enum-union execution. See [evidence](../validation/cli-value-unions-20261127/README.md).
Broader open/value profiles and full-library/default-format/handoff gates remain open.

## Scoped nominal union alternatives (2026-11-27)

Extended CLI now retains VAR/MVAR arguments in nominal GENERICINST union alternatives,
including value types. This removes a closed-only persistence restriction while keeping
Object/ValueType ancestry, runtime union representation and Raven semantics unchanged.
Actual owner scopes still validate; intersections and structural method bounds remain
closed-reference-only. Bare parameter alternatives are not newly admitted. The C#
metadata reader/writer owns the mapping; no new tags, carriers, instructions, compiler
source, Runtime Contracts or output defaults are introduced. Generic imported-function
admission remains a separate compiler gap. See [validation](../validation/cli-open-nominal-unions-20261127/README.md).
Full-library/default-format/handoff gates remain open.

## Authored union function imports (2026-11-27)

`CreateFunctionReference` now admits recursive union signatures, preserving existing
storage admission, ownership, digest/core and method-scope validation. This closes the
generic cross-assembly rejection previously attributed to compiler admission: tracing
the diagnostic located the gap in neoCLR's metadata facade. No Raven compiler-source,
Runtime Contract, default-format, instruction or runtime representation change is made.
Existing structural TypeSpecs and CLI generic-call mappings carry the contract.
See [evidence](../validation/cli-authored-union-imports-20261127/README.md). Full-library,
format-default and final handoff gates remain open.

## Generic function tuple imports (2026-11-27)

The metadata facade now admits closed structural tuples in authored function references
and imports free functions with ordinary method generic parameters alongside closed
tuple signatures. Previously the former omitted tuple shapes and the latter required
nongeneric functions. Both restrictions were in neoCLR metadata APIs, not Raven source.
Generic parameter scopes, explicit tuple admission and dependency checks still apply;
open tuple elements remain outside the current API. Existing tuple TypeSpecs and CLI
generic-call encoding carry these signatures without new runtime semantics or opcodes.
See [validation](../validation/cli-authored-tuple-imports-20261127/README.md).
Compiler source, Runtime Contracts and output defaults remain unchanged; full-library,
default-format and handoff gates remain open.

## Symbolic tuple boundary audit (2026-11-27)

Native verification rejects symbolic tuple elements in both engine modes. The exploratory
metadata admission patch was discarded; preserve the closed-tuple runtime contract.
See [evidence](../validation/cli-scoped-tuples-20261127/README.md). Substitution tests alone
do not qualify execution or authorize semantic expansion during persistence migration.

## Jagged-array method references (2026-11-27)

Authored method-reference admission now recursively accepts vector elements, matching
namespace-function references. This removes the stale single-level array restriction
for signatures such as `Echo<T>(T[][])`. Generic scope and ownership remain recursively
validated. Existing SZARRAY/MemberRef/MethodSpec encoding and array runtime semantics
are unchanged; no Raven compiler source, Runtime Contract or default-format changes.
See [validation](../validation/cli-jagged-method-imports-20261127/README.md).
Full-library/default-format/handoff gates remain open.

## Jagged-array field references (2026-11-27)

`CreateFieldReference` now admits recursive vector signatures, matching function/method
references. Generic owner substitution already traverses each level. Ownership, owner
parameter scope, slot/name and storage rules remain unchanged. Existing CLI SZARRAY and
field MemberRef encoding retains the runtime array contract; no compiler source, Runtime
Contract, default-format or backend change is introduced. See
[validation](../validation/cli-jagged-field-imports-20261127/README.md). Full-platform gates remain open.

## Nested nominal function references (2026-11-27)

Authored free-function references now accept nested nominal signatures, matching method
reference admission. Existing TypeRef scopes preserve the declaring chain and ordinary
GENERICINST/MethodSpec retain arguments and calls. Ownership, generic scope and dependency
checks remain. No compiler source, Runtime Contract, output default or runtime semantic
changes are introduced. Raven nested-struct local/importing consumers are the execution
qualification; a nested generic class source probe retains a separate compiler admission
failure. See [evidence](../validation/cli-nested-function-imports-20261127/README.md).
Full-platform gates remain open.

## Nominal value field signatures (2026-12-02)

Authored field references now admit top-level nominal value types, including constructed
struct signatures such as `Payload<T>`. Generic owner substitution and recursive scope/
ownership checks remain unchanged. The previous cross-assembly failure came from the
metadata facade's reference-type-only whitelist, not runtime field storage. Standard CLI
VALUETYPE/GENERICINST and field MemberRef signatures carry the existing value semantics.
No compiler source, Runtime Contract, default-format, opcode or runtime layout changes.
See [validation](../validation/cli-value-field-signatures-20261202/README.md).
Full-library/default-format/handoff gates remain open.

## Nested nominal field signatures (2026-12-02)

Authored field references now accept nested nominal types, matching the existing method
and function signature paths. Declaring-chain identity and owner generic substitution
use ordinary CLI TypeRef scopes, GENERICINST and MemberRef encoding. Scope, ownership,
slot/name and readonly checks remain unchanged. No compiler source, Runtime Contract,
output-default, opcode, layout or runtime-semantic change is introduced. See
[validation](../validation/cli-nested-field-signatures-20261202/README.md).
Full-library/default-format/handoff gates remain open.

## Closed structural tuple fields (2026-12-02)

Stored fields and authored field references now admit existing closed structural
tuples. Field/MemberRef signatures reuse tuple encoding 0x50 and ordinary field IL;
.NET uses nominal ValueTuple storage instead. Existing tuple identity, ownership
checks and copy semantics are preserved. Raven local and importing consumers pass
both formats and engines, with a matching .NET control. Open tuple elements and
full-platform gates remain unqualified. No Runtime Contract or format-default change.

[Validation and limitations](../validation/cli-tuple-field-signatures-20261202/README.md).

## Callable field imports (2026-12-02)

Authored field references now admit structural callable signatures, recursively
validating result and parameter storage, including Void results. Imported owner substitution now traverses function
parameters and results, matching local fields; foreign/scope checks remain. Standard CLI MemberRef field access
uses the existing function TypeSpec extension; ordinary .NET represents such fields
with nominal delegate types. No runtime layout, callable semantics, compiler source,
Runtime Contract or format-default changes. Full-platform gates remain open.

[Validation and limitations](../validation/cli-callable-field-signatures-20261202/README.md).

## Structural union fields (2026-12-02)

Extended stored fields and authored field references now admit existing union
storage. Field signatures retain the union extension (0x51); ordinary field IL
loads/stores the existing runtime value. Unlike ordinary CLI nominal carrier
representations, structural identity remains in the signature. Explicit composition
admission, owner/scope checks and value semantics remain. No compiler source,
Runtime Contract or format-default changes; full-platform gates remain open.

[Validation and limitations](../validation/cli-union-field-signatures-20261202/README.md).

## Generic union field substitution (2026-12-02)

Local and imported constructed field references now substitute owner parameters
inside composition constituents, matching constructed method signatures. A field
`Payload<T> | int` on `Holder<int>` is seen as `Payload<int> | int`. Existing generic
scopes, union identity and CLI owner/signature encoding remain. This fixes metadata
facade stack validation before emission. Runtime compound-field validation now
uses the declaring owner arity, matching general field validation; no runtime representation, compiler source,
Runtime Contract or format-default changes are introduced. Full-platform gates remain open.

[Validation and limitations](../validation/cli-generic-union-fields-20261202/README.md).

## Intersection field persistence (2026-12-02)

Extended stored fields and authored field references now admit existing intersection
storage, using signature extension 0x52 and ordinary CLI field instructions. Existing
reference-only, extendable-bound and explicit composition admission checks remain.
Composition authoring recognizes explicitly registered interface contracts as valid
bounds; unresolved class bounds still reject. Authored method/constructor
signatures also admit validated intersections, enabling the importing constructor.
.NET has nominal interfaces/constraints but no matching first-class CLI intersection;
Raven keeps this source feature neoCLR-only. No runtime layout, compiler source,
Runtime Contract or format-default changes; full-platform gates remain open.

[Validation and limitations](../validation/cli-intersection-field-signatures-20261202/README.md).

## Intersection namespace-function imports (2026-12-02)

Authored namespace-function signatures now admit validated intersections, matching
method-reference admission. Generic calls retain scope and explicit composition
storage checks. Existing function manifests, MemberRef/MethodSpec and intersection
TypeSpecs carry the contract; no runtime, compiler-source, Runtime Contract or
format-default change. Runtime intersections remain neoCLR-specific, while .NET
continues to reject that type position. Full-platform gates remain open.

[Validation and limitations](../validation/cli-intersection-function-imports-20261202/README.md).

## Pointer field imports (2026-12-02)

Authored field references now admit bounded unmanaged-pointer signatures, matching
existing function/method contracts. Pointer target construction, ownership and owner
scope checks remain authoritative, including substitution. Standard CLI PTR and field
MemberRef encoding retain the existing raw-pointer representation. No new allocation,
dereference, runtime, compiler-source, Runtime Contract or format-default behavior.
Full-platform gates remain open.

[Validation and limitations](../validation/cli-pointer-field-imports-20261202/README.md).

## Return-type projection fields (2026-12-02)

Extended stored fields and authored field references now admit existing ReturnType<T>
projections. Imported constructed fields substitute their function operand and reduce
the result, matching local fields. Signature extension 0x55 and ordinary field IL
preserve the existing runtime type expression. Function constraints and owner scopes
remain required. .NET has no equivalent CLI projection type; Raven retains the target
boundary. No runtime layout, compiler-source, Runtime Contract or format-default changes.
Full-platform gates remain open.

[Validation and limitations](../validation/cli-projected-field-imports-20261202/README.md).

## Projected namespace-function import qualification (2026-12-02)

Existing reader-backed function imports preserve ReturnType<T> and the func
constraint. Raven selects this path for constrained native functions; the authored
CreateFunctionReference path is not a substitute for that contract. Regression
coverage now checks Native/ExtendedCli provider imports, projection reduction,
non-function argument rejection and exact snapshots. No implementation or target
semantic change; full-platform gates remain open.

[Validation and limitations](../validation/cli-projected-function-imports-20261202/README.md).

## Scoped nominal intersection operands (2026-12-02)

Extended intersection signatures now preserve scoped VAR/MVAR arguments inside
nominal reference constituents, including standalone TypeSpecs. Existing declaration
and use-site scope validation remains; structural method constraints still require
closed bounds. Existing First<T> & Second field/forwarding signatures and API-authored casts use the
same 0x52 extension and standard generic/cast/field IL. No new type category, runtime
representation, compiler source, Runtime Contract or format default. Full-platform
gates remain open.

[Validation and limitations](../validation/cli-open-intersection-fields-20261202/README.md).

## Imported explicit interface audit (2026-12-02)

[Provider/consumer evidence](../validation/cli-imported-explicit-audit-20261202/README.md)
proves an existing Native path missing from extended persistence: imported explicit
interface declarations in MethodImpl. Native Raven execution returns 42 in both
engines; extended consumer writing fails at its local-only guard. Prioritize matching
writer, facade reader and Rust reader support using standard MemberRef declarations,
with provider validation and exact explicit-slot identity. No mapping implemented by
this audit; full-library/default-format/handoff gates remain open.

## Imported explicit interface mappings (2026-12-02)

Extended CLI now persists explicit implementations of imported nongeneric and
constructed interfaces using ordinary MethodImpl rows, local MethodDef bodies and
MemberRef declarations parented by TypeRef/TypeSpec. Existing explicit-interface
views retain the external owner and generic arguments; immutable snapshots preserve
bytes. The reader validates local body/signature shape and duplicates. External
interface category, inherited conformance and exact declaration identity are checked
when providers bind, as with other imported contracts. Generic explicit methods
remain outside the existing bounded profile; this does not add a new semantic rule.
Native code generation resolves mapping imports before flattening load-set identities,
matching its treatment of imported calls. No new #Nex extension or public signature,
compiler source, Runtime Contract or format-default change.

Evidence: `docs/validation/cli-imported-explicit-20261202/README.md`. Full-library,
default-format and handoff gates remain open.
