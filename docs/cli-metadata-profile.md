# CLI-authoritative reader profiles

Development slice, 2026-11-14. Ordinary CLI bytes are authoritative for this profile:
the runtime reads tables, heaps, signatures and method bodies directly. It lowers
validated input into its internal execution model without a generated JSON file,
compiler subprocess or duplicate #Neo payload. This starts the broader
[migration](design/cli-authoritative-metadata.md), not general .NET assembly support.

## Shared framing and original scalar profile

- The existing bounded PE32/I386 IL-only container reader, with a 16 MiB image limit.
  This is a portable IL container profile, not a restriction to x86 execution.
- One Assembly and Module, unsigned/neutral, plus the standard `<Module>` TypeDef.
  Definitions use ordinary MethodDef rows and local MethodDef call tokens.
- Nongeneric static global methods with Int32 parameters and Int32 or void results.
  Public, assembly and private visibility are retained. No constructors or runtime
  implementation flags. Physical module names, assembly versions and source method
  tokens are retained in the runtime's existing origin model.
- Straight-line `nop`, integer constants, argument/local loads, local stores,
  `dup`, `pop`, local static `call`, and `ret`. Every admitted body must terminate
  in a return; code after a return is outside this first profile.
- Int32 locals through StandAloneSig; InitLocals supplies zero initialization.
  Without it, reads require prior assignment. Calls, returns, stack underflow,
  declared maxstack and slot/token bounds are checked before execution.
- `#~`, `#Strings`, `#Blob`, `#GUID` and optional `#US` streams. Small/wide heap
  indexes are decoded; row counts are bounded to 4096, parameters/locals to 256,
  each body to 64 KiB and cumulative body bytes to 1 MiB.

All declarations and bodies are checked, including unused methods. Unsupported
ordinary CLI facilities are coverage gaps, not revised semantics. The nominal
profile below extends table/signature admission. Generics, arbitrary external calls,
custom attributes, exception handling and signed images remain
outside these profiles. No ValueType ancestry or nullability semantics change.

## Local nominal profile (2026-11-14)

The reader now admits ordinary TypeDef, TypeRef, AssemblyRef, Field and constructor
MethodDef rows. Local nongeneric classes extend the supplied System.Object; local
sealed structs extend its System.ValueType. Extends is retained, not erased or
replaced with independent category flags. Sequential/auto layout with Int32 instance
fields is admitted; explicit/packed layouts and other field types are later work.
No runtime foundation is selected by a name alone.

CLASS/VALUETYPE signature uses must agree with local declarations. Nominal types
can appear in parameters, results and locals. Local static calls, constructors via
newobj, and field loads/stores preserve declaration ownership. Constructor receivers
use existing runtime value-address/reference rules; lowering removes the runtime's
inhabited-unit result after a value-address field store because CLI stfld has no
result. InitLocals initializes nominal locals through the existing default-value
contract. General reference conversions, instance dispatch, local inheritance chains,
interfaces, enums, static/readonly fields and explicit address instructions remain
outside this bounded importer.

Only external Object/ValueType TypeRefs and the Object constructor MemberRef are
currently admitted. The constructor call is executed, not discarded. Core assembly
references retain name, exact version, culture and public-key token in the source
manifest. `ModuleReference::Assembly` additionally requires the supplied module's
matching assembly identity at linking; the requirement survives native transport.
This is identity matching, not signature authentication or an implicit alias to
bundled System. This profile uses exact neutral identities and accepts token-only
AssemblyRef keys; broader CLI identity/forwarding policies are not implemented.

Nominal consumers supply an explicit native foundation and select its Object root
through existing host/CLI options. The test foundation implements that existing
runtime contract; it is not a translated/full CLR core library. The loader still
validates the selected Object and fieldless ValueType shapes and ancestry. Existing
primitive boxing/ancestry tests remain unchanged. Native selection now normalizes
scoped type uses through the interpreter's checked binder after original load-set
verification and before row relocation, preserving identity checks across engines.
That projection retains existing nominal array signatures for the compiler's separate
array handling; it does not introduce array-view semantics.

The independent `nominal.dll` fixture constructs Demo.Cell and Demo.Pair, passes
them through typed identity methods, stores/reloads locals and reads their fields.
Both paths return 42 in .NET, the interpreter and native macOS arm64 execution.
Tests also reject category mismatches, wrong field owners, malformed ownership and
base rows, invalid scopes/constructor references, wrong core identity, missing
foundations and malformed ValueType ancestry. See
[nominal validation](validation/cli-nominal-20261114/README.md).

