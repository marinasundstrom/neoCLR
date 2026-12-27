# Metadata and compiled libraries

> **Preview availability** — The extended CLI sections describe the development toolchain.

Metadata describes the contents of a compiled neoCLR assembly: its modules, types,
functions, constants and references to other assemblies. It lets the compiler and
editor understand a library without its source files, and lets the runtime resolve
and check the code it executes.

## One library, several uses

Suppose an application imports a separately compiled library. The compiler reads its
public declarations and checks calls against their signatures. The editor uses those
same declarations for completion and navigation. At execution time, the runtime binds
the application's references to the supplied libraries and verifies instruction bodies.
Reading a library's metadata does not run its application code.

[Modules](../features/modules/) form namespaces for declarations. Assemblies package
those modules and supply dependency identity. Two assemblies can declare modules with
the same name without becoming the same owner.

<a id="what-an-artifact-contains"></a>
<a id="neox-framing-and-payload"></a>

<a id="cli-authoritative-migration-in-development"></a>

## CLI-authoritative migration

Closed function types can now appear inside union signatures. Raven can widen a
callback to a union, pattern-bind the function alternative and invoke it in both
engines. The metadata uses the existing union and function TypeSpec encodings;
open callable alternatives and callable structural bounds remain unqualified.

Object-to-function casts and type tests now use structural function TypeSpecs with
ordinary CLI instructions. Raven can pattern-bind an Object-held function and invoke
it in both execution engines; signature mismatch and null behavior remain unchanged.

Structural union/intersection casts and type tests now use ordinary CLI `castclass`
and `isinst` instructions with structural TypeSpec operands. Null behavior and
neoCLR's terminal cast failure remain unchanged. Raven union widening and authored
narrowing/null/failure cases are qualified in both engines; broader compiler
structural conversions and the complete format migration remain in development.

Type tests against generic parameters now use standard CLI VAR/MVAR TypeSpecs.
The runtime retains matching boxed values or references and returns null for a
failed test, preserving existing generic specialization behavior.

Structural tuple construction now uses `newobj` with the tuple TypeSpec as the
constructor owner. Nested tuples retain their existing value semantics. The tuple
signature remains a neoCLR extension, requiring a reader that understands it.

Array type tests and casts now use standard CLI instructions with array TypeSpec
operands, including jagged arrays. Existing mutable-array invariance remains;
this does not enable CLR reference-array covariance.

Floating-to-integer CLI conversions now preserve the existing truncation and saturation
rules in both engines, including NaN and infinity handling.

Bodyless runtime services now retain the standard CLI InternalCall flag. The runtime
continues to validate the service name and signature against its existing bindings.

Existing Self arguments in constructed interface bases now retain their implementing
type meaning in the extended format. This is a neoCLR extension; ordinary CLR readers
do not interpret it. Broader compiler and full-library qualification remain in progress.

Local generic interfaces now retain variance and constructed inheritance in standard
CLI metadata. The tested Raven consumer covers inherited calls, covariance and
contravariance in both engines. Imported generics and full class-library qualification
remain migration work; no source-language change is implied.