Compatibility: the new Rust ModuleReference enum variant can require host source
updates for exhaustive matches. Native envelopes containing the new assembly
identity requirement need matching readers; existing Name/Exact forms retain their
behavior. No managed API, CLI wire encoding or Raven producer configuration changes.

## Extended tuple/function profile (2026-11-14)

The explicit `neoCLR.CLI.1` + `#Nex` profile adds namespace relationships, the
structural tuple signature expression and AssemblyRef-scoped global MemberRefs.
[The byte-level contract and diagrams](design/extended-cli-v1.md) define the exact
codes, fail-closed recognition, compiler-facing writer/reader, imports and limits.
Tuples retain their existing value semantics and descriptive names. No structural
union/intersection encoding or array-view redesign is included in this slice.

## Format selection and runtime APIs

`metadata_container::decode(image: &[u8]) -> Result<Module, Fault>` recognizes a
legacy #Neo stream or native marker before choosing that legacy decoder. It never
retries a malformed legacy image as ordinary CLI. An image without either uses the
bounded CLI reader, which rejects unknown streams and unsupported tables. The recognized extended profile requires exactly its version and feature mask; no
unknown extension is assumed optional or safe to ignore.

The returned Module is an internal semantic representation, not a new authoritative
wire format. `decode` does not run application code or establish full linked-program
validity. `metadata_container::load` adds existing legacy bundled-System validation;
`LoadedProgram::verify` performs runtime verification. Explicit load sets use
`assembler::ModuleInput::MetadataPe` and `read_modules` as before. Existing API
signatures are unchanged. Rust host API reference: [runtime hosting](../api-docs/runtime-hosting.md).

## Executable fixture and comparison

The independently emitted fixture uses .NET's System.Reflection.Metadata writer,
not neoCLR's native writer. Its Main loads 42, calls Identity(Int32), stores/reloads
an Int32 local and returns the result. The generator loads that same assembly in
.NET and checks that it returns 42. Native codegen selection and a linked macOS arm64 host
execute the same image with result 42. No #Neo stream exists.

```sh
dotnet run --project tests/fixtures/cli-authoritative/generator -- tests/fixtures/cli-authoritative
cargo run -- run tests/fixtures/cli-authoritative/scalar.dll --execution interpreter --show-result
```

The application exit code is **42**, so a shell reports a nonzero status despite
successful execution. `--show-result` writes the result diagnostic to stderr.
Changing the CLI constant to 43 changes neoCLR's result to 43 without modifying any
other metadata. Tests also reject inconsistent signatures, malformed tokens/heaps,
uninitialized locals, stack violations, unsupported metadata and every truncated
fixture prefix. Existing legacy-container and PE/CIL tests remain regression checks.

See [validation](validation/cli-authoritative-20261114/README.md) and the
[fixture source](../tests/fixtures/cli-authoritative/generator/Program.cs).

The extended profile now also admits scalar union signatures and intersections over
empty local interface declarations. These lower into existing structural type
representations; interfaces retain ordinary nominal TypeDefs. See the
[wire grammar and TypeSpec distinction](design/extended-cli-v1.md) and
[intersection qualification](validation/extended-cli-intersection-20261114/README.md).
Structural TypeSpec rows and ldtoken are now admitted by the extended profile.
Other TypeSpec uses, interface implementation/member tables and broader C# producer
admission remain pending. See [TypeSpec validation](validation/extended-cli-typespec-20261114/README.md).

The public low-level Rust CIL decoder exposes `Operation::LoadTypeToken(u32)` and
checks non-nil type-token framing. Exhaustive host matches must handle the new
variant. Extended executable admission separately requires a valid TypeSpec row;
recognizing a token family does not imply admitting it for execution.

Standard Param rows now preserve sparse argument names and source tokens through
MethodDef.ParamList ownership. Flags must be zero and sequences must be increasing,
nonzero and within the owning signature. Return rows/defaults/modes remain pending.
This ordinary table support applies to nominal/scalar CLI admission as well as the
extended profile. The new Raven opt-in output uses these rows; see
[compiler/runtime qualification](validation/raven-extended-cli-20261114/README.md).