Bounded runtime readers now execute ordinary CLI scalar methods and local classes
and structs from their tables, signatures and method bodies, without a #Neo payload.
Nominal support includes Int32 instance fields, constructors, checked signatures and
explicit core-library identities. Local calls, stack bounds and initialization are
validated; unsupported metadata is rejected. The same emitted fixtures run in .NET
and both neoCLR execution engines. This starts a broader migration toward CLI
metadata with explicit neoCLR extensions; general CLI assembly support remains
incomplete. Bounded extended-CLI loading also resolves imported ordinary structs and
explicit Character providers. Character retains neoCLR UTF-8 grapheme storage, with
standard scoped nominal signatures and value instructions. Boxing and Object casts
retain an explicitly selected external root, including its co-owned ValueType foundation.
Nominal scalar literal fields preserve typed Constant rows and floating-point bits
without runtime storage. The existing Object/ValueType
hierarchy is preserved. [Reader contract and example](https://github.com/marinasundstrom/neoCLR/blob/main/docs/cli-metadata-profile.md).

## The existing native artifact layers

![PE transport, NEOX framing, execution encoding and semantic module](../metadata-format.svg)

Native metadata and instructions are carried in a **NEOX** container. It can be stored
as a standalone file or inside a PE file's **#Neo** stream. The layers separate file
framing, payload encoding and the meaning of the declarations and instructions.

| Layer | Purpose |
| --- | --- |
| PE wrapper, when present | Carries metadata streams in a familiar executable-file container |
| NEOX envelope | Identifies versioned sections and their boundaries |
| Native payload | Encodes declarations, references and instruction bodies |
| Resolved program | Binds those references to the actual supplied dependencies |

The current binary payload uses a restricted CBOR object encoding. JSON remains a
legacy/intermediate representation. Neither representation contains live objects,
open files or other execution state.

<a id="pe-is-a-container-not-a-compatibility-promise"></a>
<a id="validation-and-evolution"></a>

## Compatibility and validation

A PE file is not automatically a .NET assembly that the CLR can execute. neoCLR runs
the native model carried by `#Neo`; ordinary CLI tools may recognize the outer file
without understanding that model. The [platform comparison](../comparison/) explains
the broader relationship to .NET.

The runtime checks container structure and payload encoding, then resolves dependencies
and verifies executable code. A file that parses successfully has only passed the first
part of that process. Versioned contracts allow readers to reject features they cannot
preserve rather than silently misinterpret them.

For application development, keep compiler, library and runtime artifacts together as
shown in [setup](../try/). [Introspection](../features/introspection/) exposes supported
metadata views to programs; [reflection](../features/reflection/) adds controlled
construction and invocation.

## Implementing a reader or writer

The [repository format specification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/metadata-format.md)
covers byte layout, schema versions, size budgets, ownership validation and test evidence.
The [architecture guide](../architecture/) explains how metadata fits into the platform.

<a id="extended-cli-persistence-development"></a>

### Extended CLI persistence

The C# metadata API is intended to become `NeoCLR.Metadata`, retaining its Cecil-like
inspection and editing views. The first extended CLI persistence profile stores
namespace-level functions in ordinary method tables, tuple shapes directly in
signatures, and namespace/import relationships in versioned extensions. Both
execution engines support the bounded cross-assembly tuple fixture. Existing
Raven language semantics and default emission are unchanged; unions, intersections
and broader library migration remain subsequent work. See the
[host API reference](/docs/experimental-metadata.html#extended-cli-persistence).

The extended CLI profile also persists Int32/Boolean structural union
signatures through the existing composition API. Both alternatives round-trip
across assemblies in interpreter and native validation; wider union alternatives
remain subsequent work. Intersections over empty local interface declarations now
round-trip while preserving concrete reference identity in both engines. The
interfaces are nominal TypeDefs; the intersection itself is a structural signature.
Structural TypeSpec rows and ldtoken are now supported through the same signature
grammar. Raven main now offers opt-in extended output for global tuple/union
forwarding libraries, including standard Param names. Both engines execute the
[tested forwarding samples](https://github.com/marinasundstrom/neoCLR/tree/main/samples/metadata-forwarding).
Broader TypeSpec uses, logical-module manifests and general application output remain pending.

Metadata also persists vector and jagged-array signatures with standard
CLI SZARRAY encoding. A Raven vector forwarding sample runs in both engines;
Raven jagged-array callable imports are also verified in both engines, while
multidimensional shapes remain a gap.
This does not change the runtime array model.

Explicit logical modules, including empty declarations, now persist in the
development extended format. Namespaced Raven tuple forwarding is verified in
both engines. Logical owners remain distinct from the physical CLI module; matching
readers must support the new required extension bit.

The extended writer also supports typed locals through ordinary CLI
local signatures. Raven scalar and tuple-local examples run in both engines;
broader control flow and debug local scopes remain future work.


The extended writer and runtime admit ordinary
Int32 arithmetic using standard CIL add (0x58), sub (0x59), mul (0x5A) and neg
(0x65). Binary operations pop right then left and push Int32; neg consumes one
Int32. Overflow wraps, including negation of Int32.MinValue. No new extension bit
is required. Checked arithmetic, division and wider numeric types remain gaps.
The Rust low-level decoder adds `Operation::{Add, Subtract, Multiply, Negate}`;
decode success establishes framing only, while metadata lowering checks operand
types, stack bounds and returns. Existing C# IL-generator APIs retain their
signatures. The C# declaration reader continues to preserve bodies without
verifying their instruction stacks.


Extended output now also supports Int32 bitwise AND, OR, XOR and
complement, plus Boolean AND/OR/XOR. Raven masks, sign bits and Boolean truth tables
are verified in both engines using standard CLI instructions. Wider integers,
enums and shifts remain outside this profile. See the
[host API reference](/docs/experimental-metadata.html#extended-cli-persistence).


Int32 left and signed-right shifts are also supported in development extended
output through standard CLI shl/shr. Tests compare native and extended Raven
output in both engines, including sign extension and masked shift counts.
Unsigned and wider shifts remain gaps. See the
[host API reference](/docs/experimental-metadata.html#extended-cli-persistence).


Extended output also supports signed Int32 division and remainder.
Raven native/extended comparisons cover results and existing terminal fault codes
in both engines. The minimum-value remainder edge retains neoCLR's overflow fault;
unsigned and wider division remain gaps. See the
[host API reference](/docs/experimental-metadata.html#extended-cli-persistence).


Extended output now supports Int32 equality and signed ordering plus
Boolean equality. Raven Boolean results/locals and ordinary CLI Int32 comparison
results are tested in both engines. Boolean literals, negation and comparison-based
<=/>=/!= now use CLI Int32 stack semantics, retaining Boolean storage identity.
Extended br/brtrue/brfalse now support Raven conditionals, loops and short-circuit
evaluation in both engines. Exception flow remains a gap; see the
[host API reference](/docs/experimental-metadata.html#extended-cli-persistence).

Metadata support also includes signed I4 comparison branches in short
and long forms. Raven's six integer relations retain their behavior in both engines.
Exception flow remains a gap; see the [validation record](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-comparison-branches-20261114/README.md).

Support now includes unsigned I4 comparison branches, clt.un/cgt.un,
and standard UInt32 signatures with I4 stack semantics. Tested Raven examples cover
high-bit ordering, UInt32 locals, calls and returns in both engines. Floating-point ordered/unordered comparisons are now qualified below. [Validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-unsigned-branches-20261114/README.md).

Extended metadata supports Single/Double signatures, exact floating
literal bits, and .NET ordered/unordered comparison branches. Tested Raven examples
cover NaN, signed zero, infinities, locals and calls in both engines. EH remains a gap. [Validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-floating-branches-20261114/README.md).

Extended bodies support object-reference identity and null comparisons
using ordinary CLI instructions. Raven array ==/!= now reaches that backend path;
overloaded equality is unchanged. Alias, distinct equal-content and null cases pass
on .NET and both neoCLR engines. [Validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-reference-branches-20261114/README.md).

Extended bodies now support literal null in reference locals, arguments,
returns and null/reference branch joins. Both execution engines pass the same CIL
cases as the CLR, including live-stack backedges. Raven nullable array locals retain
source nullability. Nullable signature annotations, broader reference-type joins
and EH remain profile gaps.
[Validation and tested sample](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-null-flows-20261114/README.md).

Extended bodies now support standard CLI switch tables, including empty
and repeated targets, backward edges and out-of-range fallthrough. C# metadata
label-array authoring writes ordinary CLI, extended CLI and native bodies. A Raven
consumer of these functions runs in both engines; its match-lowering policy is
unchanged. Native dispatch currently uses comparisons rather than a jump-table
optimization. [Validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/cli-switch-20261114/README.md).


<a id="development-cleanup-regions"></a>

### Cleanup regions

Standard CLI small/fat EH sections can now be inspected and preserved. A bounded
single, straight-line finally runs on normal `leave` exits in both execution engines.
The `FinallyConsumer.rvn` sample
imports cleanup functions; Raven's exception-free target policy is unchanged.
Catch/filter/fault execution, general finally, loaded-body editing and panic unwinding
remain unsupported. See the [host metadata API reference](/docs/experimental-metadata.html)
for clause inspection and limits.


The host metadata reader also preserves the full supported method
component nesting depth in introspection and checks generic interface bounds using
the selected nominal primitive owner. Invalid CLI Module bounds are rejected;
reader size limits and Raven semantics are unchanged.


<a id="development-authoring-cleanup"></a>

### Authoring cleanup

The host metadata API now authors the bounded finally profile using method-owned
boundary labels and Leave/Endfinally. Ordinary and extended CLI writers preserve
standard small/fat EH clauses; a Raven consumer is tested in both execution engines.
Native-format output rejects these regions explicitly. Result continues to represent
recoverable errors; this does not add guest exceptions or panic unwinding. See the
[authoring API and example](/docs/experimental-metadata.html#finally-region-authoring-2026-11-15).


<a id="development-structural-function-signatures"></a>

### Structural function signatures

Extended CLI metadata now carries managed callable shapes inline and in TypeSpec,
without synthetic nominal declarations. Raven can forward simple and nested
callbacks across assemblies, verified in both execution engines. Existing callable
identity and .NET Func/Action transport remain unchanged. Direct callback creation
and invocation in extended CLI bodies remain future work. See the
[host API contract](/docs/experimental-metadata.html#extended-cli-structural-functions-2026-11-16).

Standard CLI callback construction and invocation
now work for global static targets with structural TypeSpec owners. Raven samples
bind local/imported functions and invoke nested callbacks in both engines, with
matching .NET results. Captured and instance-bound callbacks remain outside this
bounded extended CLI profile. See the metadata API reference for limits.

Bodyless interface methods and owner-bound Self/Self[]
signatures now persist in extended CLI. The port retains neoCLR's existing Self
meaning, with C# and Raven declaration checks in both engines. Broader generic
metadata and Self dispatch bodies remain unfinished; nullable-reference annotations
will retain their ordinary custom-attribute transport for now.

Native Self lowering no longer depends on an
unrelated generic declaration being present. Direct and generic-bound dispatch
are validated against the persisted C# and Raven Self contracts. Extended CLI
Self dispatch-body emission remains separate work.

Local nongeneric interface inheritance now persists through
standard CLI InterfaceImpl rows. The tested Raven diamond hierarchy retains inherited
Self contracts and runs in both engines. Generic/external bases and implementation
class persistence remain separate migration work. See the
[host API reference](/docs/experimental-metadata.html#extended-cli-local-interface-inheritance-2026-11-21).

Root classes and structs now persist with standard CLI
ancestry, instance Int32 fields, constructors and static methods. The Raven sample
executes class construction and struct copy mutation in both engines. Broader members,
generics and implementation relationships remain migration work. See the
[API profile](/docs/experimental-metadata.html#extended-cli-root-classes-and-structs-2026-11-21).

Local nonvirtual class/struct instance methods now persist
with standard HASTHIS signatures and direct calls. Both engines preserve struct
receiver mutation and copy independence. Virtual dispatch persistence remains pending.

Root-class virtual methods and local class `callvirt` now
persist with standard CLI flags and receiver null checks. Raven virtual calls run
in both engines; derived overrides and abstract classes still need migration.

Local concrete derived classes now preserve base constructor
calls, inherited fields and overridden methods through standard CLI metadata. Raven
base views and class casts run in both engines. Abstract/interface/generic relationships
remain migration work.

Abstract classes and abstract override slots now persist
with standard CLI flags and zero-body metadata. Raven dispatch through an abstract
intermediate class runs in both engines, preserving existing runtime validation.

Local interface implementations, class-reference casts and
interface calls now persist using standard CLI metadata and instructions. Raven
nonvirtual and inherited virtual implementations execute in both engines. Value-type
boxing/constrained calls and explicit/default/generic interface contracts remain work.

Local class/interface reference fields now persist
with standard CLI FIELD signatures and ldfld/stfld. Raven class sharing and struct
copy behavior pass both engines. Full class-library compilation and consumers remain
the end-to-end migration gate; small fixtures do not establish that readiness.

During development, Raven project builds can select the bounded extended writer
using `RavenNeoClrOutputFormat=ExtendedCli`. This is temporary migration configuration.
After full class-library and consumer qualification, extended CLI is intended to be
the neoCLR target default, with redundant format options removed. The full library
currently reaches encoding but still encounters unsupported metadata.

Module-level finite Double constants now use standard
CLI literal fields and Constant rows, with an explicit namespace extension. Existing
Raven import/inlining and constant-only libraries are qualified; the consumer runs
in both engines. Full library migration still needs assembly attributes and other
source-core declarations before extended CLI can become the default.

<a id="physical-module-annotations-development"></a>

### Physical module annotations

The extended CLI profile now preserves assembly and physical-module attributes in
ordinary CustomAttribute rows. Raven `[module: ...]` targets the physical module;
logical declaration modules remain separate. The current slice supports external constructors and local constructors within the
bounded executable profile, with primitive attribute data. Metadata inspection does
not execute constructors; explicit construction still uses ordinary IL.
Legacy native output rejects module annotations; richer attribute forms and full-core
migration remain pending. See the [host API reference](/docs/experimental-metadata.html)
and repository sample `samples/metadata-forwarding/AssemblyAttributes.rvn`.

<a id="string-literals-development"></a>

### String literals

Extended CLI now uses standard STRING signatures and #US/ldstr literals for valid
Unicode text, including empty strings, NUL and supplementary characters. Both engines
retain neoCLR's UTF-8 String behavior; invalid surrogate sequences reject. The tested
`samples/metadata-forwarding/Strings.rvn` demonstrates String arguments, locals and
results. This is a prerequisite for the source-owned Object root, whose full migration
is still pending. See the [host API reference](/docs/experimental-metadata.html).

Source-owned baseless Object declarations now persist too,
including protected constructor calls and derived virtual dispatch. C# and Raven
samples pass both engines using explicit host root selection. Deserialization does
not grant root ownership. Full class-library migration remains open; the next
observed full-core guard is HebrewCalendar's unsupported declaration profile.

Extended CLI properties now use standard property and
accessor tables. Existing views preserve static/instance accessors, index parameters
and supported structural signatures. Raven property assignment/getting passes both
engines; primitive property reflection also passes a .NET comparison. Init-only setters
and property attributes remain unported. Full-core encoding now reaches System.SByte.

Narrow signed/unsigned integer signatures and ordinary
conversion instructions now preserve I4 stack behavior through typed calls, locals
and results. .NET boundary comparisons and Raven samples pass both engines. Runtime
primitive declarations and broader numeric instruction coverage remain migration work.

<a id="local-struct-storage-development"></a>

### Local struct storage

Extended CLI bodies now preserve local struct copies and replacement through standard
ldobj/stobj and typed managed references. The tested Raven StructStorage sample
preserves its saved copy when the original changes. Primitive storage bindings and
broader managed-reference admission remain migration work; full-core/default-format
qualification is still pending.

<a id="primitive-storage-bindings-development"></a>

### Primitive storage bindings

Extended CLI now preserves supported scalar providers and memberless primitive
references through an explicit required metadata binding. Ordinary TypeDef ancestry
retains the Object/ValueType hierarchy. The tested Raven SByte provider reads and
replaces scalar storage in both engines, including signed boundaries. Broader core
library support and default-format qualification remain work in progress.

<a id="type-level-attributes-development"></a>

### Type-level attributes

Extended CLI preserves custom attribute data on supported class, struct and interface
declarations using standard metadata rows. Primitive fixed and named values can be
inspected without running constructors. The TypeAttributes Raven sample runs in both
engines; enum payloads and broader annotation support remain migration work.


<a id="local-enums-development"></a>

### Local enums

Extended CLI persists local Int32 enums with ordinary System.Enum ancestry,
value__ storage, literal constants and FlagsAttribute. Signed and unnamed values,
calls, fields and managed-address storage preserve the existing runtime contract.
The Raven EnumStorage sample passes both execution engines. Imported/wider enums
and enum-valued attribute arguments remain migration gaps.


<a id="enum-valued-attribute-data-development"></a>

### Enum-valued attribute data

Local Int32 enum fixed arguments now persist with their nominal constructor signature
and signed payload. Metadata inspection does not run constructors. The Raven
EnumAttributes sample passes both engines; imported enum arguments, named enum values
and type/array payloads remain migration gaps.


<a id="grapheme-storage-development"></a>

### Grapheme storage

Extended CLI retains System.Character as a value type with explicit runtime grapheme
storage binding. Its signatures reference the nominal type; CLI UTF-16 Char is not
reused for UTF-8 graphemes. The Raven provider fixture passes both engines. Imported
grapheme bindings and complete source-core execution remain migration gaps.

<a id="nested-declarations-development"></a>

### Nested declarations

Extended CLI uses the standard NestedClass table for supported nongeneric nested
classes and structs. Raven's tested example constructs equally named types in two
separate owners and runs in both engines. Generic nesting, imported nested references
and complete nominal union carriers remain migration gaps.
See the [metadata API reference](/docs/experimental-metadata.html).

<a id="value-overrides-development"></a>

### Value overrides

Extended CLI retains ordinary reused virtual slots for nongeneric struct overrides.
The Raven sample calls ToString and GetHashCode through managed receivers in both
engines. Boxed/constrained calls and complete nominal union carriers remain migration
gaps. The [metadata API reference](/docs/experimental-metadata.html) describes the bounds.

<a id="carrier-storage-development"></a>

### Carrier storage

Extended CLI preserves byte fields and nested struct payloads with ordinary field
signatures and ldflda addresses. The tested Raven sample preserves value-copy isolation
when a nested payload is changed. Complete nominal unions, readonly fields and imported
instance members remain migration work; see the [metadata API reference](/docs/experimental-metadata.html).

<a id="scalar-field-storage-development"></a>

### Scalar field storage

Extended CLI supports Boolean, 8/16/32-bit integer, floating and String instance fields
with existing truncation and rounding behavior. The Raven settings sample runs in both
engines. Readonly/static fields, wider integers and nullable String flows remain migration
gaps. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="owned-string-storage-development"></a>

### Owned String storage

Extended CLI can bind an owned System.String declaration to existing UTF-8 runtime
storage while retaining Object ancestry. A small Raven provider executes direct instance
methods in both engines. Full String implementation, constructors, imported bindings
and generic class-library declarations remain migration work.
See the [metadata API reference](/docs/experimental-metadata.html).

<a id="nominal-static-imports-development"></a>

### Nominal static imports

Extended CLI uses ordinary TypeRef-owned MemberRefs for supported static methods on
external nongeneric classes and structs. Separate Raven provider/consumer examples run
in both engines; dependency identity, visibility and result signatures remain checked.
Imported instance methods and generic owners are still migration work.
See the [metadata API reference](/docs/experimental-metadata.html).

<a id="core-object-signatures-development"></a>

### Core Object signatures

Extended CLI now retains explicit core Object identity through standard OBJECT
signatures and castclass Object. A Raven class-to-Object round trip passes both
engines. Broader imported nominal signatures and isinst remain migration gaps.

<a id="reference-type-tests-development"></a>

### Reference type tests

Extended CLI now carries reference isinst with matching-reference/null semantics.
A Raven class/String sample passes both engines. Boxed-value and structural targets
remain migration gaps; this does not change source-level type-test semantics.

<a id="imported-instance-calls-development"></a>

### Imported instance calls

Extended CLI now carries direct reference-instance MemberRefs. A separate Raven
String provider/consumer pair passes both engines with explicit ownership selection.
Imported callvirt, value receivers and generic owners remain migration gaps.

<a id="local-value-boxing-development"></a>

### Local value boxing

Extended CLI now supports standard box, value-target isinst and unbox.any for local
value types. A Raven sample verifies copy isolation in both engines. Imported value
classification and generic/structural boxing remain migration gaps.

<a id="floating-arithmetic-development"></a>

### Floating arithmetic

Extended CLI bodies support standard floating arithmetic, including remainder, with
Single storage rounding. A compiled Raven consumer exercises these operations in the
interpreter and native ARM64 backend. Full class-library qualification remains open.

<a id="generic-declarations-development"></a>

### Generic declarations

Generic class and struct declarations now retain standard CLI parameter metadata and
formal type signatures. Compiled Raven identity methods run on closed integer and tuple
owners in both engines. Constructed references, generic initialization and memory-view
persistence remain migration work; this is not full class-library qualification.

<a id="generic-defaults-in-extended-cli-development-2026-11-21"></a>

### Generic defaults in extended CLI

Raven's `default(T)` now persists with standard CLI `initobj` and a VAR TypeSpec.
Class/struct reset methods run with integer, tuple and reference arguments in both
engines. Fresh-local initialization is checked as an adjacent address/initialize pair.
Direct nominal operands, constructed generic call sites and full-core qualification
remain migration work; the default format has not changed.

<a id="constructed-generic-fields-development-2026-11-21"></a>

### Constructed generic fields

Local constructed generic signatures now use standard GENERICINST encoding. Their
field references use ordinary MemberRef rows with TypeSpec owners. The tested Raven
sample covers class/struct construction, field reads/writes, defaults and concrete
`Identity<int>` access, with integer and tuple storage running in both engines.
Constructed method references, imported generic owners and full-core qualification
remain migration work.

<a id="constructed-generic-calls-development-2026-11-21"></a>

### Constructed generic calls

Raven-emitted constructed class/struct constructors and static/virtual calls now use
standard CLI instructions and TypeSpec-owned method references. The tested sample runs
in both engines, including a tuple round-trip through a constructed class. Overload
binding preserves the selected declaration before type substitution. Imported generic
owners, method generics and full-core qualification remain migration work.

Metadata now persists nominal `initobj` operands as ordinary TypeDef/TypeRef
tokens. The tested Raven example initializes and resets a struct with `default(Cell)`;
authored controls clear class/Object references. These execute in both engines without
changing Raven semantics. See the [metadata API reference](/docs/) for operand limits;
full class-library migration remains in progress.

Extended metadata preserves explicit opaque memory-view declarations while
keeping ordinary generic/property tables and ValueType ancestry. Raven generic property
and indexer consumers run in both engines. Byte-view default controls also pass; full
view bodies/imports and broader native element support remain incomplete.

Extended metadata also stores structural callbacks in instance fields.
The tested Raven callback-box sample initializes, replaces, returns and invokes a stored
callback in both engines. Generic owner scope is checked at declarations and call sites;
full class-library persistence remains in progress.

<a id="development-wide-integers-in-extended-cli-2026-11-21"></a>

### Wide integers in extended CLI (2026-11-21)

WriteExtendedCliAssembly and ReadExtendedCliAssembly now retain Int64/UInt64 fields,
parameters, locals and results with standard CLI I8/U8 signatures and I8 stack behavior.
Existing Emit APIs persist ldc.i8, conv.i8/u8, signed/unsigned arithmetic and I4-count
shifts. Mixed-width operands reject during execution admission. No API signature or
Raven semantic changes; floating/integer conversions and native-sized integers remain
outside this bounded profile. Full-core qualification is still open.
See [the metadata API reference](/docs/experimental-metadata.html).

<a id="development-constructed-generic-fields-2026-11-21"></a>

### Constructed generic field storage (2026-11-21)

WriteExtendedCliAssembly now persists local constructed generic instance fields,
including owner VAR arguments and nested constructed types. ReadExtendedCliAssembly
and FieldDefinition.TryGetSignature expose the existing ReferencedGenericInstance
view; snapshots retain exact bytes. Definition, arity, category and argument scope
remain validated. Existing generic field operations execute in both engines without
changing Raven semantics. Imported generic definitions and readonly fields remain
outside this bounded profile; full-library qualification remains open.

<a id="development-readonly-instance-fields-2026-11-21"></a>

### Readonly instance fields (2026-11-21)

TypeBuilder.AddField(isReadOnly: true) now persists CLI InitOnly through
WriteExtendedCliAssembly. ReadExtendedCliAssembly retains the flag in
FieldDefinition.Attributes and exact snapshots. Both engines use existing readonly
verification: declaring-constructor initialization succeeds, later direct stores
reject, and field addresses retain readonly restrictions. Existing init-accessor
semantics are unchanged; this slice adds no static-field or init-accessor persistence.
Raven class, generic and struct samples pass both engines. Full-core admission remains
incomplete at the KeyValuePair<K,V> record-struct declaration.

<a id="development-init-only-setter-persistence-2026-11-21"></a>

### Init-only setter persistence (2026-11-21)

TypeBuilder.AddProperty(isInitOnly: true) now writes a required IsExternalInit return
modifier on the instance Void setter in extended CLI. PropertyDefinition.IsInitOnly
retains the association on reading; immutable snapshots preserve exact bytes.
Constructed setter references must retain the declaration's modifier. Unknown/optional
markers, non-Void results and unassociated modified methods reject. Existing runtime
init-accessor privileges remain in force; this is no new runtime initialization barrier.
The bounded profile supports external AssemblyRef-scoped markers and local setters;
other custom modifiers and imported setters remain gaps. Raven accessor declarations
and authored generic setter invocation pass both engines. Full-core admission remains
incomplete.

<a id="development-array-fields-and-executable-array-bodies-2026-11-21"></a>

### Array fields and executable array bodies (2026-11-21)

WriteExtendedCliAssembly now supports vector-array instance fields and existing
NewArray, LoadArrayElement and StoreArrayElement APIs using ordinary CLI newarr and
typed ldelem/stelem. Scalar element types can occupy TypeSpec rows. Both readers retain
array field signatures, generic element scope and jagged shape; readonly fields retain
shared mutable array contents. Execution admission currently requires I4 indices and
lengths. Bounds/null faults and default initialization use existing runtime contracts.
Other array opcodes, native-sized counts and open VAR-bearing array TypeSpecs remain
outside this bounded profile. Full-core qualification remains incomplete.

<a id="development-argument-stores-and-string-construction-2026-11-21"></a>

### Argument stores and String construction (2026-11-21)

WriteExtendedCliAssembly now persists StoreArgument/Emit(Starg) as standard CLI starg;
execution admission also accepts its short form, with checked argument indices and
existing typed storage rules. Explicit runtime String owners can persist constructors
that initialize their intrinsic receiver slot. Both readers retain constructor metadata
and Object ancestry. This reuses neoCLR's existing String factory/receiver semantics;
it does not turn an arbitrary CLR class into intrinsic text. Other primitive constructors
and type initializers remain outside the profile. Raven bootstrap ownership and ordinary
argument-store controls pass both engines; full-library qualification remains open.

<a id="development-runtime-value-storage-2026-11-21"></a>

### Runtime Value storage (2026-11-21)

Extended CLI preserves explicit System.Runtime.Value storage bindings through ordinary
nominal signatures. The tested Raven bootstrap sample passes default values through
fields in both engines. Generic packing/unpacking and full-library qualification remain
open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-native-integers-2026-11-21"></a>

### Native integers (2026-11-21)

Extended CLI now preserves native-integer storage, standard conversions and matching
native arithmetic. Tested Raven field/conversion examples execute in both engines;
authored controls agree with .NET on 64-bit ARM64. Pointer signatures and full-library
qualification remain open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-static-storage-2026-11-21"></a>

### Static storage (2026-11-21)

Extended CLI preserves static/readonly fields, standard field access and type
initializers. Tested Raven examples retain once-only initialization and separate
closed-generic storage in both engines. Static field addresses/imports and full-library
qualification remain open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-unit-storage-2026-11-21"></a>

### Unit storage (2026-11-21)

Extended CLI preserves inhabited unit values separately from no-result signatures
and literal null. Tested authored unit callbacks and Raven consumed unit calls execute
in both engines. Full-library qualification remains open. See the
[metadata API reference](/docs/experimental-metadata.html).

<a id="development-generic-category-constraints-2026-11-21"></a>

### Generic category constraints (2026-11-21)

Extended CLI preserves reference, value and default-constructor constraints using
standard generic parameter flags. Tested Raven closed-type calls execute in both engines;
invalid arguments are rejected. Broader constraints and full-library qualification remain
open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-closed-families-2026-11-21"></a>

### Closed families (2026-11-21)

Extended CLI preserves closed class/interface families and direct-child inspection.
Tested Raven inheritance runs in both engines. Direct extensions remain confined to
the defining assembly, while open children stay extensible. Full-library qualification
remains open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-nested-generics-2026-11-21"></a>

### Nested generics (2026-11-21)

Extended CLI retains explicit nested class/struct parameter scopes and ownership using
standard CLI tables. A Raven nested generic struct and authored nested classes execute
in both engines. Broader source capture and full-library qualification remain open.
See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-pointer-storage-2026-11-21"></a>

### Pointer storage (2026-11-21)

Standard CLI pointer signatures retain existing fields and call signatures. Authored
generic storage and an unsafe Raven sample execute in both engines. Addresses remain
non-owning and untraced; general pointer operations and full-library qualification stay
open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-runtime-type-handles-2026-11-21"></a>

### Runtime type handles (2026-11-21)

Extended CLI preserves existing intrinsic type-handle storage through nominal signatures
and an explicit binding. A tested Raven typeof consumer passes its handle through a
configured introspection contract in both engines. Full-library qualification remains
open. See the [metadata API reference](/docs/experimental-metadata.html).

<a id="development-nominal-generic-bounds-2026-11-21"></a>

### Nominal generic bounds (2026-11-21)

Extended CLI preserves existing local class/interface constraints using standard CLI
rows. Authored and Raven constrained calls execute in both engines; invalid arguments
reject. Broader generic constraints and full-library qualification remain open. See the
[metadata API reference](/docs/experimental-metadata.html).

<a id="development-class-library-namespaces-2026-11-21"></a>

### Class-library namespaces (2026-11-21)

Extended CLI now admits ordinary classes under System namespaces while retaining
explicit checks for intrinsic types. Authored and Raven examples execute in both engines.
Generic interfaces and full-library qualification remain open. See the
[metadata API reference](/docs/experimental-metadata.html).

### Generic methods in the development CLI profile

Local unconstrained generic functions and direct instance calls now use standard CLI
GenericParam, MVAR and MethodSpec metadata. Existing structural tuples can be method
arguments. Imported generic methods, generic owner combinations and constraints remain
migration work; this does not change Raven semantics or the default output format.

The CLI profile also preserves terminal `fail` diagnostics using ldstr/throw.
neoCLR retains its exception-free terminal behavior; this does not introduce catchable
exceptions or broaden cleanup guarantees.

Explicit nullable parameter and return annotations now survive the development extended
CLI format using standard .NET NullableAttribute metadata. Raven consumers can recover
those annotations from compiled libraries; reference layout and runtime null behavior
remain unchanged.

The type-token profile includes method type parameters through standard
MVAR TypeSpec metadata. Generic typeof retains its method scope and runtime type identity.

The extended format also carries neoCLR's existing Value pack/test/unpack
operations with an explicit required feature. These preserve exact nominal/structural
payload types and remain separate from ordinary Object boxing.

<a id="dependent-function-signatures-development"></a>

### Dependent function signatures

Extended CLI now retains a function-constrained method signature through a required
`#Nex` relationship between its MethodDef and TypeSpec. Abstract declarations and
boxed implementations preserve their existing runtime contracts. A tested Raven
forwarding sample executes in both engines. Imported library execution remains an
open qualification gate; this does not claim general dependent-call support.
See the [metadata API reference](/docs/experimental-metadata.html) for the current scope.

Imported unit types now retain their explicit provider binding for value signatures
and default initialization. A full-core Raven unit sample runs in both engines.
Imported unit-valued calls also retain their result shape, including a tested
cross-assembly Raven `Identity<unit>` call.

Internal types emitted independently by different assemblies now keep distinct
execution identities while introspection retains their source names. A two-assembly
Raven callback sample passes both engines. Complete Signals now passes both engines
after native unit-boxing and dependent parameter-origin fixes. Zero/two-argument
Raven callback forwarding is also qualified.

Direct imported init-only setters now preserve the standard IsExternalInit modifier
for generic and nongeneric owners, with provider agreement checked during loading.
The symbol-only authoring API now accepts an init-only flag. Raven’s emitter still
needs to propagate that fact; malformed imports
are rejected rather than treated as ordinary setters. See the metadata API reference
for the qualified scope.

Imported Int32 enum conversions now retain nominal storage signatures while using
ordinary CLI Int32 evaluation-stack behavior. A full-core Raven enum conversion
sample runs in both engines; named and undefined values are preserved. This does not
yet qualify every imported enum boxing or storage operation.

Imported Int32 enums also support default initialization and typed managed-address
reads/writes. Raven ref and copy flows run in both engines, retaining nominal address
identity even when enum underlying types match.

Imported Int32 enum boxing and type tests now use ordinary CLI instructions and
scoped type references. neoCLR retains exact enum identity when unboxing, unlike
.NET's allowance for another enum with the same underlying type.

Imported Int32 enum arrays have also passed initialization, element read/write and
null/bounds checks, with a Raven `Array<T>` consumer running in both engines.

Extended metadata also preserves typed managed element addresses with standard
ldelema. Native scalar/Int32-enum address flows are tested; Raven's direct ref-element
emission remains an integration gap.

The extended reader accepts compact ldelem.i4/stelem.i4 as well as token-bearing
array operations, retaining nominal Int32 enum storage. Other compact forms remain
outside this qualification.

Compact I8, R4 and R8 array operations also retain existing 64-bit integer and
Single/Double storage behavior, with both-engine and normalized Raven validation.

Compact byte and 16-bit integer operations preserve truncation and opcode-selected
signed/unsigned extension. Byte-array Raven code is validated through compact-opcode
normalization in both engines; Boolean/Char aliases remain separately unqualified.

Compact native-sized integer array operations and unsigned 32-bit loads are also
qualified, including values beyond 32 bits in a normalized Raven nint-array probe.

Compact reference loads/stores now reuse the existing typed array contract. Class,
Object, string and jagged fixtures pass both engines, as does a normalized Raven
string-array sample. Covariance and runtime-checked incompatible stores remain
unqualified alignment gaps; writer defaults are unchanged.

Compact byte-array operations also accept Boolean storage, preserving noncanonical
bytes and signed/unsigned load extension. .NET controls, both engines and a normalized
Raven bool-array sample pass. This does not change Raven's Boolean source semantics.

Array element operations accept native-sized indices through the metadata API and
runtime, with bounds checked before narrowing. Direct Raven nint indexing remains
an emitter gap; a Raven-provider harness qualifies the runtime boundary in both engines.

Compact reference-array operations on literal null now reach the runtime null fault
without requiring an Object TypeRef. The internal null representation preserves
reference consumers without adding a metadata dependency or changing literal identity.

Array fault ordering now agrees between both engines: a null receiver takes precedence
over an invalid index. Non-null arrays retain index-range faults. This is a terminal
diagnostic correction, with no change to Raven source or the exception-free model.

Native-sized counts, including direct ldlen results, are accepted by newarr in the
metadata API and both engines. Full-width validation precedes the existing allocator
ABI. Array size limits and terminal diagnostics are preserved; the public `Array<T>`.Create
parameter remains Int32.

The metadata body validator treats raw ldlen results as ordinary native-integer stack
values. Native signed/unsigned locals, calls and returns share this evaluation category
while their declared signatures remain distinct. No synthetic length marker is needed.

Extended CLI now preserves nongeneric imported class bases through standard
scoped Extends metadata. Provider-owned storage, base construction and virtual overrides
are qualified with a two-assembly Raven sample in both engines. Constructed external
ancestry and complete library/default-format qualification remain ongoing.

Metadata import and extended CLI now support nongeneric abstract-class
slots and ordinary override dispatch across assemblies. A direct Raven sample passes
both engines; null receiver faults remain terminal. Broader generic inheritance and
complete library/default-format qualification remain ongoing.

Extended CLI retains local constructed class bases such as `Base<int>`
through standard TypeSpec Extends. Generic storage, constructor chaining and overrides
pass both-engine controls; a direct Raven consumer also passes. Constructed external
ancestry and full-library/default-format qualification remain ongoing.

Extended CLI now also preserves imported constructed class bases through
scoped TypeSpec Extends. Provider-owned generic storage and overrides pass .NET and
both-engine controls, including a direct two-assembly Raven sample. Complete library
and default-format qualification remain ongoing.

Extended union signatures preserve all supported primitive and String
alternatives. Raven round-trips pass in both execution engines, including exact signed/
unsigned distinctions during native widening. This qualification does not complete
the broader format migration or resolve Raven's separate .NET native-integer IL gap.

Function alternatives in unions also retain enclosing method/type
generic parameters. Authored locals/casts and Raven generic forwarding execute in both
engines; this replaces the earlier closed-function-only persistence restriction.

Closed struct alternatives retain nominal value identity in extended
union signatures. Local and importing Raven consumers pass both execution engines;
metadata inspection coverage for enums does not yet qualify enum-union execution.

Extended union signatures also retain generic parameters inside nominal
alternatives such as `Payload<T> | int`. Generic importing functions remain a separate
compiler admission gap; this does not complete the broader migration.

Authored namespace-level function references now admit union signatures,
closing the generic import gap described above through the existing metadata facade.

Metadata APIs also support closed tuples crossing generic namespace-level
function calls, using existing tuple TypeSpecs and generic specialization. Open tuple
elements remain outside this qualification.

Authored method references retain jagged-array signatures through ordinary
CLI array and generic-call encoding, matching namespace-function array imports.

Authored field references also preserve jagged arrays, including generic
owner substitution, through standard CLI array signatures.

Authored namespace-function references retain nested nominal signatures
through CLI TypeRef declaring scopes, including nested generic struct forwarding.

Authored field references also retain nominal struct storage signatures,
including generic owner substitution, through ordinary CLI value-type encoding.

Authored field signatures preserve nested nominal types and their declaring
scopes, including constructed nested struct storage.

## Closed structural tuple fields (2026-12-02)

Stored fields and authored field references now admit existing closed structural
tuples. Field/MemberRef signatures reuse tuple encoding 0x50 and ordinary field IL;
.NET uses nominal ValueTuple storage instead. Existing tuple identity, ownership
checks and copy semantics are preserved. Raven local and importing consumers pass
both formats and engines, with a matching .NET control. Open tuple elements and
full-platform gates remain unqualified. No Runtime Contract or format-default change.

[Validation and limitations](../../../docs/validation/cli-tuple-field-signatures-20261202/README.md).

## Callable field imports (2026-12-02)

Authored field references now admit structural callable signatures, recursively
validating result and parameter storage, including Void results. Imported owner substitution now traverses function
parameters and results, matching local fields; foreign/scope checks remain. Standard CLI MemberRef field access
uses the existing function TypeSpec extension; ordinary .NET represents such fields
with nominal delegate types. No runtime layout, callable semantics, compiler source,
Runtime Contract or format-default changes. Full-platform gates remain open.

[Validation and limitations](../../../docs/validation/cli-callable-field-signatures-20261202/README.md).

## Structural union fields (2026-12-02)

Extended stored fields and authored field references now admit existing union
storage. Field signatures retain the union extension (0x51); ordinary field IL
loads/stores the existing runtime value. Unlike ordinary CLI nominal carrier
representations, structural identity remains in the signature. Explicit composition
admission, owner/scope checks and value semantics remain. No compiler source,
Runtime Contract or format-default changes; full-platform gates remain open.

[Validation and limitations](../../../docs/validation/cli-union-field-signatures-20261202/README.md).

## Generic union field substitution (2026-12-02)

Local and imported constructed field references now substitute owner parameters
inside composition constituents, matching constructed method signatures. A field
`Payload<T> | int` on `Holder<int>` is seen as `Payload<int> | int`. Existing generic
scopes, union identity and CLI owner/signature encoding remain. This fixes metadata
facade stack validation before emission. Runtime compound-field validation now
uses the declaring owner arity, matching general field validation; no runtime representation, compiler source,
Runtime Contract or format-default changes are introduced. Full-platform gates remain open.

[Validation and limitations](../../../docs/validation/cli-generic-union-fields-20261202/README.md).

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

[Validation and limitations](../../../docs/validation/cli-intersection-field-signatures-20261202/README.md).

## Intersection namespace-function imports (2026-12-02)

Authored namespace-function signatures now admit validated intersections, matching
method-reference admission. Generic calls retain scope and explicit composition
storage checks. Existing function manifests, MemberRef/MethodSpec and intersection
TypeSpecs carry the contract; no runtime, compiler-source, Runtime Contract or
format-default change. Runtime intersections remain neoCLR-specific, while .NET
continues to reject that type position. Full-platform gates remain open.

[Validation and limitations](../../../docs/validation/cli-intersection-function-imports-20261202/README.md).

## Pointer field imports (2026-12-02)

Authored field references now admit bounded unmanaged-pointer signatures, matching
existing function/method contracts. Pointer target construction, ownership and owner
scope checks remain authoritative, including substitution. Standard CLI PTR and field
MemberRef encoding retain the existing raw-pointer representation. No new allocation,
dereference, runtime, compiler-source, Runtime Contract or format-default behavior.
Full-platform gates remain open.

[Validation and limitations](../../../docs/validation/cli-pointer-field-imports-20261202/README.md).

## Return-type projection fields (2026-12-02)

Extended stored fields and authored field references now admit existing `ReturnType<T>`
projections. Imported constructed fields substitute their function operand and reduce
the result, matching local fields. Signature extension 0x55 and ordinary field IL
preserve the existing runtime type expression. Function constraints and owner scopes
remain required. .NET has no equivalent CLI projection type; Raven retains the target
boundary. No runtime layout, compiler-source, Runtime Contract or format-default changes.
Full-platform gates remain open.

[Validation and limitations](../../../docs/validation/cli-projected-field-imports-20261202/README.md).

## Scoped nominal intersection operands (2026-12-02)

Extended intersection signatures now preserve scoped VAR/MVAR arguments inside
nominal reference constituents, including standalone TypeSpecs. Existing declaration
and use-site scope validation remains; structural method constraints still require
closed bounds. Existing `First<T>` & Second field/forwarding signatures and API-authored casts use the
same 0x52 extension and standard generic/cast/field IL. No new type category, runtime
representation, compiler source, Runtime Contract or format default. Full-platform
gates remain open.

[Validation and limitations](../../../docs/validation/cli-open-intersection-fields-20261202/README.md).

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

The host introspection view now exposes MethodInfo.IsFinal alongside
IsVirtual/IsNewSlot, retaining the CLI distinction between an overridable slot and
a final interface implementation. See the [API reference](/docs/experimental-metadata.html).
Raven projection/admission integration remains separate work.