Development update (2026-11-14): extended CLI vector/jagged signatures now use
standard SZARRAY and TypeSpec rows, preserving existing array references. Raven
main's `--extended-cli` vector forwarder is qualified in both engines; the subsequent Raven emitter follow-up also admits jagged callable imports
using recursive vector checks. Multidimensional ARRAY shapes and
array-view/type-system changes are outside this slice.

Explicit declaration-module manifests now persist in #Nex when required bit 0x10
is present. Names reuse #Strings, include empty modules, and must cover local
owners. The physical CLI Module table still contains one image row. Earlier
extended images remain inferred projections; older readers reject the new bit.
See [the mapping](design/extended-cli-v1.md#explicit-logical-module-manifests-2026-11-14).

Extended CLI now admits standard local signature rows and ldloc/stloc from the C#
writer, reusing the runtime's existing typed local decoder and assignment checks.
LOCAL_SIG contains the same bounded type grammar as method signatures. The C#
declaration reader checks local blobs/header tokens and retains immutable bytes;
instruction validation remains runtime-owned. [Details](design/extended-cli-v1.md#typed-local-signatures-2026-11-14).


Development update (2026-11-14): the extended writer and runtime admit ordinary
Int32 arithmetic using standard CIL add (0x58), sub (0x59), mul (0x5A) and neg
(0x65). Binary operations pop right then left and push Int32; neg consumes one
Int32. Overflow wraps, including negation of Int32.MinValue. No new extension bit
is required. Checked arithmetic, division and wider numeric types remain gaps.
The Rust low-level decoder adds `Operation::{Add, Subtract, Multiply, Negate}`;
decode success establishes framing only, while metadata lowering checks operand
types, stack bounds and returns. Existing C# IL-generator APIs retain their
signatures. The C# declaration reader continues to preserve bodies without
verifying their instruction stacks.


Development update (2026-11-14): standard CIL and/or/xor/not now persist Int32
bitwise expressions; matching Boolean and/or/xor retain Boolean results. Mixed
operands and Boolean complement reject. No new #Nex bit or carrier encoding is
needed. Raven binding, Runtime Contract configuration, native output defaults and
.NET target semantics remain unchanged. neoCLR owns persistence and runtime
admission; Raven's existing emitter supplies the graph operations. Wider integers,
enums and shifts remain outside this output profile. Matching writer/runtime
versions are required; no porting-branch merge is included.
[Qualification and revisions](validation/extended-cli-bitwise-20261114/README.md).


Development update (2026-11-14): Int32 left/signed-right shifts now persist as
ordinary CIL shl/shr, without a bridge carrier or #Nex change. No information is
lost for this subset. Existing five-bit count masking and sign extension remain
unchanged; unsigned/wider shifts remain profile gaps. Raven binding, Runtime
Contract configuration, native output defaults and .NET target behavior are
unchanged. neoCLR owns persistence/admission; Raven's existing emitter supplies
the operations. Matching readers/writers are required. Native and extended Raven
output are compared in both engines; no porting-branch integration is included.
[Qualification and revisions](validation/extended-cli-shifts-20261114/README.md).


Development update (2026-11-14): signed Int32 division/remainder now persist as
standard div/rem without a carrier or #Nex change. Existing neoCLR result and
fault semantics are preserved, including ArithmeticOverflow for minimum % -1;
this is not a claim of identical remainder edge behavior on every CLR. No supported
information is lost. Raven binding, Runtime Contract configuration, native default
output and .NET target semantics are unchanged. neoCLR owns persistence/admission;
Raven already emits these operations. Unsigned/wider division and comparisons
remain gaps. Matching readers/writers are required; no porting-branch merge.
[Both-engine qualification](validation/extended-cli-division-20261114/README.md).


Development update (2026-11-14): ceq/clt/cgt persist matching Int32 comparisons and
Boolean equality. Typed Raven results remain Boolean; ordinary scalar CLI loading
adapts results to Int32 0/1. No carrier, #Nex bit or source/runtime type-system
change. General CLI stack normalization, Boolean literals/negation, unsigned and
wider comparisons remain gaps. Raven binding, Runtime Contract configuration,
native defaults and .NET behavior are unchanged. neoCLR owns persistence/admission;
Raven already emits these operations. Matching readers/writers are required.
[Both-engine evidence and revisions](validation/extended-cli-comparisons-20261114/README.md).


Development update (2026-11-14): Boolean now uses the CLI Int32 evaluation category
in verification and both engines, while signatures/storage/boxing keep Boolean
identity. Loads zero-extend one byte and stores truncate; comparisons push I4 0/1.
Raven Boolean literals, negation and <=/>=/!= now persist with standard CLI
instructions. This supersedes earlier Boolean stack restrictions and the scalar
comparison adapter. Extended input branches and wider comparisons remain gaps.
[Contract](design/extended-cli-v1.md#boolean-evaluation-stack-alignment--2026-11-14)
and [Raven/native validation](validation/cli-boolean-stack-20261114/README.md).


Development update (2026-11-14): extended CLI labels and br/brtrue/brfalse now use
standard signed relative offsets; short forms are accepted on input. The reader
checks typed control-flow joins, definite local assignment, backedges, maxstack
and branch boundaries. Both engines preserve Raven conditionals, early returns,
loops, break/continue and short-circuit behavior, including skipped faults.
No #Nex change or compiler semantic change. Direct comparison branches, switch
and exception flow remain gaps; the scalar-only ordinary reader is unchanged.
[Contract](design/extended-cli-v1.md#branch-bodies--2026-11-14) and
[validation](validation/cli-branches-20261114/README.md).

### Integer comparison branches (2026-11-14)

Extended CLI persistence now fuses adjacent `equal`, `less` or `greater` plus
`branch.true`/`branch.false` into long `beq`/`bne.un`, `blt`/`bge` or `bgt`/`ble`.
Labels prevent fusion so branch entry points remain intact. This is persistence
lowering only: Raven semantics, Runtime Contract settings and native defaults stay
unchanged. No metadata table, signature, carrier or #Nex extension is introduced.

The nominal/extended reader accepts both short and long forms with two I4 operands,
left-before-right ordering and the existing boundary, CFG, local-assignment and
maxstack checks. It lowers into existing compare/conditional-branch instructions;
both engines need no new opcode. `bne.un` here supports integer inequality only.
Unsigned ordering, floating-point/unordered and reference comparisons, switch and
exception flow remain unsupported gaps. The ordinary global-only scalar reader
remains straight-line; this is not broader CLI admission.

Qualification uses `samples/metadata-forwarding/ComparisonBranches.rvn`, 36 inputs
in each persistence format in each engine, covering all six Raven relations,
negative values, equality and Int32 extremes. Native baseline uses the preceding
compiler; extended output uses the matching writer. Decoder/reader tests cover
all six direct opcodes in both forms. See
[validation](validation/cli-comparison-branches-20261114/README.md).

### Unsigned integer comparison branches (2026-11-14)

Extended CLI bodies now support `bge.un`, `bgt.un`, `ble.un`, `blt.un` in short and
long forms, plus `clt.un` and `cgt.un`. Operands are I4 bit patterns compared as
unsigned 32-bit integers. Equality/inequality keep their existing encodings.
The writer fuses adjacent unsigned comparison/conditional-branch pairs and stops
at labels; nonadjacent comparisons remain standalone CIL operations. The nominal
reader reuses existing unsigned runtime comparisons and CFG validation.

The bounded extended signature profile also admits standard ELEMENT_TYPE_U4 (0x09)
in the C# reader/writer and Rust reader. UInt32 declarations and storage remain
UInt32; evaluation uses I4, including arguments, locals, calls and returns. No
new #Nex flag, table, runtime opcode or Raven lowering is required. Existing scalar
union alternatives remain restricted to Int32/Boolean; this slice does not expand
union admission or the ordinary global-only straight-line importer.

`UnsignedBranches.rvn` checks six relations with zero, equality, UInt32.MaxValue,
0x80000000 and 0x7fffffff, including a UInt32 local and forwarding call. Native
baseline and extended images execute unchanged in interpreter and native arm64:
36 inputs per format (72 per engine). Runtime Contract settings, Raven semantics,
native defaults and .NET behavior stay unchanged. Floating/unordered comparisons,
reference comparisons, switch and EH remain gaps. See
[validation](validation/cli-unsigned-branches-20261114/README.md).

### Floating comparison branches (2026-11-14)

The bounded extended profile now admits standard Single/Double signature tags
0x0c/0x0d, ldc.r4/ldc.r8 with exact IEEE bits, and ordered/unordered comparisons.
Single storage loads onto F, represented by the runtime's existing binary64 stack
category; declaration and storage types remain distinct. C# graph verification
also normalizes Single/Double to F, including mixed-storage comparisons.

Writer fusion uses operand types from fresh graph validation. For floats,
clt + brfalse becomes bge.un, while clt.un + brfalse becomes bge; cgt has the
corresponding ble mappings. Integer mappings stay unchanged. Labels and unvisited
instructions prevent fusion. The reader applies the inverse type-aware mapping
into existing runtime comparisons. This retains .NET NaN behavior, signed-zero
equality and infinity ordering without a new runtime instruction or #Nex feature.

Raven's six relations are tested for Single and Double using NaN in either/both
positions, signed zero, infinities, equal and ordered finite values, plus locals
and forwarding calls/returns. Source semantics, Runtime Contract configuration,
native defaults and ordinary .NET emission remain unchanged. See
[validation](validation/cli-floating-branches-20261114/README.md).
Reference comparisons, switch, EH and broader floating arithmetic/conversion body
admission remain gaps. This does not expand scalar-union alternatives or the
ordinary global-only importer. Binary64 internal F is existing runtime behavior;
NaN payload propagation is not a new execution guarantee (encoded bits are retained).

### Reference comparison branches (2026-11-14)

The extended/nominal body reader accepts beq/bne.un (short/long), ceq and conditional
brtrue/brfalse on admitted object references. Equality compares identity, not contents.
The existing runtime ReferenceEqual/ReferenceIsNull operations provide execution;
no new execution opcode, metadata signature or #Nex flag is needed. Object ordering
branches and mixed integer/reference operands reject. Managed pointers and structural
value unions are not treated as object references by this admission.

Standard ldnull is admitted for comparisons, null tests and dup/pop. Its untyped
null marker is consumed during lowering without allocating a runtime object.
General null storage, call/return and null/reference control-flow joins remain gaps.
The bounded cgt.un reference case requires a literal null right operand and means
non-null; other reference cgt.un pairs remain unqualified. These are admission limits,
not alternative .NET semantics. Existing typed null references can flow through
already supported signatures/locals/calls independently of literal-null admission.

C# Ceq authoring verifies object operands and writes ceq/beq/bne.un for CLI or the
existing ref.eq for native images. Raven's portable backend gains an explicit,
default-off AllowsArrayReferenceEquality capability enabled by neoCLR. It lowers
built-in array ==/!= only when no operator method is bound and both operand types
are admitted. Overloaded equality, string equality and ordinary .NET emission are
unchanged. Prior neoCLR rejection was a bridge gap, not Raven language semantics.

`ReferenceBranches.rvn` tests same allocation, distinct equal-content arrays, both
null and either-null pairs: 15 cases per format, 30 per neoCLR engine, plus 15 cases
compiled/executed with Raven's .NET target. Native uses the existing reference-arena
profile with the explicit test foundation. Runtime Contract settings are unchanged.
See [validation](validation/cli-reference-branches-20261114/README.md).

Development (2026-11-21): the existing nominal class/struct profile is now available
through extended CLI authoring and snapshots: ordinary core ancestry, Int32 instance
fields, constructors/static methods, and local nominal signature components. Standard
ldarga/ldloca long/short decoding preserves slot identity and supports Raven's struct
field access/copy mutation. The separate literal/reference lowering still selects
native ref.eq for CLI reference identity comparisons; it does not reinterpret native
value equality. See [profile and limits](design/extended-cli-v1.md#root-nominal-declarations--2026-11-21)
and [tests](validation/cli-nominal-extended-20261121/README.md).

## Explicit PE sets (2026-11-21)

The host `metadata_container::decode_modules` entry point now collects bounded
nominal dependencies before lowering imported ordinary value signatures. Interpreter
mixed-input loading and native root/module loading share it. Standard CLI struct
forwarding executes in both engines with exact provider scope and either input order
(interpreter qualification). This adds no wire encoding and does not change Raven
semantics. [Host contract and limits](../api-docs/runtime-hosting.md#explicit-pe-dependency-sets-development-2026-11-21).

Mutually dependent unresolved value declarations, imported primitive binding, imported
value operands and C# writer/Raven emission remain migration gaps. Legacy #Neo, NEOX,
JSON and source modules do not provide CLI catalog declarations. Existing supported
String storage imports remain usable. [Evidence](validation/cli-pe-set-20261121/README.md).

### Floating arithmetic (2026-11-21)

The extended nominal body profile admits existing add/sub/mul/div/rem/neg instructions
for CLI F values. Single loads widen and storage/return boundaries round as before.
Mixed I4/F arithmetic, floating shifts and bitwise operations reject. No extension
record is needed. Native remainder now uses platform fmod/fmodf. See
[validation and remaining gaps](validation/cli-floating-arithmetic-20261121/README.md).

## Formal generic declarations (development, 2026-11-21)

`WriteExtendedCliAssembly` and its reader now support unconstrained invariant top-level
classes/structs with standard GenericParam rows and VAR (0x13) field, method and local
signatures. The existing `TypeDefinition.GenericArity`/`GenericParameterNames`, field
`TryGetSignature` and method `TryGetSignature` expose these declarations. Snapshots
preserve physical names and parameter tokens; runtime owner substitution retains
existing nominal identity and Object/ValueType ancestry. Different arities of the same
name stay distinct, including during native specialization. Malformed owner/order/flags,
arity or parameter scopes reject. No new #Nex encoding or source semantics are added.

A Raven library's generic identity methods execute on closed Int32 and structural-tuple
owners in both engines using runtime test hosts. Imported return contracts are checked
after owner substitution, with assembly identity and signature validation retained.
Raven-generated constructed references still need GENERICINST/TypeSpec-owned member
support. Default generic field initialization (initobj), method generics, constraints,
variance, nested generic ownership, generic properties/interfaces and memory views
remain gaps. The explicit extended selector remains temporary; full core is not qualified.
Runtime Contract configuration and ordinary .NET emission are unchanged.

See [validation](validation/cli-generic-declarations-20261121/README.md).

## Generic initialization in extended CLI (2026-11-21, development)

The metadata writer now preserves Raven's existing `default(T)` emission as standard
`initobj` (FE 15) with a TypeSpec containing VAR (13 plus the type parameter ordinal).
Both readers preserve the signature and original image. Instruction validation remains
runtime-owned: the loader checks the type parameter against the method's declaring
type, the managed pointer's exact storage type, and definite assignment. A fresh local
may be initialized through an adjacent `ldloca`/`initobj` pair; branches into its second
instruction reject. General uninitialized managed-pointer provenance remains a gap.

The existing runtime initialization instruction supplies zero/default values after
owner substitution, including structural tuples and null references. No new runtime
instruction, Raven syntax, target mapping or Runtime Contract configuration is needed.
This uses ECMA-335 III `initobj` and II.23.2 VAR/TypeSpec encoding; no #Nex record is added.
The .NET target is unchanged. Direct nominal/primitive initobj operands, GENERICINST,
method-generic operands and general open structural TypeSpecs remain unported. The
writer still rejects unsupported operands explicitly. Full-core qualification and
making extended CLI the default remain pending.

Raven sample: `samples/metadata-forwarding/generic-initialization/Library.rvn` in neoCLR.
Both class and struct generic reset methods execute with Int32, tuple and String type
arguments in both engines using runtime-authored closed call sites. These are not yet
Raven-generated constructed-call-site tests. The authored image also runs on .NET for
Int32/String default behavior; malformed VAR scope rejects in the runtime loader.

## Constructed generic fields (development, 2026-11-21)

Extended CLI now preserves local constructed nominal signatures with standard
GENERICINST (15, CLASS/VALUETYPE, TypeDefOrRef, count, arguments). A field reference
uses a standard MemberRef with a TypeSpec parent and FIELD (06) signature expressed
in the definition's formal type parameters. This matches ECMA-335 II.22.25 and II.23.2;
no #Nex record is added. Runtime lowering substitutes the constructed owner's arguments
and reuses existing typed field read, write and address operations. Object/ValueType
ancestry, structural tuple values and Raven semantics remain unchanged.

Both metadata readers validate local definition identity, category, arity and the
field's declaration/signature. The runtime additionally checks owner parameter scope
at instruction use, exact receivers, pointer requirements and field-versus-method token
use. The C# snapshot retains TypeSpec and MemberRef tokens/blobs, preserving exact PE
bytes. `MemberReference.GetSignature()` exposes the original FIELD blob;
`ResolveMethod()` intentionally does not resolve field references. No new public API
is needed for `GenericTypeInstance` or `ConstructedFieldReference` authoring.

`InitializeObject` authoring now accepts exact managed field references as well as
locals, retaining local/output definite-assignment tracking and rejecting mismatched
storage types. This removes an authoring restriction; both engines already support
the operation. The ordinary .NET writer benefits from the same validation correction.
Unmanaged pointers remain outside this authoring contract.

The Raven sample in neoCLR, `samples/metadata-forwarding/generic-fields/Library.rvn`,
contains generic class/struct constructors, getters, replacements, defaults and a
concrete Identity<int> field reader. Runtime hosts execute the actual extended images
with Int32 and structural-tuple arguments in both engines. Authored field-address
initialization also runs on both engines and .NET. No Raven compiler source, Runtime
Contract configuration or target-mapping changes are required.

Imported generic definitions/fields, constructed method/constructor MemberRefs,
method generics, constraints, generic inheritance/interfaces and memory views remain
unqualified. A fresh Raven constructed-call probe reaches the explicit `new.constructed`
writer rejection. This slice does not qualify complete Raven-generated
constructed call sites or full core; the extended selector remains temporary.

Nested constructed field storage (a field whose declared type is itself GENERICINST)
remains unqualified; this slice covers scalar/formal fields on constructed owners.

## Constructed generic calls (development, 2026-11-21)

Extended CLI now emits standard newobj/call/callvirt with TypeSpec-owned MemberRefs
for nongeneric methods and constructors on local constructed generic classes/structs.
Member signatures retain formal owner VARs. Both readers match the local declaration
before substituting the TypeSpec's arguments; runtime admission checks the caller's
VAR scope and opcode/receiver contract. The runtime reference keeps the exact method
definition identity, so overloads such as Pick(T) and Pick(int) remain distinct when
T is Int32. This follows ECMA-335 II.22.25 and II.23.2 without a #Nex extension.

Raven's existing constructed-call operations now map directly to those CLI opcodes.
The sample `samples/metadata-forwarding/generic-calls/Consumer.rvn` in neoCLR constructs
classes/structs, calls static and virtual methods, forwards through an open generic
owner, and round-trips a structural tuple through a constructed class. The call sites
inside that code are emitted by Raven; the runtime test host only supplies/projects
the tuple argument/result. Both engines execute those actual extended images.
No Raven compiler source, Runtime Contract configuration or source semantics change.

The overload case exposed a native specialization gap. Distinct direct static methods
that collapse to the same closed signature now receive distinct private native names;
exact definition references follow the rename, and source identities remain in the
specialization report. The ordinary verifier's declaration uniqueness rule is retained.
Virtual/interface/constructor overload collisions are not newly qualified here.

The authored extended image also executes on .NET, including overload selection and
null callvirt behavior. neoCLR retains its existing terminal NullReference fault;
this does not introduce exceptions. Raven's nullable-reference check rejects the
source-level null-call example, so that runtime control is authored directly in IL.
Malformed member signatures, caller scope and constructor targets reject.

The snapshot preserves original TypeSpec/MemberRef blobs and exact image bytes.
`ConstructedMethodReference`, `NewObject`, `Call` and `CallVirtual` use their existing
contracts; `MemberReference.ResolveMethod` still excludes constructed snapshot parents.
Imported generic owners/members, method-generic MethodSpec, generic inheritance,
constraints, nested constructed field storage and memory views remain unqualified.
Full-core completion and changing the default format remain pending.

A bare MethodDef operand cannot supply a generic owner's instantiation: the CLR control
rejects it with InvalidProgramException, and runtime admission now rejects it explicitly.
Nongeneric MethodDef operands retain their exact definition identity. Generic calls use
TypeSpec-owned MemberRefs even when forwarding inside the same generic owner.

## Nominal default initialization (development, 2026-11-21)

Extended CLI persists `InitializeObject`/`LoadDefault` for local nominal types using
standard `initobj` with TypeDef tokens. Imported nominal operands use TypeRef tokens;
type parameters and structural/constructed operands retain TypeSpecs. Runtime admission
requires an exact managed-reference element type and rejects nil/module tokens, wrong
operand families, mismatched locals and uninstantiated generic definitions. Fresh local
address-taking still requires the checked adjacent address/initialization pair.
No runtime opcode or Raven language semantics change. Object/ValueType ancestry remains.

The retained Raven sample uses `default(Cell)` for fresh and previously nonzero struct
locals. Authored controls also reset live local class and Object references to null.
All six entries run in interpreter and native ARM64, and the authored image agrees with
.NET. Core Object operands reuse the existing scoped TypeRef rather than creating a
second row inconsistent with short-form OBJECT signatures. Snapshot round-trips preserve
exact image bytes. See [validation](validation/cli-nominal-initialization-20261121/README.md).

Imported value operands retain the existing resolved ordinary-struct/Character storage
admission; imported enum/other primitive storage remains a gap. This slice qualifies
TypeRef initialization with core Object, not a new imported-storage matrix. Unbound
primitive signature operands without a nominal token remain unsupported. `ldtoken`
operand admission is unchanged. Imported generics, MethodSpec, memory views and full
class-library qualification remain open; the extended format is not yet the default.

## Memory-view declaration reader profile (development, 2026-11-21)

Extended CLI now retains the existing opaque memory-view marker in required #Nex
feature 0x200 records, keyed by ordinary TypeDef tokens. Canonical one-parameter
fieldless System Slice/ReadOnlySlice/Memory/ReadOnlyMemory declarations retain
GenericParam rows and ValueType ancestry. Generic property/index signatures now
validate against their owner's VAR scope, with standard Property/MethodSemantics
rows and constructed calls. Runtime representation and borrowing rules do not change.

Raven source remains 5cadb9164; no compiler source, Runtime Contract configuration
or ordinary .NET emission change is needed. The existing source-core emitter's
SetMemoryView contract now persists. A full 263-source class-library build advances
past ReadOnlySlice<T> and stops at the function-valued FunctionEqualityComparer<T>.equal
field. Complete core/view-body/import qualification and the default-format change
remain pending. Generic imports, MethodSpec, readonly/function-valued field storage
and broader native memory-view element types remain gaps.

The retained Raven GenericProperties.rvn sample runs getter, indexer and static
property consumers in both engines. Four authored byte-view entries also execute in
both engines; interpreter checks confirm opaque persistent defaults and borrowed-field
rejection. This does not establish Raven memory-view consumer qualification: source-core
and imported generic prerequisites are still incomplete. A minimal source-core probe
lacks required primitive/unit declarations and is not retained as a passing sample.
Native Int32-view rejection is preserved; native storage remains byte-view-only.
See neoCLR docs/validation/cli-memory-view-declarations-20261121 for full evidence and
its docs/design/extended-cli-v1.md for encoding, .NET comparison and limitations.

## Callable field persistence (development, 2026-11-21)

Extended CLI now admits existing structural callable expressions in instance fields,
including declaring-type VARs. Standard Field/MemberRef tokens and field/callvirt IL
remain authoritative. Function TypeSpecs/Invoke MemberRefs preserve owner placeholders;
use-site validation checks the actual caller scope before execution. No new #Nex bit,
Raven syntax, compiler source or Runtime Contract configuration is needed.

Raven source 5cadb9164 with the updated metadata DLL compiles the retained
samples/metadata-forwarding/callable-fields/Consumer.rvn. Its generic callback box
initializes, replaces, returns and invokes stored static callbacks in both engines.
Authored generic class/struct controls also pass both engines and agree with the same
graph's ordinary .NET output. Invalid field scope/convention and out-of-scope Invoke
operands reject. Callable initialization/lifetime rules are unchanged.

The unchanged 263-source full-core project advances past the comparer callback fields
to System.Time.Instant.StoredTicks (Int64 field storage). Full class-library admission,
view bodies/imports, MethodSpec and default-format qualification remain pending.
Readonly fields, captured/instance binding and generic method binding remain gaps.
See neoCLR docs/validation/cli-callable-fields-20261121 and docs/design/extended-cli-v1.md.

## Imported generic signature profile (2026-11-26)

Top-level assembly-scoped generic class/struct references now use ordinary
GENERICINST signatures whose TypeDefOrRefEncoded target is a TypeRef. Metadata names
retain the arity suffix; existing scoped executable types retain their ordered
arguments. Both readers validate category and arity, and runtime loading requires
the exact provider declaration. No new extension flag is needed.

[Qualification](validation/cli-imported-generics-20261126/README.md) covers authored
and Raven reference forwarding in both engines. Imported constructed member calls,
fields and nested imports remain outside this bounded qualification.
