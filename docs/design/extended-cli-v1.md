# Extended CLI v1: structural signatures and namespace functions

Development encoding, 2026-11-14. This is the first executable extension profile of
[the CLI-authoritative migration](cli-authoritative-metadata.md), not a new type
system or a replacement for every existing producer profile.

The author clarified that `NeoCLR.Metadata.Experimental` is intended to become
`NeoCLR.Metadata`: the supported Cecil-like C# reader/writer API, with inspection and
editing views, consumed by Raven and a reference for a future neoCLR-hosted library.
The current package name remains during this bounded migration. Persistence should
adapt to the existing semantic API wherever it already expresses the right concepts.

## Container and authority

```mermaid
flowchart TB
    API["Cecil-like metadata API<br/>Assembly / module / function / signature views"] --> W["Extended CLI writer"]
    W --> PE["PE32 + CLI header"]
    PE --> ROOT["BSJB metadata root<br/>version string: neoCLR.CLI.1"]
    ROOT --> TABLES["#~ tables<br/>ordinary declarations and references"]
    ROOT --> STR["#Strings / #GUID / #US<br/>ordinary heaps"]
    ROOT --> BLOB["#Blob<br/>ordinary and extended signatures"]
    ROOT --> EXT["#Nex<br/>version + required features<br/>namespace relationships"]
    TABLES --> IL["MethodDef RVA → real IL body"]
    TABLES --> BLOB
    EXT --> TABLES
    ROOT --> READ["C# declaration reader / Rust execution reader"]
    READ --> API
```

The PE CLI header points to one authoritative metadata root. Ordinary columns,
heap indexes, row tokens and method-body RVAs retain ECMA-335 layout. The writer
relocates that root and clears the old root bytes; it does not embed a second #Neo
JSON/CBOR assembly or a throwing reference projection. IL instruction meanings are
unchanged. This profile uses argument loads, Int32 constants, static calls, structural
`ldtoken`, `pop` and returns; no tuple operation opcode is introduced. A host supplies a tuple value,
and the exported functions forward that same typed value across the assembly boundary.

Both the `neoCLR.CLI.1` root marker and `#Nex` are required. Unknown marker versions,
streams or required feature sets fail. Ordinary CLI never enables these codes by
heuristic. Removing either recognition component fails, and structural codes without
extension recognition fail. This is format recognition, not tamper authentication;
a deliberate rewrite removing semantics is not detectable cryptographically.

## Assigned encodings

All fixed integers are little-endian. `CompressedUInt` uses the ordinary CLI unsigned
compressed integer encoding; nonminimal encodings fail. These assignments belong to
neoCLR v1 only, not to ECMA or an unmodified CLR.

| Location | neoCLR v1 assignment | Meaning |
| --- | --- | --- |
| Metadata root version | `neoCLR.CLI.1`, NUL-terminated, padded to 4 bytes | Extended CLI recognition |
| Stream | `#Nex` | Required extension version/features and function namespace relationships |
| Standard table | Param (`0x08`) | Parameter names and source positions; ordinary MethodDef.ParamList ownership |
| Standard table | StandAloneSig (`0x11`) | LOCAL_SIG blob referenced by a fat method header |
| Standard table | TypeSpec (`0x1B`), one #Blob index per row | Token-addressable structural expression |
| Standard IL | `ldtoken` (`0xD0`) with TypeSpec token | Existing runtime type handle |
| Standard signature type code | `0x1D` (`SZARRAY`) followed by element type | Zero-based vector, recursively including jagged arrays |
| Signature type code | `0x50` | Structural tuple expression |
| Signature type code | `0x51` | Structural union expression |
| Signature type code | `0x52` | Structural intersection expression |
| Signature type code | `0x53` | Structural managed callable expression |
| MemberRefParent coded-index tag | `5` | AssemblyRef-scoped global function import; `(AssemblyRef RID << 3) \| 5` |
| #Nex feature bit | `0x1` | Namespace function relationships and AssemblyRef global imports |
| #Nex feature bit | `0x2` | Structural tuple signatures |
| #Nex feature bit | `0x4` | Structural union signatures |
| #Nex feature bit | `0x8` | Structural intersections and bounded empty interface declarations |
| Signature extension | `0x54` | Owner-bound Self in interface contract signatures; not a standalone TypeSpec |
| #Nex feature bit | `0x200` | Explicit opaque memory-view bindings |
| #Nex feature bit | `0x100` | Explicit primitive storage and owner/reference bindings |
| #Nex feature bit | `0x80` | Module literal constants and FieldDef namespace relationships |
| #Nex feature bit | `0x40` | Bodyless interface methods and owner-bound Self signatures |
| #Nex feature bit | `0x20` | Structural function signatures |
| #Nex feature bit | `0x10` | Explicit logical declaration-module manifest |

`#Nex` v1.0 has this exact layout, with no trailing bytes:

```text
magic              byte[4] = "NXMD"
major              UInt16  = 1
minor              UInt16  = 0
requiredFeatures   UInt32  = 3 | used extension bits (known mask 0x3FF)
relationshipCount  UInt32  (0..8192)
relationships[relationshipCount]:
    functionToken  UInt32  (non-nil MethodDef or MemberRef token)
    namespace      UInt32  (#Strings byte offset)
if requiredFeatures & 0x10:
    moduleCount    UInt32  (0..4096)
    modules[moduleCount]:
        name       UInt32  (#Strings byte offset, zero means global)
if requiredFeatures & 0x100:
    bindingCount   UInt32  (1..11)
    bindings[bindingCount]:
        typeToken  UInt32  (local TypeDef, RID >= 2)
        kind       UInt8   (2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0x18, 0x19, 0x80 or 0x81)
        flags      UInt8   (0 = executable owner, 1 = memberless reference)
        reserved   UInt16  (zero)
if requiredFeatures & 0x200:
    viewCount      UInt32  (1..4)
    views[viewCount]:
        typeToken  UInt32  (local TypeDef, RID >= 2)
        kind       UInt8   (0 = Slice, 1 = ReadOnlySlice, 2 = Memory, 3 = ReadOnlyMemory)
        flags      UInt8   (zero)
        reserved   UInt16  (zero)
```

Every relationship has a unique function token and a nonempty valid namespace.
An absent relationship means the global namespace. It may only target an ownerless
definition or an AssemblyRef-scoped global import. It cannot relabel a type member.
Namespace names follow the existing dotted-name validation; they do not create a
synthetic TypeDef or participate in overload identity independently of qualification.
These are additional rows keyed to ordinary metadata, not duplicate function bodies
or signatures. The optional explicit logical-module manifest preserves empty
declarations; see the module-manifest slice below.

A tuple expression in a method signature is:

```text
0x50
CompressedUInt elementCount       (1..256)
repeat elementCount times:
    CompressedUInt nameByteCount  (0..1024; zero = unnamed)
    byte[nameByteCount] name      (strict UTF-8)
    Type                          (recursive signature expression)
```

The writer/reader contract admits Int32 (`0x08`), Boolean (`0x02`), tuples, scalar
unions, and result-only
uninhabited CLI void (`0x01`). Nested tuples are supported to the existing depth
limit of 32. Names use the existing tuple validation: no NUL, no empty explicit name,
and unique effective names. Ordered types determine identity; names are descriptive
per use site. A one-element tuple stays a tuple. There is no Tuple TypeDef, generic
ValueTuple carrier, Object conversion or new boxing behavior. Inline UTF-8 names
avoid dependence on a writer's deferred #Strings heap layout within signature blobs.

A scalar union expression uses `0x51`, a compressed constituent count (2..256),
and that many recursive type expressions. Feature bit `0x4` is required. This
bounded producer profile admits Int32 and Boolean alternatives. Existing set
identity applies: ordering is insignificant, nested unions flatten, duplicates
collapse (including a singleton result). No nominal carrier, discriminator enum or
boxing contract is added. Tuple alternatives remain outside existing union semantics.
The C# producer normalizes through the existing composition API before emission.

An intersection expression uses `0x52`, a compressed constituent count (2..256),
and recursive type expressions. Feature bit `0x8` is required. The C# profile admits
local empty nongeneric interfaces as constituents, encoded with ordinary CLASS
(`0x12`) followed by a TypeDefOrRef coded index. Reordered/nested intersections
normalize using existing set identity, including duplicate/singleton collapse.

The interfaces use ordinary TypeDef rows: Interface + Abstract and optional Public
(`0xA0`/`0xA1`), nil Extends, no fields or methods. They retain nominal identity;
the intersection does not gain a TypeDef. Interface inheritance, members, external
interface TypeRefs and implementation declarations remain outside this writer.
An existing native host supplies a concrete implementing object for execution tests.
No Object/ValueType ancestry or existing interface representation rule changes.

**Signature expression versus TypeSpec row:** these structural shapes belong to the
signature grammar. A method/field signature can contain an expression inline. When
an instruction or metadata relationship needs a token for a constructed/structural
type, a TypeSpec row points to its signature blob. Both encodings must reconstruct
the same runtime identity and existing TypeInfo/introspection view. There are no
synthetic tuple/union/intersection carrier TypeDefs. This is the author-confirmed
persistence direction, not a change to their type-system semantics.

The TypeSpec slice now supports table `0x1B` for tuple, union and intersection
expressions. Each row contains one ordinary #Blob index. The blob starts with the
type expression, without a method calling-convention header. Root expressions must
be structural; normalizing duplicates can recover an existing constituent identity.
Repeated identical blobs share a row; tuple names remain per-use metadata and are
not dropped merely because the type identities compare equal. Every row is decoded
and validated, including unused rows. Limits remain 4096 rows, depth 32 and the
existing signature/16 MiB image budgets. Duplicate blob rows fail admission.

`ldtoken 0x1Brrrrrr` resolves the row to the same existing runtime Type and emits
`LoadTypeToken(Type)` internally. The resulting RuntimeTypeHandle uses existing
runtime semantics. Nil, other-table or out-of-range operands fail this bounded
execution profile. TypeSpec references inside CLASS/VALUETYPE, bases, cyclic token
indirections, and other token-bearing instructions remain unsupported. No new
signature code or required-feature bit is needed for the ordinary table/instruction;
the existing structural grammar still requires its feature bits. Earlier readers
reject the previously unsupported table or instruction.

`ModuleDefinition.TypeSpecifications` and `GetTypeSpecification(token)` expose
immutable token/signature views in C#. Existing authored `LoadTypeToken` emits rows
on demand. The declaration reader checks rows/signatures, not executable token
operands; Rust admission checks instructions before execution. Field/local/generic
writer support remains pending. Arrays should use ordinary CLI SZARRAY/ARRAY
signature expressions; nominal array views remain a separate concern.

## Cross-assembly function mapping

```mermaid
flowchart LR
    subgraph Consumer["TupleConsumer.dll"]
        CALL["IL call 0x0A000001"] --> MR["MemberRef #1<br/>Name: Echo<br/>Signature: tuple → tuple"]
        MR --> AR["Parent tag 5<br/>AssemblyRef #1: TupleLibrary 1.0.0.0"]
        NS1["#Nex<br/>MemberRef #1 → Example.Values"] --> MR
    end
    subgraph Library["TupleLibrary.dll"]
        MD["MethodDef #1<br/>Name: Echo<br/>Signature: tuple → tuple"] --> BODY["ldarg.0; ret"]
        MOD["TypeDef &lt;Module&gt;<br/>global method ownership"] --> MD
        NS2["#Nex<br/>MethodDef #1 → Example.Values"] --> MD
    end
    AR -->|"exact assembly identity"| MD
    MR -->|"namespace + name + full signature"| MD
```

Module-level functions are ordinary global MethodDefs under `<Module>`. Namespaced
functions use the same ownership plus the #Nex namespace relationship. Overload
selection uses ordered parameter types; a reference's result type must also agree
with the selected definition. Returns do not create an extra overload dimension.

Source `import`/`using` lookup and aliases are not persisted. Their resolved calls
become scoped MemberRefs. No dependency is implicitly loaded. Assembly name, exact
version, neutral culture and public-key token must match the supplied dependency.
Re-exports, type forwarding, multiple physical modules and version unification remain
outside the profile. A namespace is not a physical CLI Module.

Rust lowering retains the symbolic scope, namespace and expected result in
`FunctionRef.import: Option<FunctionImport>`, alongside the existing name and
parameter signature. Existing unscoped calls retain `None`. Linked resolution checks
scope, result and access before native relocation resolves the call to a definition
identity. Native transport retains that import contract. Existing load-set rejection
of duplicate global signatures remains unchanged; two assemblies defining an equal
qualified signature are rejected rather than silently selecting one.

## Reader/writer APIs and migration

- `AssemblyBuilder.WriteExtendedCliAssembly()` emits the bounded profile from the
  existing authored graph; `AssemblyDefinition.WriteExtendedCliAssembly()` exposes
  the same operation through the canonical definition view.
- `AssemblyDefinition.ReadExtendedCliAssembly()` reads declarations without executing
  code. Existing `ReadAssembly` and `ReadNativeAssembly` dispatch recognized extended
  images to it. `Write()` on a loaded snapshot preserves its original bytes.
- Existing `MethodDefinition.Namespace`, `SignatureType.Tuple`, tuple element names,
  and `ImportExperimentalTupleReference` retain their behavior. No Raven syntax,
  binding rule, Runtime Contract setting or tuple value semantics change.
- `MemberReference.Namespace` exposes imported namespace ownership. `ParentToken`
  exposes the scoped AssemblyRef token. `ResolveMethod` checks the complete signature
  and public access through an explicit exact-identity resolver.
- Legacy writer defaults remain. Imported extended dependencies require extended
  output; legacy output rejects that combination rather than emitting incompatible
  old runtime names. Existing legacy dependencies and emission are unaffected.
- Rust host source literals must initialize the new optional import field. New
  native envelopes carrying it require matching readers. There is no blanket
  conversion of existing runtime libraries to this bounded format.

The C# reader is a declaration reader, not an IL verifier. The Rust reader checks
instruction framing and typed stacks; linked runtime verification additionally
checks dependencies and access. Unsupported producer metadata fails instead of being
dropped: types other than empty interfaces, constants, attributes, parameter defaults/modes/attributes,
generics and other instructions remain outside the C# writer profile. Typed locals
and direct loads/stores are admitted as described below.

## Comparison and tradeoffs

Baseline: ECMA-335 II.22 defines ordinary tables and ownership, II.24 defines metadata
streams and coded indexes, and II.23 defines signature grammar. The ordinary nominal
slice's primary-source review is reused. The [.NET 10 runtime header](https://github.com/dotnet/runtime/blob/v10.0.0/src/coreclr/inc/corhdr.h)
was checked on 2026-11-14 for ordinary tokens/CLI framing. The ECMA PDF fetch timed out
in this session; no new ECMA allocation is claimed by these neoCLR assignments.

Using global MethodDefs preserves the existing ownerless model. Using a reserved
MemberRefParent tag avoids a fake declaring type or name-mangled namespace on disk.
The cost is an extension-aware reader: standard .NET metadata tools may inspect the
ordinary rows but cannot interpret these new signatures/parents as ordinary CLR
programs. The fixture executes on neoCLR, not an unmodified CLR.

A signature extension preserves structural shape directly; encoding a nominal
carrier would lose the established distinction. A separate relationship stream keeps
ordinary table layouts intact while reserving room for later versioned records.
Custom flags and table slots remain available where a concrete later feature needs
them; v1 does not assign speculative nullability flags.
No allocation or performance improvement is claimed.

## Next structural mappings

| Concept | Intended placement | Status |
| --- | --- | --- |
| Structural tuple | Recursive signature expression, optional per-element names | This slice |
| Structural union | `0x51` recursive signature expression, existing normalization | Int32/Boolean slice implemented |
| Structural intersection | `0x52` recursive expression; ordinary CLASS tokens for nominal constituents | Empty local interface slice implemented |
| Structural function | `0x53` plus bounded default method-signature shape | Signatures, locals, forwarding and TypeSpec implemented |
| Nominal union cases | Relationships keyed to ordinary nominal definitions | Planned, distinct from structural union signatures |
| Closed hierarchy | Relationships keyed to ordinary nominal definitions | Planned |
| Reference nullability | Applicable signature node | Planned; no optional-value redesign |
| Array signatures | Ordinary SZARRAY encoding | Vectors/jagged arrays implemented; ARRAY shapes and views/type-system review deferred |

[Fixture and commands](../../tests/fixtures/cli-authoritative/README.md) and
[validation](../validation/extended-cli-v1-20261114/README.md) distinguish executed
coverage from this future mapping.

[Scalar-union validation](../validation/extended-cli-union-20261114/README.md) covers
C# composition imports and both payload alternatives across assemblies in both engines.

[Intersection validation](../validation/extended-cli-intersection-20261114/README.md)
checks interface rows, normalization and concrete reference identity in both engines.

## TypeSpec research and Raven validation (2026-11-14)

ECMA-335 II.22.39/II.23.2.14 describe the TypeSpec table/blob, and III.4.17 describes
`ldtoken` returning RuntimeTypeHandle for type tokens. The
[ECMA sixth edition](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
and the [.NET signature provider contract](https://learn.microsoft.com/dotnet/api/system.reflection.metadata.isignaturetypeprovider-2.gettypefromspecification)
support the separation between row token, decoded expression and runtime identity.
neoCLR adds structural expression codes; it retains the standard table and token
layout. An unmodified CLR cannot interpret these extended blobs.

[TypeSpec validation](../validation/extended-cli-typespec-20261114/README.md) includes
C# inspection, malformed metadata and interpreter/native execution. Raven unified
main builds against this API and its structural-values sample passes both engines.
A Raven source caller resolves an extended tuple library but is rejected by the
legacy output writer (NEOMETA003). Migrating Raven's writer selection/admission is
still required; this is not end-to-end Raven extended-CLI qualification. The Raven
porting branch is deliberately untouched.

## Raven output selection and Param rows (2026-11-14)

Raven unified main now exposes `NeoClrEmitOptions.OutputFormat = ExtendedCli` via
its constructor and direct `rvnc neoclr --extended-cli` source compilation. Native
output stays the default. This selects persistence after the same semantic binding
and portable body emission; unsupported metadata is diagnosed without fallback.
No Runtime Contract, .NET target, object hierarchy or porting-branch change occurs.

Parameter names use standard Param rows (ECMA-335 II.22.33): UInt16 flags = 0,
UInt16 sequence (1..parameter count), and a #Strings index. MethodDef.ParamList
owns consecutive ranges. Rows are ordered by increasing sequence; sparse names are
allowed. Return rows (sequence 0), parameter modes, defaults and attributes remain
outside this profile. Empty names retain tokens but project no descriptive name.
All rows must have exactly one method owner. The runtime retains parameter names
and source Param tokens; the C# reader projects the existing ParameterNames API.
No new #Nex flag or private Param table layout is introduced. Older readers reject
the previously unsupported table.

[Raven-produced tuple and union forwarding samples](../../samples/metadata-forwarding/README.md)
now execute across an extended dependency in both engines, with parameter names
preserved. The samples are global functions calling namespaced imported functions.
At that checkpoint, Raven explicit namespace/module manifests were rejected; the
subsequent logical-module slice below preserves them. General applications (including the previous tuple-
construction probe), project format selection, nullable annotations and broader
instructions remain unqualified. The earlier blanket writer-selection gap is closed
for this opt-in bounded path; its historical receipts retain the observed failures.
See [qualification](../validation/raven-extended-cli-20261114/README.md).

## Vector arrays (2026-11-14)

The extended profile now admits `SZARRAY` (`0x1D`) followed by the recursively
encoded element type, both inline and in TypeSpec blobs. `int[]` is `1D 08`;
`int[][]` is `1D 1D 08`. No new neoCLR signature code, nominal array TypeDef,
custom attribute or #Nex feature bit is assigned. TypeSpec tokens still identify
expressions; repeated identical blobs share a row. Element types must satisfy the
existing bounded profile and recursion limit; Void elements and truncated signatures
fail. General `ARRAY` (`0x14`) rank/size/lower-bound shapes and custom modifiers
remain unsupported, not reinterpreted as vectors. Admission is currently limited
to the explicitly recognized extended profile; this does not widen ordinary CLI
application loading or add array instructions to the writer.

This follows ECMA-335 II.23.2.12/II.23.2.14 and the .NET
[signature codes](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.signaturetypecode?view=net-10.0)
and [SZ-array type provider](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.iszarraytypeprovider-1.getszarraytype).
Keeping the ordinary encoding avoids a neoCLR-only array representation on disk;
arrays containing structural extension elements still need an extension-aware reader.
There is no runtime array-view, covariance, hierarchy or allocation-policy change.

The C# API keeps `SignatureType.ArrayOf` / `ArrayElement`; Rust keeps `Type::ArrayRef`.
Tests cover vectors, jagged signatures, arrays of named tuples, TypeSpec identity,
malformed elements and original-reference mutation across calls in both engines.
Raven main emits the `int[]` forwarding sample without compiler changes when built
against the matching metadata API. Its initial callable-import profile rejected `int[][]`
with NEOMETA001. The subsequent [jagged-import slice](../validation/raven-jagged-imports-20261114/README.md)
closes that compiler gap using recursive vector checks, without changing encoding.
The existing tuple factory also excludes array-valued tuple elements; this slice
qualifies arrays of tuples without broadening that factory contract.
See [validation](../validation/extended-cli-arrays-20261114/README.md).

## Explicit logical-module manifests (2026-11-14)

The `0x10` required feature bit appends the name list above after namespace
relationships. Names reuse #Strings and existing module-name validation; names must
be unique, and every locally owned type/function namespace must be present. Imported
function namespaces do not create local module owners. Empty strings denote the
global module; explicit empty declarations survive. No parent names are synthesized.
The writer emits names in ordinal order; readers do not assign identity by list
position. There are no extra declaration tokens or duplicate definitions. Trailing
bytes, missing/oversized counts, invalid names/indexes, duplicates and missing local
owners fail. With no feature bit, the exact earlier layout and inferred projection
behavior remain. Old readers reject the new required bit instead of losing semantics.

This preserves the existing logical-module API and runtime manifest independently
of the physical CLI Module table, which still has exactly one image row. ECMA-335
II.22.30 describes that physical table; .NET's [Module contract](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.module?view=net-10.0)
also distinguishes a physical module from namespaces that it contains. Reusing
Module/ModuleRef rows for logical containers would change their scope/loading
meaning, so the existing versioned extension stream carries this neoCLR concept.
The cost remains an extension-aware reader; no CLR compatibility is claimed.

`DefineModule`, `GetModules` and `DeclarationModuleDefinition.IsProjection` retain
their existing meanings. C# and Rust readers preserve the same explicit module
manifest as native metadata. Raven's unchanged source emitter already supplies
these declarations; the revised writer now admits them. Namespaced Raven tuple
forwarding and an empty sibling declaration are verified without a language,
visibility, hierarchy or import-semantics change. General bodies, constants and
full source-library output remain gaps. See
[validation](../validation/extended-cli-modules-20261114/README.md).

## Typed local signatures (2026-11-14)

Extended output now uses ordinary StandAloneSig rows (table 0x11) for locals. Each
local blob is `LOCAL_SIG (0x07), CompressedUInt count, Type[count]`; the element
grammar is the same bounded scalar/structural/vector grammar as method signatures.
The fat method header's LocalVarSigTok references that row. `ldloc` (FE 0C) and
`stloc` (FE 0E) use ordinary UInt16 local indexes. No #Nex feature bit or neoCLR
local opcode is needed. Old C# extended declaration readers reject this newly
admitted table; the Rust runtime already understands these standard records.

The profile permits at most 256 locals per body and 4096 StandAloneSig rows. Void,
byref/pinned/modifier locals, unknown signatures, invalid header tokens and trailing
blob bytes fail admission. The C# reader validates declarations and preserves the
image, not instruction stack behavior or a newly exposed editable body view. The
runtime validates indexes, types and assignment before loads; the writer uses its
existing graph verifier for the same assignment rule. Loaded runtime functions
retain local types. Debug local names/PDB scopes remain separate work.

ECMA-335 II.22.36/II.23.2.6 define StandAloneSig/LocalVarSig; the .NET
[body encoder](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.methodbodystreamencoder.addmethodbody?view=net-10.0)
accepts that token independently of InitLocals. This writer retains its explicit
`MethodBodyAttributes.None` policy: Raven's admitted bodies store every local before
loading it, and unassigned loads are rejected, rather than introducing default
values for structural locals. InitLocals is a CLI flag, not a new neoCLR type rule.
This slice does not add address-taking, explicit initialization, branching, exception
regions, arithmetic or tuple construction to the extended writer.

The Raven sample stores a tuple result, replaces it through another imported call,
and returns it; a second function uses an Int32 local. Both execute unchanged in
the interpreter and native engine. [Validation](../validation/extended-cli-locals-20261114/README.md).


## Ordinary Int32 arithmetic (2026-11-14)

The writer maps existing add/subtract/multiply/negate graph operations onto ordinary
CIL bytes 0x58/0x59/0x5A/0x65. Both ordinary scalar and nominal/extended readers
lower them to existing runtime operations. Typed lowering requires Int32 operands;
binary operations consume two, unary negation one, and each produces one Int32.
Existing stack and return validation still applies. There is no new table,
signature element, private instruction or required #Nex bit.

This follows .NET's [unchecked addition](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.add)
and [two's-complement negation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.neg):
integer overflow wraps; negating the minimum integer retains that value.
Subtraction and multiplication use the same fixed-width wrapping runtime contract.
Checked operators remain distinct and rejected by this output profile. Division,
floating-point, Int64, native integers and pointer arithmetic remain gaps rather
than semantic divergences. In particular, this bounded typed reader does not
implement CLI's broader evaluation-stack normalization for Boolean/small integers.

The benefit is direct persistence of Raven's existing Int32 expressions, using
ordinary CLI instructions and unchanged Runtime Contract settings. The cost is
another explicitly bounded body capability: this is still not a general CIL writer.
Older runtime decoders reject these instructions; new public Rust Operation
variants require downstream exhaustive matches to be updated. The C# reader's
declaration-oriented contract and immutable byte preservation are unchanged.
[Both-engine qualification](../validation/extended-cli-arithmetic-20261114/README.md).


## Bitwise bodies (2026-11-14)

Existing graph and/or/xor/complement operations persist as ordinary CIL 0x5F,
0x60, 0x61 and 0x66. Int32 operations preserve all 32 bits; binary operands must
match. The typed reader also preserves Boolean and/or/xor as Boolean operations,
consistent with Raven's eager Boolean operators. Complement requires Int32.
The ordinary scalar reader admits the same four instructions for its Int32-only
signatures. No table, signature tag or required #Nex bit changes.

This follows .NET's [integer bitwise AND](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.and)
and [integer complement](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.not).
CLI represents Boolean evaluation values as int32; neoCLR retains its existing
Boolean runtime type and requires matching operands rather than introducing
implicit Boolean/integer interchange. This is a bounded typed adaptation, not a
new Raven semantic rule or general CLI stack normalization. It preserves source
Boolean results and needs no wrapper allocation. The cost is that other valid CLI
integer-normalization cases remain unsupported. No overflow or exception contract
is introduced by these operations.

Runtime decoding checks underflow, operand types, maxstack and return types. C#
declaration reading still preserves original bytes without verifying instruction
stacks. Existing graph validation checks typed writer input. Rust's public
Operation enum gains BitAnd/BitOr/BitXor/BitNot, requiring exhaustive-match updates.
Older runtime readers reject these opcodes. Shifts, wider integers and enum
operators remain gaps. [Raven source and both-engine evidence](../validation/extended-cli-bitwise-20261114/README.md).


Qualification exposed an existing native value-profile admission gap: Boolean
bitwise operations were rejected despite supported interpreter semantics and
native lowering. This slice admits matching Boolean operands in that verifier;
no lowering/ABI changes are needed. Truth tables exercise the actual native path.


## Signed Int32 shifts (2026-11-14)

Existing shift.left/shift.right graph operations persist as standard CIL shl
(0x62) and shr (0x63). Both scalar and typed readers lower to existing runtime
instructions. They pop an Int32 count followed by an Int32 value and push Int32.
The writer's graph validation and runtime stack/type/maxstack checks remain active.
No table, signature element, private instruction or required #Nex bit is added.

.NET's [shl](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.shl)
fills low bits with zero and discards high bits; [shr](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.shr)
propagates the sign bit. Their CLI descriptions leave counts at least as wide as
the value unspecified. neoCLR's existing engines mask Int32 counts with 31,
including negative counts. This is retained platform behavior, matching
[C# shift-count semantics](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/bitwise-and-shift-operators#shift-count-of-the-shift-operators),
not a claim that ECMA-335 mandates masking. No source or runtime semantic change
is needed. Native-output Raven artifacts built with the previous compiler and
extended artifacts built with the new writer produce identical results in both
engines, including counts 31, 32, 33, -1 and Int32.MinValue.

The benefit is preserving existing Raven expressions directly in standard CLI
bodies. The cost is continued explicit profile limits: unsigned right shift,
Int64/native-sized values and native-sized counts remain unsupported here, even
where other runtime formats support them. Older readers reject the newly admitted
opcodes. Public Rust Operation adds ShiftLeft/ShiftRight; exhaustive matches need
updating. C# APIs retain their signatures and declaration reading still preserves
body bytes without instruction validation.
[Qualification](../validation/extended-cli-shifts-20261114/README.md).


## Signed Int32 division and remainder (2026-11-14)

Existing divide/remainder graph operations persist as standard div (0x5B) and rem
(0x5D). Both scalar and typed readers consume two Int32 values, preserving
left/right order, and produce Int32. Typed stack validation, maxstack and return
checks remain in force. No table, signature extension or #Nex bit is added.

.NET [div](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.div)
truncates toward zero and faults for zero divisors or an unrepresentable quotient.
[rem](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.rem)
uses the dividend's sign; its documented minimum-value/-1 behavior has platform
qualifications. neoCLR's existing runtime consistently reports DivideByZero for
zero divisors and ArithmeticOverflow for both minimum/-1 operations. This slice
retains those outcomes in both engines. In particular, it does not promise the
zero remainder some CLR implementations return for minimum % -1. That existing
edge-case difference remains a compatibility consideration, not an improvement
introduced by metadata alignment. This slice does not revisit runtime semantics.

The benefit is faithful persistence of existing Raven expressions and terminal
faults. The cost is continuing bounded admission: unsigned/wider/floating operands,
checked arithmetic, comparisons and general control flow remain gaps. No recovery
or exception model is introduced. Rust Operation adds Divide/Remainder; exhaustive
matches need updating. C# APIs retain their signatures and declaration-only reader
contract; verification does not pre-execute division. Ordinary .NET output retains
its host CLR behavior. [Native/extended Raven comparison](../validation/extended-cli-division-20261114/README.md).


## Bounded comparisons (2026-11-14)

Existing equal/less/greater operations persist as ceq (FE 01), clt (FE 04) and
cgt (FE 02). The typed reader admits matching Int32 operands for all three and
matching Boolean operands for equality. It preserves the existing Boolean runtime
result, including Boolean local storage and Boolean call/return signatures. Mixed
operands, Boolean ordering and unsigned/unordered comparisons reject. No table,
signature extension or required #Nex bit is introduced.

.NET [ceq](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ceq),
[clt](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.clt)
and [cgt](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.cgt)
push Int32 0/1. neoCLR's comparison operations produce Boolean. The ordinary
Int32-only CLI loader therefore lowers each comparison into the existing Boolean
comparison followed by a small internal branch selecting Int32 0 or 1. This
preserves other stack values and arithmetic consumption without changing public
Boolean/integer conversion rules. These are generated runtime instructions, not
newly admitted CIL branches; input branch validation remains outside the profile.
Typed nominal/extended loading still uses strict Boolean results and does not yet
normalize comparisons into arbitrary Int32 consumers. That is a temporary CLI
coverage gap, not a new metadata semantic rule.

The benefit is persisting Raven's existing typed comparisons using standard bytes.
The cost is two bounded result adaptations until general CLI evaluation-stack
normalization is implemented. Boolean literals, logical negation, <=/>=/!= lowering,
wider/floating/reference comparisons and general branches remain unqualified.
Existing source/native/.NET behavior is unchanged. C# declaration reading still
preserves bytes without verifying instruction stacks. Rust Operation adds
Equal/Less/Greater; downstream exhaustive matches must be updated. Old runtimes
reject the new instructions. [Both-engine qualification](../validation/extended-cli-comparisons-20261114/README.md).


## Boolean evaluation-stack alignment — 2026-11-14

Boolean keeps its declared signature (`ELEMENT_TYPE_BOOLEAN`, `0x02`), storage,
boxing and introspection identity. Following ECMA-335 Partition III §1.1.1, loads
zero-extend its unsigned byte to Int32; stores truncate to the low byte. Thus 258
stored as Boolean loads as 2, and 256 loads as 0. Comparisons push Int32 0/1 and
conditional branches test zero/nonzero. Bitwise operations operate on integer
stack values; logical negation remains Raven's comparison-based lowering.

This supersedes the Boolean-specific stack adaptation and restrictions recorded
in the earlier arithmetic, bitwise and comparison slices above. The interpreter,
Rust verifier, C# body verifier and native scalar/value paths (including inlining)
share this contract. The scalar CLI comparison branch adapter is removed.
`ldc.bool`/`OpCode.Ldc_Bool` remain authoring compatibility shorthands for Int32
0/1; extended output writes ordinary `ldc.i4.0/1`. No new opcode, table or #Nex bit.

Raven's source typing, operators, signatures, Runtime Contract configuration and
native output default remain unchanged. This is a breaking correction for raw IL
and host code that depended on a distinct Boolean evaluation category. Host Rust
`Value::Boolean(bool)` remains canonical storage; `Value::BooleanBits(u8)` retains
noncanonical bytes. Exhaustive host matches must handle the new variant. Boolean
boxing/erasure preserve identity; this does not make a boxed Int32 a Boolean.
Explicit native Bool8/Bool32 marshaling continues to normalize truth at the ABI.

The benefit is one CLI integer evaluation contract, including ordinary comparison
arithmetic, without private conversions. The cost is auditing storage boundaries
and host representations. Extended input branches, wider/unordered comparisons
and broader CLI method bodies remain profile gaps; this is not complete CLI support.

Primary references: [ECMA-335, Partition III §1.1.1 and comparison instructions](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf),
[.NET Boolean implementation](https://github.com/dotnet/runtime/blob/main/src/libraries/System.Private.CoreLib/src/System/Boolean.cs).
[Sample](../../samples/metadata-forwarding/Booleans.rvn) and
[qualification](../validation/cli-boolean-stack-20261114/README.md).


## Branch bodies — 2026-11-14

Extended CLI bodies now persist labels and unconditional/zero/nonzero branches as
standard `br` (`0x38`), `brfalse` (`0x39`) and `brtrue` (`0x3a`). Operands are signed
32-bit displacements from the end of the branch instruction. The decoder also
accepts their signed-byte short forms (`0x2b`–`0x2d`), resolves absolute byte offsets
and rejects destinations outside the method or inside an opcode/operand. No new
signature, table, metadata version or #Nex feature bit is needed. The writer uses
long forms for simple, stable fixups; the cost is three extra bytes per branch
compared with an eligible short form. `dup` also persists as standard `0x25`.

The nominal/extended reader uses bounded control-flow analysis instead of a linear
stack walk. Reachable predecessors must agree on stack height and exact evaluation
categories; definite local assignment intersects incoming paths and reaches a fixed
point through backedges. It rejects reachable fallthrough, bad returns, underflow,
maxstack overflow and uninitialized reads. Infinite closed loops need no return.
At most 1,048,576 stored stack/local slots and 1,048,576 units of analysis work
(including visited stack/local slots) are admitted per method, in addition to the
existing 64 KiB code limit. These are bounded-reader limits, not language semantics.

Execution lowering removes unreachable instructions and remaps byte targets to
runtime instruction indices, accounting for removed NOPs and generated initlocals
instructions. Decoder framing/branch targets and supported opcode/token/slot bounds
are checked even in unreachable bytes; stack typing concerns reachable flow.
Declaration snapshots preserve the complete original body bytes. This avoids
inventing stack states for dead blocks; executable instruction indices are not
original CIL byte offsets. Exception regions remain outside the admitted profile.

Raven binding, short-circuit evaluation, loop control, type identity and Runtime
Contract settings are unchanged. Both engines execute the existing runtime branch
instructions. This supersedes the previous extended-input branch gap. Direct
comparison branches (`beq`, `bge`, etc.), `switch`, `leave`, exception flow and
reference/native-integer conditions remain gaps in this bounded extended profile.
Conditions currently use the supported Int32 evaluation category, including
Boolean loads. The ordinary global scalar-only reader remains straight-line;
the nominal/extended path is the path expanded by this slice.

Primary references: [ECMA-335, Partition III branch instructions](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf),
[.NET br](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.br),
[.NET brtrue](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.brtrue).
[Sample](../../samples/metadata-forwarding/Branches.rvn) and
[qualification](../validation/cli-branches-20261114/README.md).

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
[validation](../validation/cli-comparison-branches-20261114/README.md).

The mapping follows ECMA-335 III.3 branch semantics; see Microsoft's
[bge documentation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.bge)
and [bne.un documentation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.bne_un).
For the admitted I4 operands, inverse signed comparisons are exact. This would
not generalize to NaN: wider operand admission must revisit unordered semantics.
Adjacent fusion saves an intermediate persisted comparison result; it does not
promise a native performance improvement. Keeping semantic IR unchanged avoids
new compiler/runtime contracts at the cost of expanding branches again at load.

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
[validation](../validation/cli-unsigned-branches-20261114/README.md).

This follows ECMA-335's I4 evaluation category and opcode-directed signedness;
see [.NET bge.un](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.bge_un?view=net-6.0).
For integers, the inverse of unsigned less-than is unsigned greater-or-equal.
The .un suffix also has unordered floating-point behavior in CLI; that requires
separate admission and NaN tests, not reinterpretation as integer semantics.
Reusing runtime comparisons avoids new execution contracts; expansion at load
means smaller persisted bodies are not a native-performance claim.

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
[validation](../validation/cli-floating-branches-20261114/README.md).
Reference comparisons, switch, EH and broader floating arithmetic/conversion body
admission remain gaps. This does not expand scalar-union alternatives or the
ordinary global-only importer. Binary64 internal F is existing runtime behavior;
NaN payload propagation is not a new execution guarantee (encoded bits are retained).

Author clarification: use the same CLI instructions and .NET semantics unless an
intentional, justified improvement is established. This slice closes admission gaps;
it introduces no semantic divergence. Primary references:
[.NET bge](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.bge?view=netcore-3.1),
[.NET bge.un](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.bge_un?view=net-6.0),
and ECMA-335 III.3. Float inverse predicates must account for unordered operands.
Reusing validation's operand categories avoids heuristic inference from method
signatures, which would fail in bodies mixing integer and float comparisons. The
internal map is cleared on every validation and reused only by the subsequent writer.

### Reference comparison branches (2026-11-14)

The extended/nominal body reader accepts beq/bne.un (short/long), ceq and conditional
brtrue/brfalse on admitted object references. Equality compares identity, not contents.
The existing runtime ReferenceEqual/ReferenceIsNull operations provide execution;
no new execution opcode, metadata signature or #Nex flag is needed. Object ordering
branches and mixed integer/reference operands reject. Managed pointers and structural
value unions are not treated as object references by this admission.

Standard ldnull is admitted for comparisons, null tests and dup/pop. Its untyped
null marker is consumed during lowering without allocating a runtime object.
General null flows are added in the subsequent slice below.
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
See [validation](../validation/cli-reference-branches-20261114/README.md).

This follows [ECMA-335 III.1.5 and Table III.4](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf):
object comparisons admit beq/bne.un/ceq, with cgt.un available for null testing.
Object identity must not depend on overloaded/value equality or heap ordering.
Literal-null folding avoids introducing a new runtime value/ABI contract in this
initial bounded slice; the subsequent slice below adds contextual materialization
and reference/null join typing. The general compiler candidate (built-in class/interface
reference equality) is deferred until separately qualified; array capability
admission does not silently enable it or change ordinary .NET defaults.

### General literal-null flows (2026-11-14)

Standard `ldnull` now participates in admitted reference local stores, method
arguments/receivers, returns and null/reference CFG joins. This follows ECMA-335
III.1.8.1.2.3 (null verification type assignable to reference types), III.3.45
(`ldnull`) and the CLI stack-merge rules. Null is not integer zero or the default
of a value type; invalid value-type consumers and incompatible joins still fail.
The normal Object/ValueType hierarchy and Raven's source semantics are unchanged.
No signature encoding, metadata table, #Nex feature or execution opcode changes.

The reader keeps a verifier-only null marker and emits existing local-address,
initialize-object and load operations for private typed null storage. At a typed
consumer it replaces the known-null operand with the destination's initialized
null. Private spill/reload slots preserve earlier arguments and live stack values.
The CFG fixed point merges null with a reference to that reference type. Each
incoming edge reconciles its values to the final join state; taken branches can
use an out-of-line adapter, and fallthrough adapters remain inline. Original
CIL bytes, declared locals and declaration snapshots stay unchanged. Execution
modules alone contain the extra locals. Generated locals are capped at 4096,
with existing work/state limits and a 1,048,576 lowered-instruction limit per body.

Alternatives considered: a new untyped execution-null opcode would broaden both
engine contracts; castclass would reuse an opcode but native array casts require
verified backing storage. Destination null initialization instead reuses the
existing engine contract and avoids object allocation. Costs include extra locals,
loads and edge adapters; no performance improvement is claimed. These are internal
lowering choices, not different CLI null semantics.

The C# extended writer recognizes the private address/init/load sequence produced
by `LoadDefault(reference)` and persists `ldnull`. It requires adjacent operations,
a matching reference signature and exactly those two uses of the local, so labels
or observable uses cannot lose initialization side effects. General address/initobj
body support is still outside this writer profile. `ReadExtendedCliAssembly` retains
an exact image snapshot. Native and ordinary CLI writing keep their existing paths.

Raven's portable local gate now unwraps nullable-reference annotations before
recognizing an array, using the existing default-off array capability and existing
nullable ABI projection. No new Runtime Contract switch, semantic-model rule,
source syntax, or .NET emission policy is introduced. Extended nullable signature
annotations remain unsupported and are rejected rather than discarded. The tested
sample uses nullable locals and explicit suppression at nonnullable boundaries;
suppression changes analysis, not the runtime reference. A direct null-valued Raven
conditional-expression arm also remains a separate portable-lowering gap.

[Validation](../validation/cli-null-flows-20261114/README.md) covers Raven .NET,
both neoCLR engines/formats, exact CIL CLR oracle cases, live-stack joins/backedges,
ordered arguments, nested arrays, invalid value consumers and snapshot fidelity.
Common-supertype joins between different non-null reference signatures, general
object cgt.un, switch and EH remain unqualified; this slice does not promise them.

### Switch tables (2026-11-14)

The reader admits opcode `45`: a UInt32 count and signed Int32 displacements,
all relative to the byte immediately after the complete table. It validates the
whole table before allocating target storage, then checks every target against
instruction boundaries, including unreachable input. Empty and repeated targets
are valid. The I4 index is consumed; negative values and values at least the table
length fall through. This follows [the shipped .NET switch instruction](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.switch?view=net-10.0)
and ECMA-335 III.3.66. It is neither a source-language match construct nor a change
to Raven matching, overload resolution or exhaustiveness semantics.

Each table target and the default edge participate in typed-stack and definite-
assignment analysis. Null/reference reconciliation applies separately to every
edge, retaining repeated entries and the default path. Edge fan-out now counts
against the existing 1,048,576 CFG work budget before copying states. Existing
64-KiB body and lowered-instruction limits remain. No new #Nex feature or signature
encoding; snapshots retain original table bytes.

C# authoring adds `OpCode.Switch` and `Emit(OpCode, BranchLabel[])` on IILGenerator
and MethodBuilder. The implementation copies method-owned labels, admits empty/
repeated entries and rejects null/foreign labels and more than 16382 entries.
Labels must be marked; stack and initialization validation covers all successors.
Ordinary and extended CLI writers compute displacements from the shared table end;
native writing resolves labels to existing runtime Switch instruction indices.
Existing OpCode numeric values remain stable; they are not persisted CLI opcodes.

The interpreter already implements runtime Switch. Native scalar/value admission,
flow/alias analysis, constructor-prefix backedge detection and code emission now
cover it. Native emission uses an equality chain with the same surviving stack
arguments on each edge. This avoids a new runtime ABI or dependency on jump-table
block-argument support. Cost is linear dispatch and code size; a native jump-table
optimization is deferred, and no performance claim is made. The existing Windows
stack experiment remains restricted; this receipt qualifies macOS arm64.

The Raven sample imports namespace-level functions containing actual switch
instructions. Extended and native consumers use suppliers in their respective
formats; native imports pin the compiled supplier's identity. Ordinary .NET uses
an explicit static facade over the same CLI functions because its ordinary Raven
import path does not understand the temporary namespaced-global projection. The
same consumer source then runs unchanged. This is a fixture adapter, not a new
compiler/runtime namespace rule. No Raven compiler code or Runtime Contract change.
See [evidence](../validation/cli-switch-20261114/README.md).


## CLI cleanup metadata and normal exits — 2026-11-14

Author clarification: preserve exception-free guest semantics; this slice covers
metadata and cleanup, not catchable exceptions. ECMA-335 II.25.4 supplies the unchanged
fat method MoreSects bit and aligned small/fat EH sections; II.19.5 and III's
`leave`/`endfinally` contracts supply normal-exit behavior. See the
[ECMA-335 sixth edition](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
No custom EH table, flag or opcode is introduced.

The Rust reader accepts chained EH sections, at most 64 clauses, bounded nonempty
try/handler byte ranges and standard catch/filter/finally/fault discriminants.
Catch tokens retain their scoped TypeDef/TypeRef/TypeSpec identity; filter payloads
are code offsets. C# snapshots expose immutable clause views and retain the exact
original extended image. Inspection is not executable validation or catch-type
resolution. Authored EH graph editing remains a gap.

Execution admits one initial, nonnested try immediately followed by one straight-line
finally, ending with `endfinally`, then ordinary outside code. Arguments, locals
and result use I4/Boolean/UInt32/Void storage. Protected control flow may contain
branches, switch and loops; only `leave` may cross its boundary. Both leave forms
empty the evaluation stack and run cleanup before the outside continuation;
cleanup must end with an empty stack. Ret inside try, entry into handlers, nested
regions and handler branches are rejected. All instructions in such methods are
restricted to non-faulting integer constants, local/argument loads, local stores,
stack operations, unchecked arithmetic/bitwise/shift/comparison and control flow.
Calls, allocation, division, checked arithmetic and reference operations are rejected.

Lowering clones the bounded handler at each leave, reuses normal CFG typing/local
assignment validation and emits existing runtime operations for both engines.
Expansion is limited to 65536 decoded instructions. This avoids introducing an
unwinding ABI for a deliberately small normal-exit profile; cloning increases code
size and does not provide general EH. Catch/filter/fault execution, throw/rethrow,
Raven try/using lowering, panic cleanup and fault unwinding remain unsupported.
Host budget interruption/termination does not guarantee cleanup. This is incomplete
CLI support, not an alternative exception semantic contract. The separate
[synchronous panic cleanup proposal](../synchronous-panic-cleanup.md) remains unimplemented.

[Validation, Raven sample and reproduction](../validation/cli-finally-20261114/README.md).


## Symbolic finally authoring — 2026-11-15

The bounded normal-exit cleanup profile now has a public authoring path. It follows
.NET's [ControlFlowBuilder.AddFinallyRegion](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.controlflowbuilder.addfinallyregion?view=net-10.0)
four-label structure, with exclusive ends and method-owned handles. The canonical
method body owns immutable symbolic region records, fitting the existing Cecil-like
editable graph without introducing a block-building state machine. The benefit is
explicit region/label inspection and reuse of current emitters; callers must mark
boundaries and emit Leave/Endfinally themselves. Writing validates those obligations.

Both CLI writers calculate region offsets after instruction layout, then use SRM's
standard method-body encoder to choose small/fat EH clauses. No new #Nex features,
custom EH flags or runtime instructions are introduced. Validation uses temporary
per-leave cleanup copies and existing stack/local dataflow; original instructions
and region handles remain unchanged. Native persistence has no EH representation
and rejects these regions explicitly; extended CLI executes through the existing
lowerer in both engines. Reference-only stubs omit executable regions as before.

The author clarified the intended error model as Rust/Go-like, noting that explicit
Result is already present in APIs. Result remains the recoverable-error mechanism;
this authoring API does not introduce guest catch/throw or choose a panic-unwinding
policy. The existing one-region, I4, non-faulting profile is an implementation limit,
not a future error-handling or language rule. Broader cleanup and panic handling
remain separate work. See [API contract](../../api-docs/experimental-metadata.md#finally-region-authoring-2026-11-15)
and [evidence](../validation/finally-authoring-20261115/README.md).


## Structural function persistence — 2026-11-16

A structural managed callable uses this type expression, inline or in TypeSpec:

```text
0x53                 neoCLR managed function type
0x00                 default, nongeneric, no implicit receiver/varargs convention
ParamCount           minimally encoded CLI compressed integer, 0..16
RetType              recursive type expression (0x01 means no result)
ParamType[ParamCount] recursive value type expressions (Void excluded)
```

`#Nex` requires feature bit `0x20`. Older readers reject it explicitly; ordinary
CLI tools need extension-aware signature decoding. This does not replace PE,
metadata tables, heaps, tokens or method bodies. A function type is a signature,
not a generated nominal TypeDef. A target and bound receiver are callable instance
data, not part of its type identity.

The nested method-signature structure follows CLI's existing design; .NET exposes
it through [SignatureTypeEncoder.FunctionPointer](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.signaturetypeencoder.functionpointer?view=net-10.0).
We intentionally use a separate type tag rather than FNPTR: neoCLR's existing
managed callable can retain a receiver and participate in managed lifetime rules.
Treating it as a raw pointer would change its semantics. The cost is extension-aware
tooling; ordinary .NET transport continues to use the existing Func/Action bridge.

C# and Rust preserve the existing structural Function identity and introspection
view. Parameters remain ordered and exact; no variance, union normalization or
nominal identity rules change. No-result Void is distinct from an inhabited unit
return: this profile admits the former and does not reinterpret the latter. The
existing function-component depth bound is 16, within the overall signature depth
bound of 32. Function arity, depth, convention and required feature are validated
including unused TypeSpec rows. Existing component factory/category limits apply.

This slice admits parameters, returns, locals, forwarding calls and ldtoken. The
Raven consumer forwards a simple callback and a callback returning a callback;
existing native operations create and invoke them. At this initial signature slice, general extended-body callback
binding/invocation remained separate; see the callback slice below. Owner-scoped VAR
components are qualified by the callable-field slice below. Byref/out modes, method-generic
function signatures, instance calling conventions and varargs remain gaps. No new IL operation, catch/throw semantics,
Object/ValueType ancestry or array representation rule is introduced. Arrays retain
ordinary CLI encoding/instructions and the separate Array<T> API view.

[Reproduction and evidence](../validation/cli-functions-20261116/README.md).

## Callback bodies — 2026-11-20

The next bounded profile adds static global callback binding and invocation to
extended CLI bodies. It reuses the existing structural function TypeSpec and
required feature `0x20`; no new opcode or nominal delegate type is introduced.

| Operation | Persisted CLI | Resolution |
| --- | --- | --- |
| Bind a static global target | `ldnull; ldftn method; newobj instance void function::.ctor(object, native int)` | MethodDef or namespace-import MemberRef target; exact signature |
| Invoke a callable | `callvirt instance result function::Invoke(parameters)` | MemberRef owned by the function TypeSpec |
| Read an equivalent invocation | `call instance result function::Invoke(parameters)` | Same existing runtime invocation operation |

MemberRefParent uses the standard TypeSpec coded-index tag (4). Constructor
signature bytes are `20 02 01 1c 18`; Invoke uses HASTHIS/default (`20`) and exactly
the function shape's parameter count, result and parameters. These runtime-defined
members have no MethodDef declarations; the host metadata API preserves their
parent tokens and signature bytes, but `ResolveMethod` rejects resolution to a
nominal definition. Namespace-import MemberRefs still use the documented extension
tag 5. The writer patches those rows by row index so interleaved callable MemberRefs
retain their ordinary TypeSpec owners.

This follows CLI delegate construction and invocation mechanics:
[ECMA-335, II.14.6 and III instruction definitions](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf),
[ldftn](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldftn),
[call/callvirt Invoke](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.call).
The intentional extension is the structural owner, reusing neoCLR's existing
single-target managed callable rather than introducing nominal Delegate inheritance
or multicast behavior. Tooling must understand the existing extended signature tag;
ILSpy compatibility remains untested. Ordinary .NET transport continues to emit
Func/Action delegates and the same standard IL operations.

The reader validates the contiguous binding sequence and exact target signature,
then lowers it to the existing runtime binding operation. It rejects escaping
method pointers, branches/switches into the interior, invalid tokens, mismatched
constructors/Invoke signatures and insufficient maxstack (including the two
transient construction operands). Invocation checks receiver and argument types
using the existing typed stack validation. C# reading validates declarations and
preserves body bytes; Rust loading performs executable body validation.

This slice supports local and imported nongeneric global static targets, nested
callables, no-result callbacks, typed storage and forwarding. Closed instance
receivers, captured lambdas, ldvirtftn, generic method binding, calli and arbitrary
method-pointer flows remain gaps. The contiguous sequence restriction is a bounded
loader limitation, not a Raven semantic rule. No error-handling policy, array
semantics or Object/ValueType ancestry changes.

Raven main already emits the authoring operations; no compiler code or Runtime
Contract configuration change was necessary. The consumer binds and invokes both
local and imported functions directly in its extended CLI body. Runtime hosts only
enter its exported Run methods. Both engines and ordinary .NET return 42.

[Reproduction and validation](../validation/cli-callbacks-20261120/README.md).

## Interface contracts and Self — 2026-11-20

The existing [Self contract](../self-types.md) now has a bounded persistence path.
Required feature `0x40` admits public, nongeneric, bodyless interface MethodDefs and
signature code `0x54` for Self. The containing TypeDef owns the MethodDef using the
ordinary MethodList range; global methods retain the module pseudo-type owner and
namespace extensions. Abstract/Virtual/NewSlot, optional Static/HideBySig and a zero
RVA use normal CLI declarations. Static signatures use DEFAULT, instance signatures
HASTHIS. No new nominal Self marker, generic parameter or type identity is created.

The signature parser permits Self only inside these interface methods, recursively
through already admitted component grammar (including SZARRAY). Free functions,
locals, standalone TypeSpec and global imports cannot contain unresolved Self.
The existing host introspection API resolves SelfTypeInfo relative to its declaring
interface. Existing runtime substitution and conformance checking handle the decoded
SelfType; the persisted shape is not rewritten to Object or the interface itself.

This is intentionally different from .NET's explicit generic TSelf approach, already
researched in the Self guide. The port preserves neoCLR's existing implicit
implementing-type contract. The cost remains extension-aware signature decoding;
ordinary method ownership, flags, headers and runtime validation are reused.

Raven emits a source interface with static/instance Self and Self[] methods through
its existing RuntimeSelfTypeContract configuration. C# authoring and Raven artifacts
both pass interpreter and native generic-bound dispatch probes against an existing
native-IR implementation. The Raven Answer function also executes. The probe adds
implementation/callself instructions after decoding; it does not claim that the
extended writer emits classes, generic methods or callself bodies yet.

Interfaces remain nongeneric, without fields, inheritance, properties, attributes
or default bodies in this profile. General implementation declarations, richer
parameter modes, constructed generic components and extended CLI Self dispatch
remain migration gaps. No Self semantics, nullable-reference enforcement or
Object/ValueType ancestry changes. Nullable annotations remain custom attributes
by author direction; their broader extended writer support is still pending.

[Reproduction and limitations](../validation/cli-self-20261120/README.md).

## Local interface inheritance — 2026-11-21

Standard InterfaceImpl (table 0x09) rows now carry the existing direct interface
list. Class is the owning TypeDef; Interface is a TypeDefOrRef coded index naming
a local nongeneric interface. The existing interface admission feature 0x08 applies;
no new #Nex relationship, signature code or feature bit is needed. Older bounded
readers reject the previously unsupported table rather than dropping relationships.
This supersedes the no-inheritance limitation of the initial Self declaration slice.

Multiple bases and diamonds retain declaration identity: methods stay on their
original owner and are not flattened into derived types. Existing runtime conformance
and Self substitution traverse the decoded relationships. Both readers reject
pseudo-type/invalid owners, nonlocal/noninterface targets, duplicate edges, cycles,
more than 256 direct bases, inheritance paths exceeding 256 definitions and more
than 4096 relationship rows. Writer validation uses the same reader before returning.

This follows the CLI table mapping and .NET multiple-interface relationship behavior
already researched in [interface inheritance](../interface-inheritance.md).
Self remains neoCLR's documented extension; no new source or dispatch rule is added.
Generic/external bases, class implementations and extended Self call bodies still
need separate migration slices. [Evidence](../validation/cli-inheritance-20261121/README.md).

## Root nominal declarations — 2026-11-21

The existing ordinary CLI nominal profile now has matching extended authoring and
snapshot support. Standard TypeDef.Extends names an assembly-scoped System.Object
or System.ValueType TypeRef, preserving nominal identity, exact core assembly identity
and value classification by ancestry. FieldList/MethodList own ordinary Int32 instance
fields, constructors and static methods. CLASS/VALUETYPE signatures must agree with
the declaration, including nominal components nested inside structural signatures.

Constructors use HASTHIS/no-result signatures. Root class constructors issue ordinary
ldarg.0/call System.Object::.ctor; structs initialize their own storage. newobj,
ldfld, stfld and call keep their standard operands. The existing runtime nominal
lowering enforces field-owner identity, construction and core selection. No new
feature bit or extension table replaces ordinary CLI relationships.

Raven's value field access requires managed slot addresses: ldarga/ldloca and their
short forms now decode and lower to existing argument/local address instructions.
The bounded reader checks indices and requires initialized locals before taking an
address; addresses of existing managed pointers remain outside this profile. This
is incomplete instruction coverage, not a new source-language restriction. Struct
copy mutation is qualified in both engines. No Object/ValueType, aliasing, lifetime
or exception policy changes are introduced.

This first writer profile retains nongeneric root types, mutable Int32 instance
fields and static methods/constructors. Virtual methods, class
inheritance/interface implementation, richer field types, readonly/static fields,
generics, custom attributes and external nominal member imports still need porting.
The existing runtime mechanisms remain authoritative; reader/writer rejection must
not turn into new Raven semantics. [Validation](../validation/cli-nominal-extended-20261121/README.md).

### Nonvirtual instance methods — 2026-11-21

Extended CLI now admits existing `TypeBuilder.AddInstanceMethod` contracts on local,
nongeneric root classes and structs. Standard MethodDef flags and HASTHIS signatures
exclude the implicit receiver from the parameter list. `Call` emits ordinary CLI
`call`; argument zero is the class reference or a managed pointer to struct storage.
Struct setters therefore update the selected storage, preserving independent copies.
The runtime reader uses the existing byref receiver contract for every value-type
instance method, not only constructors. Snapshot method ownership and static/instance
classification are retained. No extension bit, guest API or Raven semantic change
is required. Invalid global instance declarations and inconsistent flags/signatures
are rejected. Nominal `callvirt`, virtual declarations and external nominal imports
remain unsupported persistence paths; they are not reinterpreted as direct calls.

See [qualification](../validation/cli-instance-20261121/README.md) and the
[compiled sample](../../samples/metadata-forwarding/NominalContracts.rvn).

### Root virtual slots and class callvirt — 2026-11-21

`AddVirtualMethod` now persists public nongeneric concrete slots on root reference
classes with ordinary MethodDef Virtual/NewSlot flags and HASTHIS signatures.
`MethodDefinition.IsVirtual` and runtime method classification retain the slot.
`MethodILGenerator.CallVirtual(MethodBuilder)` accepts owned nonvirtual class instance
methods as well as virtual/interface methods, correcting an overly narrow authoring
check. Static methods, constructors, value-type receivers and foreign builders remain
invalid for this overload. `WriteExtendedCliAssembly` now writes standard `callvirt`
for supported local class calls. The runtime preserves `CallVirtual` and its receiver
null check rather than lowering it to `Call`, even for a nonvirtual constant body.

This adds no guest API or signature encoding. Invalid static/value/global virtual
slots and reuse-slot declarations are rejected; derived override and abstract-class
persistence still require the class-inheritance slice. Interface invocation and
external member imports are not newly admitted. Structural Invoke behavior is unchanged.
[Evidence](../validation/cli-virtual-20261121/README.md) includes Raven virtual
calls in both engines, ordinary .NET comparison and virtual/nonvirtual null failures.

### Local class inheritance, overrides and casts — 2026-11-21

`AssemblyBuilder.AddClass(namespace, name, baseType)` now persists local nongeneric
concrete class inheritance through ordinary TypeDef.Extends. `AddOverride` persists
public concrete virtual reuse-slot methods (Virtual without NewSlot), preserving
`BaseType` and virtual/override inspection. Derived constructors explicitly `Call`
their local base constructor; only root constructors receive implicit Object
initialization. Inherited fields retain their declared owner and base-first runtime
offsets. Class upcasts for arguments, local storage and returns keep existing implicit
reference semantics; they do not allocate or copy an object.

`MethodILGenerator.CastReference` now emits standard `castclass` for local class
targets in extended output. Public Rust `cil::Operation::CastClass(u32)` retains the
metadata token; `cil::decode` rejects nil/non-type/truncated operands. The nominal
loader checks local class targets even in unreachable code, then uses the runtime's
existing CastClass operation for non-null class values. Null casts retain typed null.
Failed casts remain terminal InvalidCast faults in neoCLR; ordinary .NET comparison
uses InvalidCastException. No guest catch/throw behavior is introduced.

Readers reject cyclic, sealed, value-type, interface or invalid local class bases.
The bounded profile admits at most 63 local classes in an ancestry chain, leaving
room for the selected Object foundation in the existing runtime limit. Abstract
classes, interface implementations, generic/external inheritance and broader cast
targets still need migration. Branch-stack joins retain their existing bounded rules;
this slice does not claim arbitrary common-base join inference.
[Evidence](../validation/cli-derived-20261121/README.md) and the
[Raven sample](../../samples/metadata-forwarding/NominalContracts.rvn).

### Abstract classes and abstract overrides — 2026-11-21

`SetAbstractClass` and `AddAbstractMethod` now persist through extended CLI with
standard TypeDef.Abstract and MethodDef.Abstract/Virtual/NewSlot flags. Abstract
methods have zero RVA and no executable body. Concrete derived implementations
retain ordinary override slot identity. Constructors and concrete methods on abstract
classes continue to use the existing instance contracts.

Detached `MethodDefinition(name, 0x446, signature)` now admits a public abstract
instance override: Virtual and Abstract without NewSlot. Attach it to an abstract
reference class with an exact inherited virtual contract. This fixes an authoring
restriction and preserves the flags through ordinary CLI writing, native declaration
reading and native snapshots. Nongeneric class slots retain their existing signature
limits; static/value owners and nonabstract class owners remain invalid. Ordinary
virtual/abstract/override authoring uses the same flags Raven's CLR target expects.

Both extended readers enforce abstract-owner/virtual-slot flags and zero RVA.
Runtime validation rejects abstract construction, direct calls to abstract methods,
and missing concrete implementations. Interface Self signature admission and existing
interface representation remain unchanged. This does not introduce guest exceptions.

See [qualification](../validation/cli-abstract-20261121/README.md) and the
[Raven sample](../../samples/metadata-forwarding/NominalContracts.rvn). The older
NativeAssemblyDefinition.CreateReferenceAssembly API still explicitly rejects class
inheritance; no inherited-class reference projection is claimed by this slice.

### Nominal interface implementations and calls — 2026-11-21

Existing `AddInterfaceImplementation` relationships now persist through standard
InterfaceImpl rows on local nominal types, alongside interface inheritance. Direct
relationships remain declared on their actual owner; inherited conformance is not
flattened onto descendants. Readers validate local interface targets, owner ranges,
duplicates and the existing bounded relationship graph.

Extended `CastReference`/castclass now admits local interface targets. Local reference
upcasts follow class and interface ancestry before the external core is linked.
`CallVirtual`/callvirt admits local interface instance contracts and retains the
runtime's existing interface dispatch. Qualified consumers cover a nonvirtual class
implementation and an interface on an abstract base dispatched to a concrete override.
Invalid interface casts and null calls retain InvalidCast/NullReference terminal
failures, corresponding to .NET's InvalidCastException/NullReferenceException.

For implicit nonvirtual implementations, CLI inspection preserves the emitted
Virtual|Final|NewSlot flags. The native execution model projects these to its existing
nonvirtual implementation contract; ordinary overridable virtual methods keep their
virtual classification. This preserves call behavior but does not establish general
Final-method or runtime-reflection flag parity: that remains a tracked migration gap.
Only the bounded final/newslot implementation shape is admitted, not arbitrary final
methods or final overrides.

This slice qualifies class-reference interface calls. Boxing/constrained value-type
calls, explicit MethodImpl mappings, default interface bodies, generic/external members
and Self dispatch bodies remain unfinished. Declaration support alone does not qualify
those execution paths. [Evidence](../validation/cli-interface-20261121/README.md)
and the [Raven sample](../../samples/metadata-forwarding/NominalContracts.rvn).

## Reference field persistence — 2026-11-21

Extended CLI now preserves instance fields typed as local classes or interfaces in
classes and structs, alongside Int32 storage. FIELD signatures use ordinary CLASS
TypeDef references; ldfld/stfld preserve reference identity, interface views and null
stores. The loader checks field signatures and adapts literal null without spilling
an unchanged managed receiver. Raven uses existing field emission; no new compiler
special case, Runtime Contract option or extension tag is needed.

The NominalContracts sample qualifies class sharing and struct copies containing
references in both engines. C# authoring also checks null stores and compares ordinary
.NET execution. Other field types, static/readonly fields, external/generic fields and
full class-library migration remain separate gaps. Evidence:
[validation](../validation/cli-reference-fields-20261121/README.md).

## Module constants — 2026-11-21

Port the existing AssemblyConstantDefinition contract: finite binary64 values,
public/internal visibility, no runtime storage, consumer-side inlining. Constants use
ordinary global Field rows owned by `<Module>`, FIELD/R8 signatures (`06 0D`), flags
Static|Literal|HasDefault with Public (`0x8056`) or Assembly (`0x8053`) visibility,
and Constant rows with ELEMENT_TYPE_R8, HasConstant parent Field and eight little-endian
value bytes. Preserve negative-zero bits. Constant-only libraries need no MethodDef.

Required feature `0x80` admits module literal fields and extends the existing #Nex
namespace relationship targets to FieldDef (`0x04`), restricted to those constants.
This carries the existing neoCLR namespace/module identity that ordinary CLI global
fields cannot express. Ordinary .NET reflection can read the literal global value;
without #Nex interpretation generic CLI tools see simple global field names. No
private value encoding or runtime load instruction is introduced. Consumers inline
values and must be recompiled when constants change, as before.

Both readers reject missing feature admission, invalid FIELD/R8 signatures, incorrect
visibility/storage flags, orphan/duplicate/non-Field Constant parents, nonfinite or
wrong-size values, duplicate logical names and namespace edges on instance fields.
C# inspection exposes the existing Constants/GetMembers APIs; Rust retains the existing
AssemblyMetadata.constants model. Constant fields never become runtime object fields.

Raven's existing emitter/importer works unchanged, including internal accessibility.
[Evidence](../validation/cli-constants-20261121/README.md). Full System.Runtime now
reports assembly custom attributes as its first encoding blocker. General literal
field types, attributes, source-core definitions and broader declarations remain gaps.

## Assembly and physical-module attributes (2026-11-21)

Extended CLI now persists assembly and physical CLI module annotations in standard
CustomAttribute rows (table 0x0C), with HasCustomAttribute parents Assembly row 1
(tag 14) or Module row 1 (tag 7). Constructors use MemberRef `.ctor` with a
TypeRef/AssemblyRef owner and ordinary HASTHIS signatures; values use the standard
custom-attribute blob prolog and fixed/named data. No #Nex feature or new instruction
is needed. This follows [.NET's attribute row API](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.metadatabuilder.addcustomattribute)
and [physical Module attribute inspection](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.moduledefinition.getcustomattributes).

The bounded profile admits external nongeneric constructors and String, Int32 and
Boolean fixed/named arguments, including null/empty UTF-8 strings. Constructors and
named assignments are never executed during inspection. Attribute-only MemberRefs
cannot be called, constructed or bound from executable extended bodies in this
slice. Local constructors, enum/type/array arguments and other attribute targets
remain migration gaps, not new language restrictions. Limits: 256 annotations per
owner, 512 total, 1 MiB per blob and 4 MiB aggregate signature/blob data; malformed
owners, constructors, prologs, names, values and trailing data reject.

`ModuleDefinition.CustomAttributes` owns the physical manifest module, separately
from `AssemblyDefinition.CustomAttributes` and logical declaration modules. Ordinary
CLI and extended CLI read/write it. Legacy C# native persistence rejects a nonempty
module collection explicitly instead of losing it. The Rust execution model stores
physical annotations by module name in `AssemblyMetadata.module_custom_attributes`;
normalization, dependency checks and validation preserve that ownership. A physical
module annotation never becomes an assembly friend grant. Host introspection exposes
`AssemblyInfo.GetPhysicalModuleCustomAttributes()` for the current single physical
module; existing `ModuleInfo` continues to mean a logical declaration module.

Raven's existing `[module: ...]` binding now feeds this collection and imported
`IModuleSymbol.GetAttributes()` returns it. Assembly emission reuses its existing
attribute path. Runtime Contract configuration and Raven source semantics are
unchanged. The feature is developed on unified main; it does not qualify the full
class library or change the temporary native default.

The Raven sample uses a source-built native core and native attribute definition as
compiler references. Execution uses explicit matching, faulting test dependencies:
legacy native hashed module/type identities do not yet link directly to the extended
AssemblyRef-scoped identities. This mixed-format linking gap remains open; test
substitutes must not be mistaken for a full-library qualification. The extended
attribute consumer itself runs in the interpreter and native engine.
[Validation and exact scope](../validation/cli-attributes-20261121/README.md).

## Local attribute constructors (2026-11-21)

Assembly and physical-module attributes can now use standard CustomAttributeType
MethodDef tag 2 for a public instance constructor defined in the output. External
constructors keep MemberRef tag 3. Both readers validate the local nominal reference
owner, constructor signature and primitive data without executing it. Local constructor
bodies remain ordinary methods and can be invoked explicitly with `newobj`; they are
not made metadata-only. This extends the preceding external-only profile, with no new
#Nex feature, synthetic constructor or Raven special case.

The bounded nominal profile also admits a fieldless external `System.Attribute` base
from the selected core identity and its parameterless constructor. Extends uses the
ordinary TypeRef; `call` retains the real base constructor chain. This is a migration
admission restriction, not a new platform rule for external classes. General external
class/storage inheritance is still unported. Existing Object/ValueType ancestry is
unchanged, including a struct's explicitly selected external ValueType scope.

`LocalAttributes.rvn` declares and applies a local marker, then explicitly constructs
it and reads its field. C# authoring additionally checks assembly-level ownership,
standard .NET metadata inspection and execution, and invalid MethodDef tokens. Both
neoCLR engines execute the C# and Raven artifacts against an explicit synthetic core.
The source-built native core is a compiler reference, not the executed core; direct
legacy-native/extended identity linking remains pending.

The full System.Runtime build now passes the local-constructor selection guard and
reports `extended CLI type System.Object is outside the supported nominal profile`.
Source-owned roots and their member signatures/bodies are the next full-library gap.
This does not qualify all local attributes: constructors still need supported executable
signatures/bodies, and String storage, properties, type annotations and enum/type/array
arguments remain gaps. Native defaults and Runtime Contracts are unchanged.

[Evidence](../validation/cli-local-attributes-20261121/README.md).

## String signatures and literals (2026-11-21)

The source Object root requires a String-returning ToString slot. This prerequisite
slice adds ordinary signature code 0x0E (STRING), including parameters, results and
locals, plus `ldstr` (0x72) with a 0x70 user-string token. The writer uses .NET's
[GetOrAddUserString](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.metadatabuilder.getoradduserstring)
and ordinary `#US` storage; no extension bit, UTF-8 signature replacement or new
opcode is introduced. [The CLI instruction](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldstr)
loads literal text; runtime conversion maps it to neoCLR's existing String value.

`#US` entries use compressed byte lengths, UTF-16LE code units and the trailing
0/1 flag. Empty text, embedded NUL, BMP and supplementary characters survive.
The execution reader validates framing, tokens, length, truncation, Unicode and
terminal flags. It preserves the existing authoring limit of 65,536 UTF-8 bytes per
literal and bounds all expanded literal occurrences to 4 MiB per module.

**Existing platform difference:** neoCLR String stores valid UTF-8; arbitrary unpaired
UTF-16 surrogates cannot be represented. They reject instead of being replaced.
This preserves the existing native text and IL authoring contracts, with the benefit
of one Unicode representation across execution engines and the interoperability cost
of rejecting that wider .NET String repertoire. No new Object/null/string-interning
or boxing semantics are inferred from the opcode; this slice does not qualify those
as CLR-equivalent. String storage members and general String methods remain separate
migration work. Type/signature APIs use the existing PrimitiveType.String.

The source-built Raven core exposed an adjacent gap: explicit selected-core Object
bases were rejected where implicit Object ancestry already worked. The writer now
admits the same fieldless selected-core Object/Attribute base contract, with its real
parameterless constructor call. No constructor is erased and no root is auto-selected.

C# and Raven samples execute through both engines. Interpreter tests assert exact
text and typed argument/local/result flows; a cross-assembly native consumer checks
the 12-byte UTF-8 payload via the existing explicitly opted-in StringByteCount binding.
The core used at runtime is still an explicit test fixture. Source-owned System.Object
admission remains pending; this is its String prerequisite, not full-core qualification.
[Evidence](../validation/cli-strings-20261121/README.md).

## Source-owned Object declarations (2026-11-21)

The existing authored native Object root now persists as a TypeDef with nil Extends,
using the ordinary CLI row layout. Its public abstract flags and fieldless shape
remain unchanged. A root constructor has no synthetic bootstrap base call; derived
constructors use normal call/MethodDef tokens. Family access (0x0004) is admitted for
instance constructors, mapped to the existing Protected runtime contract and Family
source metadata. Other protected members remain a migration gap.

This reuses ECMA-335 II.22.37 (TypeDef), II.23.1.10 (method flags) and the existing
constructor/call model; it introduces no new extension flag or instruction. The
alternative of a new root marker was rejected here: host-selected identity already
exists and should not be granted by deserialization. C# loaded snapshots do not infer
IsNativeObjectRoot; the runtime validates the explicitly selected library identity
and its complete ToString/Equals/GetHashCode slots. The application cannot own that
selected root under the existing load contract.

neoCLR's abstract root is an existing difference from .NET Object, retained during
this migration. Extended signatures currently use CLASS plus a local TypeDef token
for this explicitly authored type, preserving exact identity through the bounded
nominal signature API. The older reference-only projection uses ELEMENT_TYPE_OBJECT;
that intrinsic-signature mapping is not newly generalized here. Ordinary .NET
executable output still rejects the native-root designation. This adds a persistent
source-root path without changing ancestry or claiming CLR binary execution.

The full System.Runtime build now passes the previous Object guard and rejects
System.Time.HebrewCalendar at the nominal profile guard (its properties are among
the still unsupported declaration features). This is not complete source-core support:
primitive declarations, broader System types, properties, generics and richer bodies
remain, as does native/extended identity linking. Both engines qualify the bounded
C# and Raven root samples; see [evidence](../validation/cli-object-root-20261121/README.md).

## Property tables and accessor associations (2026-11-21)

Properties now use ordinary Property (0x17), PropertyMap (0x15) and MethodSemantics
(0x18) tables. A property signature starts with PROPERTY (0x08), optionally HASTHIS
(0x20), then the compressed index count, value type and index types. Value/index
signatures reuse the existing extended grammar, including structural tuples; no new
feature bit or opcode is needed. PropertyMap supplies sorted, nonempty TypeDef-owned
ranges. Getter/setter semantics (2/1) link same-owner MethodDefs to Property tokens.

The writer uses .NET's [MetadataBuilder](https://learn.microsoft.com/dotnet/api/system.reflection.metadata.ecma335.metadatabuilder)
AddProperty, AddPropertyMap and AddMethodSemantics APIs. This follows the CLI property
association model rather than adding native-only descriptors to #Nex. Methods remain
ordinary callable bodies; accessibility and virtual dispatch belong to those methods.
SpecialName is accepted for associated accessors, and source Property tokens survive
in existing runtime metadata origins. No backing field or execution behavior is inferred.

Both readers validate owners, nonempty ranges, unique accessor use, value/index/result
compatibility, instance/static consistency and complete table coverage. The C# facade
materializes the existing property views; runtime loading uses the existing Property
contract. Limits are 256 properties per type, 4096 per image, and the existing method
budgets. Unsupported flags, Other associations, property attributes and init-only setter
metadata reject. Owner-scoped VAR property/index signatures are admitted by the
2026-11-21 memory-view declaration slice. Generic interface/external member imports
and broader core declarations remain migration work.

Compared with .NET, primitive static/instance read/write properties pass actual .NET
reflection execution with both ordinary and extended images. Structural tuple indexers
retain neoCLR signatures and are tested through the facade, reader and runtime verifier;
no unmodified CLR execution of those extension signatures is claimed. Class, struct and
interface property declarations are included. Raven source assignment/getting executes
in interpreter and native codegen without a compiler change.

The full System.Runtime build now passes the previous HebrewCalendar property guard
and reaches the System.SByte native declaration guard. Full-core compilation/execution
and default-format selection remain open. [Evidence](../validation/cli-properties-20261121/README.md).


## Next primitive prerequisites (audit, 2026-11-21)

The [source-owned primitive plan](extended-cli-primitives.md) records the existing
storage/ownership contract and the narrow-integer signature/body prerequisites exposed
by System.SByte. Its proposed #Nex binding section is not part of the admitted v1
encoding yet. No feature bit or primitive kind assignment is allocated by this plan.

## Narrow integer signatures and conversions (2026-11-21)

Extended signatures now admit CLI I1/U1/I2/U2 (0x04–0x07) for existing SByte, Byte,
Int16 and UInt16 storage types. The decoder/writer use ordinary conv.i1 (0x67),
conv.u1 (0xD2), conv.i2 (0x68), conv.u2 (0xD1) and conv.i4 (0x69). No extension flag,
new primitive representation or Raven codegen case is added.

The CLI evaluation category remains I4: signed narrow loads extend the sign, unsigned
loads extend with zero, and integer narrowing discards high bits. Calls, typed locals
and results use the runtime's existing precise storage boundary conversions. Arithmetic
uses I4 before explicit narrowing; a source sbyte expression does not imply eight-bit
arithmetic throughout. The implementation reuses existing verifier/interpreter/native
conversion operations instead of introducing parallel target semantics. This follows
[conv.i1](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.conv_i1)
and [conv.i4](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.conv_i4).

Execution admission in this slice covers I4 conversion inputs. I8/native-width and
floating inputs, checked conversions, narrow record fields and broader finally-region
composition are not newly qualified. Wider primitive signatures and source-owned
primitive declarations remain separate prerequisites. The ordinary scalar decoder also
recognizes these opcodes; the ordinary image signature profile is not globally expanded.

C# compares ordinary and extended images under .NET execution for 15 boundary inputs
per storage type. Explicit conversion, typed argument/call/result and local-store flows
all agree. Raven's sample preserves existing constant overflow diagnostics by performing
conversions in functions with runtime parameters, then checks high-bit values and
arithmetic followed by narrowing. Both engines execute these fixtures and return 42.
[Evidence](../validation/cli-narrow-20261121/README.md).

## Local struct storage — 2026-11-21

Extended bodies now persist existing LoadObject/StoreObject operations as standard
CLI ldobj (0x71) and stobj (0x81), with local value TypeDef tokens. Loading copies
from a typed managed reference; storing replaces the referenced value. Existing
runtime operations implement these semantics in both engines; no new extension bit
or value representation is introduced. Invalid tokens, reference types, mismatched
struct types and incorrect stack operands are rejected, including token validation
in unreachable instructions.

This admission is limited to local record value types and existing initialized
managed storage. TypeRef/TypeSpec storage tokens, primitive storage bindings,
general byref signatures and uninitialized-local provenance remain migration gaps,
not new language restrictions. Raven's existing struct Copy emission exercises
ldobj; the metadata-authored fixture also exercises stobj. Both preserve a saved
copy after mutation of the original. No Raven compiler or Runtime Contract change.

The standard behavior is compared by executing the authored ordinary and extended
images on .NET. Reference contracts: Microsoft [ldobj](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldobj)
and [stobj](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.stobj).
See [validation](../validation/cli-storage-20261121/README.md).

## Explicit primitive storage bindings — 2026-11-21

Required feature 0x100 allocates the counted, eight-byte binding records above,
after namespace relationships and the optional logical-module manifest. Kinds reuse
CLI scalar element codes: Boolean=2, SByte=4, Byte=5, Int16=6, UInt16=7, Int32=8,
UInt32=9, Int64=10, UInt64=11, Single=12 and Double=13. Tokens and kinds must be unique. Unknown kinds,
flags, reserved bits, empty sections, invalid tokens and inconsistent lengths fail.
Older readers reject the required feature; absence of a binding never grants storage
based on a System name alone. This is an extension contract, not ordinary CLI behavior.

TypeDef/Extends, methods and properties remain authoritative. Each bound declaration
must have the exact canonical System name, sealed sequential value category, no
record fields or constructors, and ValueType ancestry. A reference must additionally
have no methods, properties or implemented interfaces. Linking retains the native
rule: exactly one executable owner is required; a reference is removed from the
linked graph without mutating the input. Neither binding grants Object-root selection.

A local fieldless abstract System.ValueType over an authored baseless Object is now
admitted and remains a reference class. Its children are value types by ancestry,
matching the external ValueType case. Explicit primitive bindings select Runtime
storage independently of that classification. This preserves the existing neoCLR
Object/ValueType hierarchy rather than implementing the deferred hierarchy redesign.

Method owners and typed managed receivers resolve through these bindings. Standard
ldobj/stobj may address a bound local scalar TypeDef, with narrow values normalized
to I4 on load and typed storage on store. The writer reuses a bound TypeDef when the
existing authoring API supplies a scalar ldobj/stobj operand. No Raven workaround or
new VM/native operation is introduced. Existing ordinary scalar signature encodings
are unchanged. This ports existing explicit native storage semantics; stock .NET
cannot execute these alternate fieldless primitive providers. .NET comparison for
standard narrow conversions remains the preceding slice's evidence.

Kinds without admitted signatures/storage (I8/native-width, String provider, unit,
RuntimeTypeHandle, erased Value and grapheme Character) remain rejected. Primitive
constants, generic contracts, external storage tokens and broader managed-reference
provenance remain gaps. All nine bindings round-trip and verify; executable provider
coverage is SByte, including signed reads/writes and both local/external foundations.
See [validation and Raven sample](../validation/cli-binding-20261121/README.md) and
[research and alternatives](extended-cli-primitives.md).

Extended assemblies with type declarations may now omit methods and module constants,
so a memberless primitive-reference library needs no dummy function. Ordinary CLI
admission is unchanged. The reference-only fixture is linked in both engines.

## Type-level custom attributes — 2026-11-21

Standard CustomAttribute rows now admit local TypeDef owners (HasCustomAttribute
coded-index tag 3, RID 2 through the final TypeDef). The module pseudo-type is not a
physical-module annotation target; physical module and assembly owners keep their
existing tags and remain distinct. No #Nex feature bit, signature code or VM operation
is added. Older bounded readers reject unsupported owners rather than losing data.

Existing constructor rules apply: a public instance local MethodDef constructor or
an AssemblyRef-scoped MemberRef constructor. The existing blob parser supports String,
Int32 and Boolean fixed/named arguments. TypeSpec and TypeRef owners, member/parameter/
return attributes and non-primitive argument kinds remain unsupported in extended CLI.
Existing limits apply: 512 CustomAttribute rows total, 256 per owner, plus blob budgets.

C# reading attaches immutable data to the corresponding TypeDefinition; metadata
introspection uses those existing views. Rust loading attaches existing CustomAttribute
values to the owning TypeDef. Assembly/module lists are unaffected, and metadata
inspection executes neither constructors nor named assignments. The .NET comparison
uses CustomAttributeData, not attribute instantiation. The fixture's constructor would
fail for its stored argument 7; data inspection succeeds, while explicit construction
with 42 executes normally in both engines.

This follows the normal CLI CustomAttribute/HasCustomAttribute mapping already used
by the ordinary writer and reader. Classes, structs and interfaces are tested with
Raven and metadata authoring; fixed arguments and a named field assignment match .NET.
See [evidence](../validation/cli-type-attributes-20261121/README.md). The real full-core
attempt now fails at non-primitive attribute arguments (AttributeUsage needs enum
payloads); richer annotations, readonly String/Boolean fields and full core namespace
admission remain separate prerequisites, not a completed ObsoleteAttribute port.

## Local Int32 enums — 2026-11-21

The extended writer uses ordinary TypeDef extending the selected core System.Enum,
sealed auto-layout flags (with optional BeforeFieldInit), one Int32 value__ FieldDef
with flags 0x606 and self-typed literal fields with flags 0x8056. Int32 Constant rows
preserve aliases, negative values and declaration order. FlagsAttribute remains a
normal custom attribute scoped to the enum's core library. No #Nex bit is added.

This follows [ECMA-335 II.14.3](https://ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf):
enums are nominal declarations with underlying integer storage, and named constants
do not restrict their value domain. The existing Int32-only neoCLR contract remains
bounded: wider underlying kinds, imported enums and source-owned System.Enum are
not qualified here. Enum-valued attribute arguments remain a separate missing feature.
The Object/ValueType/Enum ancestry is preserved.

CLI signatures retain VALUETYPE identity while loads and operations use I4 stack
values. Rust decoding unwraps enum loads/call results and materializes the existing
nominal carrier at stores/call arguments/returns; enum.from/enum.to authoring needs
no extra CLI instruction. Typed managed references preserve ldobj/stobj behavior.
This boundary adaptation avoids changing either execution engine or Raven semantics;
it can introduce temporary locals/carriers and is not a performance improvement claim.
A runtime-wide enum representation redesign is outside this persistence migration.

Both readers reject malformed enum flags, storage, literal signatures/constants and
unsupported methods/interfaces/properties. C# facade IsEnum/IsValueType/IsFlagsEnum
and literal constants survive reading. Native-format flag behavior is unchanged.
[Validation](../validation/cli-enum-20261121/README.md) includes .NET comparisons,
Raven compilation and execution in both engines with an explicit synthetic core.

## Enum fixed attribute arguments — 2026-11-21

CustomAttribute constructor signatures now admit VALUETYPE plus a TypeDefOrRef coded
index naming a local, admitted Int32 enum. The fixed argument is the ordinary four-byte
little-endian underlying value in the blob; its declared enum identity remains in the
constructor signature. Local MethodDef constructors retain their signature; external
MemberRef constructor signatures are encoded using output token assignment rather than
copying a tokenless authored signature. No #Nex record or extra discriminator is needed.

This follows [ECMA-335 II.23.3](https://ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
and the existing ordinary CLI writer/custom-attribute facade. C# inspection retains
the enum SignatureType and Int32 payload; Rust retains the enum FunctionRef parameter
and existing AttributeArgument::Int32. A bare integer signature would lose nominal
identity and is not an equivalent encoding. Reading data never executes constructors.

Both readers require the referenced declaration to be an enum, not merely a struct,
class or primitive provider. Nil, pseudo-type and non-enum references reject; the
existing prolog, payload, trailing-data and argument-count bounds remain. The bounded
profile still excludes imported enum arguments, named enum values and type/array
payloads. These are migration gaps, not new language restrictions. No runtime enum or
attribute API representation change, and no performance claim.

The Raven sample and C# authored fixture preserve a negative enum argument, inspect it
without invoking its failing constructor, and explicitly construct a different value
that returns 42 in both engines. .NET CustomAttributeData confirms nominal identity
and payload. [Evidence](../validation/cli-enum-attributes-20261121/README.md).
The full-core attempt gets past the previous argument guard and next rejects the
System.Character declaration; complete source-core execution is not yet qualified.

## Grapheme storage binding — 2026-11-21

The existing required #Nex feature 0x100 binding section now admits storage kind 0x80
for canonical System.Character. This neoCLR-specific kind is distinct from CLI
ELEMENT_TYPE_CHAR (0x03), which describes a UTF-16 code unit. The declaration remains
an ordinary sealed value TypeDef extending System.ValueType; signature uses retain
VALUETYPE plus its TypeDef token. The existing runtime Char stores an immutable UTF-8
extended grapheme cluster. No change to its value, normalization or object semantics.

The record keeps the existing token/u8-kind/u8-flags/u16-reserved layout. Flags and
reserved bytes must be zero for this kind; imported/memberless reference bindings
are not yet admitted for graphemes. At most ten distinct supported kinds can coexist.
A grapheme declaration has no fields or constructors; its ordinary supported methods
use existing ldobj/stobj and managed references. Rust projects its type token to Char
and Runtime representation. C# exposes NativeGrapheme=true, NativePrimitive=null and
unchanged value ancestry. No new feature bit is needed: earlier readers already reject
unknown kinds, avoiding silent reinterpretation.

The .NET comparison is at the metadata/storage boundary: ordinary TypeDef ancestry
and value tokens remain familiar, but mapping an arbitrary grapheme to CLI Char would
lose its UTF-8 payload and multi-scalar identity. The explicit binding costs an
extension-aware loader, preserving the established platform contract instead of
claiming ordinary CLR execution compatibility. Reuse the existing Character design
and [primitive-binding analysis](extended-cli-primitives.md); no performance claim.

[Evidence](../validation/cli-grapheme-20261121/README.md) covers C# authoring/readback,
Raven source-provider emission, interpreter Unicode values and native UTF-8 storage.
Malformed kinds, flags and reserved bytes reject. Full-source-core declaration
admission next stops at System.Text.EncodingError; imported providers, broader value
methods/interfaces and full core execution remain migration gaps.

## Nested declarations — 2026-11-21

Extended CLI authoring/readback now admits nongeneric nested classes and structs
using standard NestedClass table 0x29 and TypeDef ownership, with no new #Nex bit.
This follows [ECMA-335 II.22.32](https://ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
Ordinary CLASS/VALUETYPE signatures and field/constructor instructions remain unchanged.

The bounded profile supports NestedPublic/NestedAssembly, empty child namespaces and
at most 16 declaration levels. Readers reject invalid, duplicate, cyclic or excessive
ownership. The facade keeps the physical Module.Types list plus NestedTypes/DeclaringType
views. Runtime names retain existing dotted owner qualification; metadata origins retain
CLI Outer+Inner names and enclosing TypeDef tokens. Nested declarations inherit the
outer logical module rather than creating a namespace module for their owner name.
Runtime dotted-name collisions reject rather than alias distinct CLI identities; lifting
that restriction requires a later runtime identity change. Nested interfaces/enums,
generic nesting and imported nested references remain gaps. This is a prerequisite for
nominal union carriers, not complete union support. [Evidence](../validation/cli-nested-20261121/README.md).

## Value-type overrides — 2026-11-21

Extended CLI retains existing nongeneric value-type Object overrides as ordinary
MethodDef Virtual methods without NewSlot (public flags 0x46, optional HideBySig).
The C# writer/reader and Rust loader now admit that shape; new or abstract virtual
slots on structs remain rejected. No #Nex bit, instruction or native semantic change.
This follows the existing [Object override contract](../validation/cli-value-override-20261121/README.md)
and CLI reused-slot semantics; ordinary and extended images are compared on .NET,
including GetBaseDefinition identity. ValueType ancestry is unchanged.

Calls use ldloca and call with the existing managed receiver. Raven ToString and
GetHashCode overrides execute in both engines. Boxed/constrained call instructions
remain separate extended-body gaps; this slice does not qualify those flows merely
because the existing native runtime already supports value overrides. Readonly field
flags and union discriminator/payload storage also remain migration gaps. Actual
full-core and reduced-union emission now reach the nominal field-storage guard.

## Carrier field storage and addresses — 2026-11-21

Extended CLI now admits instance Byte fields and local nominal struct payloads alongside
existing Int32/class/interface/enum fields. Standard FIELD signatures encode Byte as
ELEMENT_TYPE_U1 and struct payloads as VALUETYPE TypeDef references. There is no new
#Nex record or carrier layout. This preserves Raven's existing byte discriminator and
nested case-value storage; complete nominal unions still require other mappings.

Standard ldflda (0x7c) now maps to the existing runtime FieldAddress instruction for
supported local mutable instance fields. Struct receivers must already be addressed;
class receivers retain object identity. The result is a managed reference to the exact
field type. Existing stfld truncates I4 to byte storage, and ldfld returns the I4 stack
form, matching ordinary .NET execution. Value payload copies remain independent under
nested address mutation. C# and Rust readers reject recursive inline layouts and bound
inline value traversal to fewer than 64 edges; references terminate traversal.

Readonly fields, imported fields, generic storage and other primitive field kinds remain
outside this bounded profile. Reduced Choice union emission now reaches the imported
instance-method guard. Full-core readiness is not implied.
[Executable comparison and evidence](../validation/cli-carrier-20261121/README.md).

## Scalar fields and floating stack adaptation — 2026-11-21

The existing scalar signature set now persists in mutable instance fields: Boolean,
SByte, Byte, Int16, UInt16, Int32, UInt32, Single, Double and String. Standard FIELD
signatures and stfld/ldfld are authoritative; no new #Nex bit or runtime type semantics.
C# and Rust readers retain exact field kinds and reject unsupported/void signatures.
Readonly/static storage and wider/native integer fields remain separate gaps.

Existing storage conversions preserve low-byte Boolean bits, signed/unsigned truncation
and Single rounding. CLI conv.u4 (0x6d) now persists for the admitted I4 input path,
including Raven uint casts. Wider/floating conv.u4 inputs remain unqualified.

Native validation exposed a Single/Double lowering mismatch. The adapter now promotes
Single loads/literals/results to Double and explicitly rounds Single consumers before
storage/calls/returns, using existing runtime conversions. This represents the CLI F
stack category consistently across engines without changing native Single contracts.
Both signed zero and infinity are included in the field comparison matrix. Other
floating opcodes and precision policies are not newly qualified by this slice.

String fields preserve existing non-null text storage. An attempted reference branch
on String was rejected by the existing authoring contract; nullable String/reference
flows remain a gap, not a newly defined divergence. Ordinary .NET compares scalar
storage and returned text. Full-core emission now reaches System.String declaration
admission. [Evidence](../validation/cli-scalar-fields-20261121/README.md).

## Owned String storage binding — 2026-11-21

Required #Nex storage-binding kind 0x0e now designates canonical System.String,
reusing the CLI String element-kind number. The record keeps its existing TypeDef
index, kind, flags and reserved fields; String requires flags/reserved zero. The
binding table now permits eleven distinct kinds including graphemes. Older readers
reject the new kind. No native runtime semantics or String ABI changes.

String retains ordinary class metadata and a System.Object base, not ValueType.
Signatures can use the existing STRING form or the bound CLASS TypeDef. The runtime
projection uses intrinsic String storage and a direct receiver; its record-reference
flag stays false, as in native metadata. That flag does not redefine CLI ancestry.
C# readback retains NativePrimitive.String and IsValueType false. Canonical identity,
base and no-record-storage constraints are validated. References and constructors
remain outside this initial extended profile; direct local instance calls execute.

This ports the existing [String storage contract](../string-storage-design.md), which
uses UTF-8 rather than CLR UTF-16. It does not make an application-defined CLI class
named System.String executable as the CLR intrinsic. No ordinary-.NET execution claim
is made for the storage binding. The tested Raven owner uses existing bootstrap
ownership and m_value source lowering; no compiler source changes.
Full-core admission next reports generic TaskRunWork<T>.
[Evidence](../validation/cli-string-binding-20261121/README.md).

## Nominal static method imports — 2026-11-21

Imported public nongeneric static methods on top-level classes/structs now use standard
TypeRef (AssemblyRef ResolutionScope) and TypeRef-owned MemberRef rows. Their signature
uses the ordinary static default calling convention. This follows the existing CLI
[MemberReference parent/signature model](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.memberreference?view=net-10.0);
no new #Nex relationship or reserved parent tag is needed for nominal members. The
reserved AssemblyRef parent remains specific to namespace/global functions.

The C# facade resolves these imports with an explicit exact-identity resolver, public
owner/member checks and complete supported signatures including results. Runtime lowering
retains the scoped nominal owner and extends the existing FunctionImport contract to
nongeneric static members: namespace is empty, module/revision and expected result stay
mandatory. Existing overload parameters and owner matching remain authoritative. Private
methods and return mismatches reject before execution. No native serialized field shape
changes; old readers that only accept ownerless import contracts reject the new use.

This admits existing supported signatures, not arbitrary external nominal signature
types. Instance/virtual calls, imported constructors, generic/interface/nested owners,
inherited lookup and imported nominal parameter/result types remain gaps. The first
reduced-union import was identified as static System.String.Concat; earlier evidence
called this an instance-import blocker too broadly. With static ownership admitted,
Choice now rejects the external System.Object signature. The last full-core run remains
blocked at TaskRunWork<T> (see preceding String evidence); it was not repeated here.
[Comparison, Raven consumers and validation](../validation/cli-static-import-20261121/README.md).

## Core Object signatures (development, 2026-11-21)

`AssemblyBuilder.CoreObjectType` now persists through `WriteExtendedCliAssembly`
as standard CLI `OBJECT` (0x1c). The writer retains one explicitly scoped
System.Object TypeRef; the C# and Rust readers reconstruct that nominal identity,
rejecting missing or ambiguous Object references. This does not infer the host core.
`MethodBuilder.CastReference` also accepts that external core Object as a castclass
target. Linking still validates the dependency and selected Object root.

The tested Raven sample passes a Cell through Object parameters and an Object return,
then returns 42 in both engines. C# authoring verifies the exact signature bytes and
object/null identity on .NET. External non-core nominal signatures, Object instance
imports, boxing and isinst are not newly enabled by this slice. Source-owned Object
short-form signatures require further work; existing local nominal encoding remains.

ECMA-335 II.23.2.16 requires the short OBJECT form rather than CLASS plus a
System.Object token. [Primary specification](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
The explicit TypeRef is the bounded profile's scope anchor; #Nex does not gain a new
record or feature bit. Runtime representation and Raven semantics are unchanged.
The reduced Choice union now reaches unsupported reference.test (isinst), advancing
past its Object signature. The last full-core generic TaskRunWork<T> blocker is
unchanged and was not rerun. [Evidence](../validation/cli-object-20261121/README.md).

## Reference type tests (development, 2026-11-21)

`MethodBuilder.Emit(OpCode.Isinst, SignatureType)` now persists as standard CLI
isinst (0x75) in extended bodies. Local classes/interfaces, explicitly scoped core
Object and intrinsic String are admitted. String castclass uses the same type-token
mapping. The decoder exposes `Operation.IsInstance(u32)` and validates complete,
non-nil TypeDef/TypeRef/TypeSpec token operands; target admission is the loader's job.
The current loader rejects structural TypeSpec and boxed-value isinst targets.

Compatible references retain identity; mismatch and null return null. This reuses
the existing runtime IsInstance operation in both engines, without changing Raven
pattern semantics. A tested Raven sample combines class and String matches/misses;
C# authoring additionally compares null and reference identity on ordinary and extended
.NET execution. Nullable method annotations remain a separate persistence gap.

[Microsoft's isinst contract](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.isinst?view=net-10.0)
specifies reference-or-null results, not a Boolean stack result. No #Nex change is
needed. String uses the existing UTF-8 intrinsic representation rather than CLR
UTF-16 storage. The reduced Choice union advances to imported String.Replace instance
ownership; boxed-value tests remain unqualified rather than a new semantic restriction.
[Evidence](../validation/cli-isinst-20261121/README.md).

## Direct imported instance calls (development, 2026-11-21)

`WriteExtendedCliAssembly` now emits nongeneric reference-instance imports using
ordinary TypeRef-owned MemberRefs with HASTHIS (0x20). `MemberReference.ResolveMethod`
compares instance/static shape in addition to exact assembly identity, public access,
name and complete signature. `FunctionImport` retains its existing serialized fields;
FunctionRef carries owner and instance shape. Direct call consumes the receiver before
arguments; imported core base constructors retain their separate validation.

Intrinsic String receivers use existing runtime String storage, while the exact
provider identity remains on FunctionImport. A separate Raven consumer selects the
existing source-owned String provider with the explicit bootstrap ownership manifest.
The C# and Raven provider/consumer pairs return 42 in both engines. No Raven compiler
source, Runtime Contract settings or instruction semantics changed.

Imported constructors, value receivers, callvirt, interface/generic/nested owners,
inherited member lookup and general imported nominal signatures remain gaps. The
String binding remains neoCLR's UTF-8 contract, not a CLR application-defined String;
these fixtures do not claim ordinary .NET execution of that runtime designation.

The encoding reuses ECMA-335 II.23.2.1 method-reference HASTHIS and III call receiver
ordering; no new #Nex record is introduced. See the
[primary specification](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
Reduced Choice now advances past String.Replace to an unsupported System.Character
isinst target. Full-core generic TaskRunWork<T> admission remains unchanged.
[Evidence](../validation/cli-instance-import-20261121/README.md).

## Local value boxing (development, 2026-11-21)

`WriteExtendedCliAssembly` now emits `MethodBuilder.Emit` Box, Isinst and UnboxAny
for supported local nominal value types using standard CLI 0x8c, 0x75 and 0xa5
instructions with TypeDef operands. `cil::Operation` exposes BoxValue(u32) and
UnboxAny(u32); token shape/truncation is checked by the decoder, and the loader
validates local value storage and an explicit unambiguous Object reference.

Boxing copies the value into an object; a successful value-target isinst retains
the box as an Object reference, while mismatch/null yields null. UnboxAny extracts
a value copy. Raven and C# fixtures verify that mutating the extracted copy does not
change the boxed payload. Runtime instructions and exception-free failure semantics
are unchanged. No new #Nex encoding is needed.

Imported value targets (including Character), structural/generic targets, unbox
managed addresses and reference-target unbox.any remain persistence gaps. Existing
local storage bindings and Object/ValueType ancestry remain intact. The loader does
not infer an imported Character's grapheme representation from its name: dependency
classification must accompany the later imported-value slice.

The value-copy behavior follows the standard
[box](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.box?view=net-10.0)
and [unbox.any](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.unbox_any?view=net-10.0)
contracts. The existing terminal-failure model is retained instead of adding CLR
exceptions. Local definitions supply value classification before lowering. Imported
TypeRefs do not contain that classification; resolving their declarations/storage
bindings is still needed, rather than encoding a new semantic rule from a type name.
[Evidence](../validation/cli-local-value-boxing-20261121/README.md).

## Imported value resolution audit — 2026-11-21

The [declaration-first loading plan](extended-cli-imported-values.md) records the
reproduced ordinary-struct/grapheme import gap and the next implementation boundary.
It allocates no new wire flag and does not claim imported-value execution support.

## Deferred nominal bodies — 2026-11-21

The internal nominal reader now separates declaration/signature collection from
method-body lowering. Public decode performs both phases, so executable admission
is unchanged. The prepared stage retains its original image and heap references;
no wire extension, public API or source-language semantic change is introduced.
See the [imported-value loading plan](extended-cli-imported-values.md) for implemented
bounds and the still-pending dependency declaration context.

## Opaque memory-view declarations and generic properties (2026-11-21)

Required #Nex feature `0x200` appends the counted eight-byte records above after the
primitive bindings, when present. It binds each canonical ``System.Slice`1``,
``System.ReadOnlySlice`1``, ``System.Memory`1`` or ``System.ReadOnlyMemory`1`` TypeDef to
its existing runtime memory-view kind. Tokens and kinds must be unique, in range,
and disjoint from primitive storage bindings. Flags/reserved bytes are zero.
The type must be a fieldless, unconstrained, invariant, top-level generic value type
with one parameter, ValueType ancestry, no interfaces and no constructors.
Unknown/contradictory bindings reject; readers cannot silently ignore this feature.

Ordinary TypeDef/GenericParam/GENERICINST, Property/PropertyMap/MethodSemantics,
VAR signatures and CLI call/default-initialization instructions remain authoritative.
Property value and index types now use the declaring type's parameter scope, with
accessor contracts checked as before. No new IL instruction is introduced.
The C# snapshot exposes `TypeDefinition.MemoryView` and preserves the exact image.

The explicit marker preserves neoCLR's existing opaque representation and borrowing
rules; it is not inferred from a name. In the internal runtime model these types retain
the existing implicit value ancestry (no explicit record base), while the persisted
TypeDef retains ValueType. Borrowed fields/escapes remain invalid. Default persistent
views produce the opaque runtime value, not an empty ordinary record.

.NET offers the analogous borrowed Span/ReadOnlySpan and persistent Memory/ReadOnlyMemory
contracts ([Microsoft overview](https://learn.microsoft.com/en-us/dotnet/standard/memory-and-spans/)).
neoCLR's existing contract differs in its opaque managed-view representation and explicit
runtime lifetime checks. Encoding that contract as a required binding preserves it
without inventing CLI fields/layout. The cost is that ordinary CLI tools can inspect
the nominal tables but cannot execute these views with correct storage semantics.
This is a persistence port, not broader ref-struct or .NET Span interoperability.

All four authored byte-view defaults and generic accessors execute in both engines;
the interpreter also verifies opaque persistent return values and borrowed-field rejection.
Raven generic property/indexer/static accessor consumers execute in both engines.
Native Int32-view execution still rejects under its pre-existing byte-view profile.
Raven source-core view declarations advance the full-core writer past ReadOnlySlice<T>,
but complete view bodies/imports remain unqualified. The fresh 263-source full-core
build now stops at the function-valued `FunctionEqualityComparer<T>.equal` field.
[Evidence](../validation/cli-memory-view-declarations-20261121/README.md).

## Callable instance fields and owner-scoped invocation (2026-11-21)

Ordinary FIELD signatures now admit the existing structural function expression
(`0x53`), including VAR components scoped to the declaring generic type. No new
feature bit, table or IL instruction is added: required feature 0x20 already covers
callable signatures. FieldDef/TypeSpec-owned field MemberRef identity and standard
ldfld/stfld/ldflda behavior remain unchanged. Function values occupy their existing
runtime storage; their parameter/return types do not become inline field layouts.

Function TypeSpecs and their Invoke MemberRefs can carry owner VARs. Detached rows
are parsed within the existing 32-parameter bound, then every executable use is checked
against the actual caller's owner arguments. A nongeneric caller cannot use an open
Invoke MemberRef. Field signatures validate against the declaration's exact arity;
Invoke signatures must still match the complete TypeSpec shape. C# snapshots expose
the formal function parameter/result types and preserve exact image bytes; executable
body scope checking remains the runtime loader's responsibility.

This follows CLI Field/MemberRef and callvirt mechanics while retaining neoCLR's
structural callable type expression. The ordinary writer maps the same authoring graph
to .NET Func types; class/struct storage and invocation agree on .NET. The deliberate
structural signature extension remains necessary; ordinary .NET cannot directly load
that expression. No callback identity, capture, initialization, fault or GC semantics
are redesigned. Closed receiver/captured-lambda binding, generic method binding and
readonly fields remain separate persistence gaps.

Authored generic class/struct constructor/read/return/invocation controls and Raven's
callback-box constructor/replacement/return/invocation sample run in both engines.
Malformed field VAR scope, callable convention and an open Invoke used outside a
generic caller reject. The 263-source full-core build advances past
FunctionEqualityComparer<T>.equal/hash and now stops at the Int64 StoredTicks field
in System.Time.Instant. Full class-library/default-format qualification is still open.
[Evidence](../validation/cli-callable-fields-20261121/README.md).

## Wide integer persistence — 2026-11-21

Extended CLI now retains Int64/UInt64 signatures (ELEMENT_TYPE_I8/U8, 0x0a/0x0b),
instance fields, locals, arguments and results. Both use the CLI I8 evaluation category;
unsigned typed storage retains the full bits. Standard ldc.i8, conv.i8/u8, integer
conversions from I4/I8, arithmetic, bitwise operations, comparisons and branches map
to existing runtime operations. Shift counts remain I4 while the shifted value may
be I4 or I8. div.un/rem.un/shr.un are admitted for both widths. Mixed-width binary
operands and noninteger shift counts reject. Switch remains I4.

Existing required #Nex 0x100 primitive bindings add kinds 10/11 for System.Int64/UInt64;
Object/ValueType ancestry and Runtime representation are unchanged. No new feature
bit, instruction or source semantic is introduced. Older bounded readers may reject
these previously unsupported kinds. Native-sized integers, float/integer conversions,
wide Constant-table fields, imported generic owners and full-core execution remain gaps.

Raven's six wide-value entries and three authored .NET controls pass interpreter and
native ARM64. The exact authored PE also executes on .NET. Runtime Contract settings
are unchanged; compiler source remains 5cadb9164 on unified main, with the refreshed
metadata writer DLL. Full core (all 263 sources) now stops at
System.Collections.HashSet<T>.comparer field storage, after passing Instant.StoredTicks.
See neoCLR docs/validation/cli-wide-integers-20261121 for validation and reproduction.

## Constructed generic instance-field storage — 2026-11-21

Extended CLI field signatures now admit existing local GENERICINST expressions,
including nested constructed types and owner-scoped VAR arguments. They use ordinary
FIELD/GENERICINST/CLASS/VALUETYPE encodings and existing field instructions/MemberRefs.
The writer and runtime field whitelists now match the already-supported signature
parser and C# reader facade. No new #Nex feature, runtime layout, instruction or Raven
semantic is introduced. Definition ownership, generic arity, class/value category and
VAR scope remain checked; malformed signatures reject in both readers.

Raven class and struct storage, replacement and nested Box<T> consumers execute in
both engines. An authored constructed-field program also runs directly from the same
PE on .NET; exact snapshot and ReferencedGenericInstance inspection preserve the
formal argument. This follows ECMA-335 constructed field signatures, reusing the
existing generic declaration/call research and implementation.

The fresh all-263-source core attempt advances past HashSet<T>.comparer and now stops
at readonly System.Range.start (field flags 0x21). This proves writer progress only;
complete core execution, readonly storage, imported generic definitions and the
format-default switch remain open. Raven compiler source remains 5cadb9164 on unified
main with a refreshed metadata writer DLL; Runtime Contract configuration is unchanged.
Validation: neoCLR docs/validation/cli-constructed-storage-20261121.

## Readonly instance-field persistence — 2026-11-21

Extended CLI now accepts the ordinary FieldAttributes.InitOnly bit (0x20) alongside
existing instance access flags. The C# facade retains Attributes and exact snapshots;
the runtime retains the bit in field_readonly provenance. No extension bit, instruction,
layout or language semantic changes. Other unsupported field flags still reject.

Existing runtime verification permits initialization by the declaring constructor,
rejects later direct stores, and propagates readonly managed addresses. Existing
associated init-accessor privileges remain unchanged; this slice does not add init
accessor metadata or static-field support. The .NET comparison uses valid constructor
initialization and reflection IsInitOnly on the exact emitted PE. Rejection of invalid
stores is a neoCLR verification check, not a claim that .NET JIT execution verifies
arbitrary invalid IL. These are the existing ECMA initonly mechanics and neoCLR access
rules, now retained by extended persistence.

Raven generic class, struct and readonly contained-struct reads return 42 in both
engines. An authored readonly constructor program also returns 42 on .NET. A patched
post-construction store is rejected by the runtime verifier; the C# snapshot reader
preserves its body without claiming executable validation. Existing readonly-address
regressions pass. Runtime Contract configuration and Raven compiler source (5cadb9164
on unified main) are unchanged; the compiler uses the refreshed metadata DLL.

Full core includes all 263 sources and now passes System.Range.start/end before
stopping at the System.Collections.KeyValuePair<K,V> record-struct declaration profile.
Full-library/default-format qualification remains open. Evidence: neoCLR
docs/validation/cli-readonly-fields-20261121.

## Init-only setter return modifiers — 2026-11-21

Extended CLI now persists an initialization-only setter as an ordinary instance
method whose Void return has required modifier 0x1f referencing an AssemblyRef-scoped
System.Runtime.CompilerServices.IsExternalInit TypeRef. Property/MethodSemantics
remain authoritative. No #Nex flag or new instruction is used. This follows the
existing ordinary CLI writer's .NET IsExternalInit encoding; it is not a custom
attribute or an object-initialization runtime barrier.

Both readers require a recognized required marker on an instance Void setter associated
with a property. Optional, unknown and non-Void modifiers reject. Constructed setter
MemberRefs retain the same modifier as their declaration; omission/mismatch rejects.
The public snapshot exposes PropertyDefinition.IsInitOnly and retains exact bytes.
Runtime Property.init_only preserves the existing associated-accessor privilege to
write declaring readonly fields. Call sites remain ordinary calls; Raven's existing
source assignment rules are unchanged. General custom modifiers, locally defined
marker types, imported init setters and static/init-accessor extensions remain outside
this bounded profile.

A Raven generic class and struct with explicit init-accessor bodies compile and execute
reads in both engines. An authored generic constructor invokes its init setter through
an open constructed MemberRef, initializes readonly backing storage, and returns 42
in both engines and .NET from the exact same PE. Four malformed modifier controls
reject in both readers. The tiny Raven constructor-to-init-property assignment probe
was rejected by the current compiler (RAV0200); this slice preserves that behavior and
does not claim Raven constructor assignment or full record qualification.

The fresh all-263-source full-core attempt reports System.IO.StreamWriter.buffer array
field storage. As established by the gate audit, first-error ordering does not prove
that all other declarations pass. Generic constraints, array storage, complete core
and the format-default change remain open. Compiler source is 5cadb9164 on unified
main with a refreshed metadata DLL; Runtime Contracts are unchanged. Evidence:
neoCLR docs/validation/cli-init-setters-20261121.

## Vector-array fields and executable operations — 2026-11-21

Extended CLI now admits SZARRAY (0x1d) instance fields, including owner-scoped element
parameters and jagged arrays. Mutable/InitOnly flags retain existing field semantics;
readonly fields do not freeze the referenced array's contents. Existing nominal
Array<T> views and structural runtime arrays are unchanged.

The writer emits standard newarr (0x8d), typed ldelem (0xa3) and typed stelem (0xa4).
Element operands use existing nominal/constructed/VAR tokens or ordinary scalar
TypeSpecs; both readers now admit the already-supported scalar signature encodings
as TypeSpecs. Runtime admission validates element tokens even in unreachable code,
requires I4 lengths/indices, and preserves existing element-storage checks and I4/I8/F
stack normalization. Literal-null array operands use the existing typed null lowering.
These operations map to existing runtime instructions; no execution-engine semantics,
new opcode or #Nex bit is added. Older bounded readers may reject scalar TypeSpecs.

Raven generic class fields, readonly struct fields, replacement, generic element
loads, jagged arrays and shared array contents execute in both engines. An authored
program's exact PE also executes on .NET, with matching zero initialization and
out-of-range/null behavior (terminal neoCLR faults rather than exceptions). Malformed
Void element storage and nil element tokens reject; the decoder checks token lengths.

This does not qualify every array instruction: ldlen/native-sized counts, ldelema,
specialized ldelem/stelem forms and open array TypeSpecs containing VAR remain gaps.
General array covariance and additional element categories are not redefined or newly
qualified. Compiler source and Runtime Contracts remain unchanged (source 5cadb9164
on unified main with refreshed metadata DLL). Full core includes all 263 sources;
this attempt reports System.String declaration admission. First-error ordering does
not prove other gates are closed. Constraints and full-library/default-format gates
remain open. Evidence: neoCLR docs/validation/cli-array-fields-20261121.

## Argument stores and intrinsic String constructors — 2026-11-21

Extended CLI now persists standard starg (0xfe0b), and decodes both starg and starg.s
(0x10). The operand is a zero-based argument slot including an instance receiver.
Admission validates index bounds, applies existing CLI stack/storage conversions, and
lowers to the existing StoreArg instruction. Invalid indices reject even in unreachable
code; truncated operands reject in the decoder. Existing managed-reference and
constructor receiver restrictions remain runtime-verifier responsibilities.

Explicit executable String bindings may now declare ordinary instance constructors.
Other primitive constructors, primitive-reference constructors and type initializers
remain unsupported. String retains Object ancestry, intrinsic text storage and its
existing receiver-slot initialization contract: Raven's m_value assignment emits
starg 0 plus removal of the old receiver. The direct fieldless Object base-constructor
call is admitted under the existing intrinsic String rule. No record field is added,
no Object/ValueType classification changes, and no runtime engine implementation changes.

This is a deliberate existing neoCLR representation: its UTF-8 String constructor
updates the runtime receiver slot, and native codegen projects the verified body to a
private factory. Ordinary CLI starg semantics are compared with .NET on a separate
exact-PE argument-store control. We do not claim that a custom fieldless CLR class
named System.String has this intrinsic constructor behavior. Chained String constructors
remain outside the existing native factory projection and are not newly qualified.

The Raven bootstrap sample compiles with explicit String ownership, executes StringMain
in both engines, and preserves decomposed Unicode/emoji in interpreter Roundtrip checks.
Authored String metadata round-trips exactly; ordinary long/short starg controls execute
in both engines. All 79 nominal tests, 203 C# metadata groups and decoder/API checks pass.
Compiler source remains 5cadb9164 on unified main; Runtime Contract semantics are unchanged.
The full 263-source attempt now reports System.Runtime.Value declaration admission;
first-error ordering does not establish completion of other gates. Constraints,
remaining bodies/imports and full-library/default-format qualification remain open.
Evidence: neoCLR docs/validation/cli-string-construction-20261121.

## Runtime Value storage binding — 2026-11-21

Required #Nex feature 0x100 now admits storage kind 0x81 for the fieldless,
nongeneric System.Runtime.Value declaration. Existing flags distinguish executable
owners (0) from memberless references (1); reserved bits, mismatched canonical names
and constructors reject. The maximum binding count is fourteen. Older readers reject
the unknown kind. Value retains its ValueType/Object ancestry and runtime erased
storage; this is not a new CLI primitive or an Object conversion.

Signatures use ordinary VALUETYPE TypeDef tokens through the attached nominal type.
SetNativePrimitive(PrimitiveType.Value) marks storage; PrimitiveType.Value is not an
implicit SignatureType. Existing default initialization, parameters, returns and
instance fields retain carrier storage. Both readers preserve the binding and the
public immutable snapshot round-trips exactly. Native projection now retains
System.Runtime ownership for Value methods rather than incorrectly moving them to
System. Runtime carrier semantics and Raven emission are unchanged.

Raven's explicit bootstrap ownership sample executes defaults and field round-trips
in both engines. Interpreter tests additionally pass nonempty host-created carriers
through Echo and reject bare unwrapped values. The ordinary CLR control validates
nominal struct default flow only, not neoCLR's erased carrier representation.
Extended packing/unpacking opcodes, generic Value APIs and imported ownership are
not qualified by this slice. The full 263-source core attempt reports System.IntPtr
admission first; ordering does not prove other constraints or declarations pass.
Compiler source remains Raven main 5cadb9164 with the refreshed metadata library;
Runtime Contract settings are unchanged. This replaces persistence admission only,
not the temporary bootstrap ownership contract. Full-core/default-format gates stay
open. Evidence: neoCLR docs/validation/cli-value-binding-20261121.

## Native integers in extended CLI — 2026-11-21

Native-integer signatures use standard ELEMENT_TYPE_I (0x18) and ELEMENT_TYPE_U
(0x19), including fields and scalar TypeSpecs. Existing #Nex required feature 0x100
uses the same storage-kind values for explicit System.IntPtr/System.UIntPtr bindings;
the maximum binding count is now sixteen. Canonical names, fieldless declarations,
ValueType ancestry and owner/reference rules remain unchanged. Unknown binding kinds
reject in older readers. No new public type or primitive opcode is invented.

Standard conv.i (0xd3) and conv.u (0xe0) accept admitted I4/I8/native integer inputs.
UIntPtr loads normalize to the common CLI native-integer stack category; consumers
restore unsigned storage at fields, locals, arguments and returns. Opcode signedness
governs widening, comparisons, division and right shift. Same-category native arithmetic,
bitwise operations, comparisons, integer branches and I4-count shifts now pass the existing runtime
operations. Host authoring and native backend admission gaps for these operations are
closed; native backend instructions already implement target-width integer operations.

This follows ECMA-335 II.23.2 signatures and III.3.27 conversion semantics:
[ECMA-335 sixth edition](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
Native-width storage is distinct from a typed unmanaged pointer. The author is
considering Ptr<T> for address-facing APIs; this persistence work preserves current
IntPtr/UIntPtr semantics and does not decide that API migration.

Raven source main 5cadb9164 emits the tested native field/conversion flows without
compiler changes or Runtime Contract changes. Direct native-integer arithmetic syntax
is not accepted by the current Raven frontend, so arithmetic is tested through authored
CLI controls instead of inventing language behavior. Twenty authored probes agree
with .NET; three Raven entry points execute in both neoCLR engines. Interpreter Echo
also preserves UIntPtr zero, 42 and usize::MAX through struct storage and return.
Validation is on 64-bit macOS ARM64, not a 32-bit qualification. Mixed I8/native operands
reject. The scalar-signature rejection test now uses an incomplete pointer signature,
not an admitted integer type whose method body would fail for a different reason.

Mixed I4/native arithmetic, native shift counts, floating/native conversions, unmanaged
pointer signatures and broader full-core imports/bodies remain gaps. The 263-source
final full-core attempt reports System.Console.inputReader storage admission first;
an earlier attempt reported generic .Ok`1 admission. Diagnostic ordering does not
prove that other declarations or constraints pass. The extended format is
still opt-in. Evidence: neoCLR docs/validation/cli-native-integers-20261121.

## Static storage and type initializers — 2026-11-21

Ordinary FieldDef Static (0x10) and InitOnly (0x20) flags now persist stored static
fields, independently from instance fields and literals. Standard ldsfld (0x7e) and
stsfld (0x80) use FieldDef or existing local constructed-owner MemberRef operands.
Both readers preserve flags; runtime admission checks opcode/static-category agreement,
including unreachable instructions. Static indices are independent of instance layout.
Inherited instance offsets exclude static and literal rows. Original FieldDef tokens
remain in metadata order; instance access/readonly arrays retain their existing scope.

The ordinary private static parameterless void .cctor (SpecialName/RTSpecialName,
optional HideBySig) is admitted on supported nominal owners. The TypeDef BeforeFieldInit
flag retains its existing meaning. Native engines already implement initialization;
this slice does not change timing, lifetime, synchronization, reentrancy or failure
semantics. See [the existing .NET comparison and runtime contract](readonly-fields.md).
Only the exact owning initializer may write readonly static storage; ordinary calls
must not invoke initializers directly. Existing verifier rules remain authoritative.
Intrinsic primitive/enum owners still cannot acquire initializers or record storage.

Raven main source 5cadb9164 emits the tested fields, explicit initializer and generic
static accesses unchanged. No Runtime Contract or source semantic changes. Both engines
execute State.Read twice with one initialization and separate Cache<int>/Cache<string>
storage. The interpreter invokes each entry twice to check existing invocation lifetime.
The synthetic core fixture now provides canonical Int32/String identities required for
closed static keys; it is not a new relaxation of runtime identity checking.
Authored controls agree with .NET on initialization and derived instance layout despite
base static fields. Malformed field opcodes, public initializers and unauthorized readonly stores reject.

Static field addresses (ldsflda), imported static fields, structural storage beyond
already admitted field kinds and broader generic/core bodies remain unqualified. The
full 263-source core attempt now reports System.Void declaration admission first;
first-error order does not establish that all other declarations pass. The extended
format remains opt-in. Evidence: neoCLR docs/validation/cli-static-storage-20261121.

## Terminal failure mapping — 2026-11-21

neoCLR `fail(message)` now persists as standard `ldstr` (0x72 with a #US token) followed
by `throw` (0x7a). The author selected reuse of throw with neoCLR terminal semantics;
no new opcode or #Nex feature is allocated. The loader recognizes the adjacent literal
pair at an empty-stack boundary and restores the existing Fault(message) instruction.
Branch/switch entry into the pair, nonstring throws and nonempty stacks reject.

This is a deliberate divergence from CLR exception dispatch: no exception instance,
catch or rethrow is implied. Existing finally restrictions remain. Arbitrary computed
throw operands are outside this bounded persistence profile. Standard IL tools can decode
the instruction stream, but an unmodified CLR cannot execute this string-throw contract.
See [comparison, sample and evidence](../validation/cli-terminal-failure-20261121/README.md).

## Explicit nullable reference annotations — 2026-11-21

Standard Param rows (sequence zero for the result) and CustomAttribute rows now preserve
explicit NullableAttribute byte/byte[] flags. Attribute constructors are core-scoped
TypeRef/MemberRef metadata, with normal prolog, fixed argument and zero named-argument
count. No #Nex feature or signature code. Both readers restore the existing callable
annotation view without executing constructors. Flags remain 0/1/2 and vectors are bounded
to 4096; malformed payloads/duplicates reject. Missing annotation is not a non-null claim.
See [contract and evidence](../validation/cli-nullable-20261121/README.md).

## Method-scoped type operands — 2026-11-21

TypeSpec now admits bare MVAR (0x1e plus the method-parameter ordinal), alongside the
existing VAR representation. No extension bit. Declarations retain the open expression;
executable operand use validates the referencing method/owner scope before lowering.
ldtoken uses that scoped expression. Generic typeof and structural instantiations retain
the existing runtime type identity contract. Nested MVAR compositions and Value-operation
encodings remain separate gaps. [Evidence](../validation/cli-method-typespec-20261121/README.md).

## Existing erased Value operations — 2026-11-21

Required #Nex bit `0x800` enables `value.pack` (`F0`), `value.is` (`F1`) and `value.unpack`
(`F2`). Each carries a non-nil four-byte TypeDef/TypeRef/TypeSpec token. These are neoCLR
assignments in ECMA-335's experimental opcode range, not standard CIL instructions.
Generic operands use the existing MVAR TypeSpec support and are validated in method scope.
The loader restores existing Value instructions; exact-type semantics, scalar storage
conversion, copying and mismatch faults remain unchanged. Standard box/unbox.any retain
their separate Object semantics. No array encoding or semantics change is involved.

Ordinary decoder use and missing required feature bits reject these bytes. C# metadata
inspection preserves bodies; runtime admission verifies executable operands/stack flow.
[Comparison and qualification](../validation/cli-value-operations-20261121/README.md).

### Structural tuple field reads — 2026-11-21

Existing LoadTupleElement authoring now writes standard ldfld with a field MemberRef
whose parent is the structural tuple TypeSpec. Item1, Item2, etc. are canonical
one-based positional member names; the FIELD signature must match that element.
Source tuple names remain in the TypeSpec and do not change tuple identity.
Both readers validate the field position/signature. The runtime lowers to its
existing tuple Field operation with normal CLI stack adaptation.

This reuses ECMA table and instruction framing; structural TypeSpec ownership is
neoCLR-specific and is not executable by an unmodified CLR. No new opcode or feature
bit is needed beyond the existing structural tuple signature feature. Tuple writes,
addresses and construction remain separate persistence work; stfld is not repurposed
to return an updated tuple. Invalid positional names/signatures are rejected.

Raven needs no compiler source or Runtime Contract change. Rebuild its metadata DLL.
The named-tuple sample and authored default-tuple consumer execute in both engines;
interpreter calls with distinct nonzero elements additionally verify index selection.
Full-core passes tuple.load and reaches the parameter-array marker on
System.Runtime.Reflection.TypeReflectionExtensions.CreateInstance. Full-core execution
and the default-format switch remain unqualified.

### Local explicit interface implementations — 2026-11-21

Extended persistence now emits standard MethodImpl rows linking a private concrete
body to its local nongeneric interface MethodDef declaration. Dotted implementation
names are accepted only for explicitly mapped bodies. Existing Private, Final,
Virtual and NewSlot flags retain normal CLI meaning. InterfaceImpl relationships
remain authoritative; both readers validate ownership, signature and implemented
interface membership, and reject duplicate slot mappings. C# inspection exposes
the existing ExplicitInterfaceImplementations collection and snapshot roundtrips
retain the table. The runtime lowers to its existing explicit dispatch mapping.

Authored CLR controls and Raven consumers distinguish two interfaces with a
same-named method, each backed by a different private implementation. No compiler
source, Runtime Contract or runtime dispatch redesign is needed. Rebuild the
metadata DLL beside Raven. This slice admits local MethodDef declarations; imported
or constructed generic interface declarations through MemberRef and static mappings
remain separate persistence work, not new language restrictions.

Full source-core emission passes MemoryStream.SyncInputStream.Read and reaches the
existing callable-binding restriction requiring a nongeneric global static target.
This is emission progress, not full-core execution qualification. The default-format
switch remains open. See neoCLR docs/validation/cli-explicit-methods-20261121/README.md.

### Method-owned annotations (2026-11-21)

Standard CustomAttribute table 0x0c now accepts MethodDef HasCustomAttribute parents
(tag 0, nonzero existing row). No new stream record, flag or opcode is introduced.
Both readers preserve data on method/function definitions, using the already supported
constructor and blob forms. This follows ECMA-335 II.22.10, reusing the existing
attribute research and .NET CustomAttributeData controls. Arbitrary attribute argument
kinds and other member owners remain gaps, not changed language semantics.

### Structural function categories on generic parameters (2026-11-21)

Required feature `0x1000` appends a function-constraint section after all existing
#Nex declaration sections: a little-endian u32 count (1..4096), followed by that many
u32 GenericParam metadata tokens (`0x2a`, nonnil existing rows, no duplicates). Each
entry restores the existing `FunctionType` category on its type or method parameter.
No structural signature is duplicated: concrete function shapes remain TypeSpecs.
GenericParam flags keep ordinary variance/category meanings. Function-category entries
cannot combine with ordinary category flags or GenericParamConstraint nominal bounds;
existing interface variance remains independent. Readers reject malformed entries,
unmarked trailing sections and unknown required features.

This is a persistence extension for an existing runtime constraint, not a new type
system rule. Copying neoCLR's internal FunctionType value (32) into GenericParam flags
would conflict with [.NET AllowByRefLike](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.genericparameterattributes?view=net-10.0).
A custom attribute could preserve annotation data but would not require unaware readers
to enforce the constraint. The required #Nex entry preserves ordinary table structure
and makes compatibility failure explicit. Cost: tools must understand the extension
to enforce the function-only category; ordinary .NET cannot execute this contract as
an unconstrained generic. Prior readers reject the required feature rather than silently
weakening the bound. Dependent function signatures and result projections remain separate
gaps, while the existing native representation and validation are unchanged.

### Constructed value isinst operands (2026-11-21)

The writer now emits standard isinst with a GENERICINST TypeSpec for local constructed
value types. This follows the existing CLI boxed-value test semantics and needs no
#Nex extension: matching retains box identity; null/mismatching generic arguments
produce null. The existing loader resolves value storage and the runtime checks the
constructed nominal identity. CLR controls and Raven open-owner patterns validate
this persistence expansion. Castclass value targets remain rejected. Imported generic
value targets and other structural type-test operands are not qualified by this slice.

### Open function result projections (2026-11-21)

Required feature `0x2000` enables signature byte `0x55`, immediately followed by one
VAR or MVAR signature. The operand retains its ordinary declaring-type/method scope.
This is the existing `ReturnType<T>` type expression, not a nominal generic instance;
known concrete function results reduce before persistence. The feature adds no stream
payload. It composes recursively with supported signatures and standalone TypeSpecs.
Depth limits apply; invalid operand kinds, missing features and out-of-scope ordinals
are rejected. Runtime semantic verification requires the operand's function constraint.

The C# facade projects to existing FunctionReturn signature/type-info views. The runtime
reader constructs existing Type::FunctionReturn nodes and marks its internal module as
native format 6, leaving the PE/CLI version unchanged. Function TypeSpecs admit contextual
MVAR operands, including nested result projections, with use-site scope validation.
This extension is necessary because CLI generics do not express structural function
result projection. Nominal carriers or erasure would lose dependency/type identity;
the cost is explicit reader support. Older readers reject the required feature.
Whole-signature dependent methods are a separate contract and remain outside this slice.

### Nominal generic method bounds (2026-11-21)

GenericParamConstraint rows now cover method-owned GenericParams as well as type-owned
parameters. One local nongeneric class/interface TypeDef bound per parameter is admitted,
reusing the existing sorted-owner, duplicate, category and row validation. The Rust
reader attaches the bound to the owning function's GenericConstraint collection; the
C# reader exposes it through the existing MethodDefinition.TypeConstraints facade.
This follows ordinary CLI constraint tables and requires no extension encoding.
CLR controls verify declarations and argument enforcement. Multiple, imported,
constructed and structural method bounds remain subsequent persistence gaps.

### Nominal type tokens (2026-11-26)

`ldtoken` (0xD0) now admits local TypeDef and supported imported TypeRef operands,
complementing existing TypeSpec operands for structural types, scalar signatures,
constructed generics and scoped parameters. A local open generic definition token
names the declaration; it does not instantiate the type in the caller's generic scope.
No opcode, feature bit or signature extension is added. Definition bounds and nil,
missing and `<Module>` row rejection remain enforced by the runtime reader.

This follows [CLI ldtoken](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldtoken?view=net-10.0)
and ECMA-335 III.4.17. The writer selects the ordinary nominal table, rather than
forcing nominal declarations through an extended structural expression. C# snapshots
retain the image; Rust lowering retains existing runtime type identities. Both engines
continue to use managed RuntimeTypeHandle descriptors, never raw machine addresses.
Canonical System.Void retains its existing unit binding through a nominal TypeDef;
raw signature VOID still means no result and remains invalid as a standalone token.
Imported generic/nested definitions remain outside the writer's current import profile.

[Validation](../validation/cli-nominal-tokens-20261126/README.md) covers nominal,
unit, generic-definition, constructed and imported handles, invalid tokens, a CLR
control and Raven typeof expressions. Full-core emission next reaches unboxing a
function return-type projection; this does not qualify whole-library execution.

### Function-result boxing operands (2026-11-26)

Standard box (0x8C) and unbox.any (0xA5) admit the existing function-result TypeSpec,
whose 0x55 expression refers to scoped VAR/MVAR and requires #Nex 0x2000. No new
feature flag or opcode. Function-category constraints and scope validation remain
mandatory. Both engines resolve the projection through existing specialization
before applying their normal concrete-type boxing rules.

This extends the same principle as [.NET generic unbox.any](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.unbox_any?view=net-10.0):
the resolved operand determines value extraction or reference casting. neoCLR's
structural return-type expression is the deliberate extension; an ordinary CLR
cannot interpret that TypeSpec. Existing terminal failures, not catchable exceptions,
report mismatches. This slice changes persistence admission, not runtime semantics.

[Evidence](../validation/cli-projected-boxing-20261126/README.md) covers method and owner
projections, scalar roundtrips, reference aliasing, nulls, mismatches and constraint
rejection. Raven projection locals and boxing admission were corrected under existing
capability checks; no Runtime Contract setting was added.

## Constructed explicit interface mappings (2026-11-26)

Local constructed interface declarations now use ordinary MethodImpl rows with a
MethodDef body and a MemberRef declaration whose parent is a GENERICINST TypeSpec.
The MemberRef retains the open declaration signature. Readers substitute the owner
arguments before checking the body signature and require the exact construction in
the implementing type's interface closure. Generic owners, inherited interfaces,
explicit property accessors, distinct constructions and multiple slots sharing one
body are covered. The loaded facade retains every mapping and its type arguments.
No new stream, feature flag or IL instruction is introduced.

This follows the CLI MethodDefOrRef contract described by
[MetadataBuilder.AddMethodImplementation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.metadatabuilder.addmethodimplementation?view=net-10.0).
Imported interface declarations, generic interface methods and static explicit
contracts remain outside this bounded implementation. Existing runtime dispatch and
Raven semantics are preserved; this expands persistence, not the type system.

See [validation](../validation/cli-generic-explicit-20261126/README.md).

## Source-owned Enum foundation (2026-11-26)

The extended readers preserve the local Object → ValueType → Enum foundation chain.
Enum itself is an abstract, nongeneric, fieldless reference class; concrete enum
TypeDefs extend it and retain Int32 value__ storage and value-type classification.
Authored TypeDefinition construction also preserves this distinction when the base
is supplied immediately (deferred base binding already did so). Readers reject a
sealed value-shaped Enum foundation. Standard TypeDef Extends tokens and CLI flags
suffice; there is no new extension or changed enum runtime behavior.

This matches [Type.IsValueType](https://learn.microsoft.com/en-us/dotnet/api/system.type.isvaluetype?view=net-10.0),
which excludes System.Enum itself. The authored and Raven source-core fixtures
execute in both engines; full-core emission advances to an MVAR scope validation
gap. Full-library execution and default-format qualification remain open.

## Method-scoped constructed owners (2026-11-26)

GENERICINST TypeSpecs may now contain MVAR arguments, such as Box<!!0> inside a
method Roundtrip<T>. Both readers admit the open signature; executable use-site
scope verification remains required and rejects out-of-range method parameters.
The host reader also preserves this scope while validating executable MemberRef
owners. MemberRef signatures still describe the open type declaration using VAR;
the constructed owner supplies its arguments. No new extension, instruction or
semantic behavior is introduced. C# authoring/snapshot and CLR execution controls,
Raven compilation, both execution engines and invalid-scope rejection are qualified.

Raven's project fixture explicitly supplies the selected native core's runtime
contracts, including Self. The direct native-core CLI shorthand lacks those imported
contracts and was not used as execution qualification. Compiler source and contract
semantics are unchanged; broad source-core/default-format qualification remains open.

## Source-owned Object boxing (2026-11-26)

Boxing and value type tests no longer request an external Object TypeRef when the
output owns the selected native Object root. The executable reader resolves that
local TypeDef, preserving the same identity used by the host's explicit root selection.
External roots still require one explicit scope; mixed/ambiguous candidates reject.
Standard box/unbox.any/isinst instructions and nominal ancestry are unchanged.

The writer now names unsupported self core-reference requests rather than producing
an invalid self AssemblyRef and failing later during read-back. This does not remove
all remaining core token gaps. Authored primitive boxing and Raven generic boxing
are qualified in both engines with a source-owned Object/ValueType core fixture.

## Implicit owned core ancestry (2026-11-26)

An implicit core base now resolves to the output's matching top-level nongeneric
TypeDef when its full assembly identity equals the output identity. This covers
Object, ValueType and Enum without requiring producers to supply an explicit local
base for every declaration. Missing owned definitions reject instead of creating a
self AssemblyRef. External identities retain their existing TypeRef path.

This is ordinary CLI Extends persistence. Class/struct/enum classification, hierarchy,
constructor behavior and Raven semantics do not change. Authored tests inspect the
base tokens and absence of AssemblyRefs; authored and Raven source-core consumers
exercise struct construction/reading and enum conversion in both engines. Full-core
emission advances to the separate source-owned String operand/reference gap.

## Source-owned String cast operands (2026-11-26)

String castclass/isinst operands now use the same exact-identity core token selection
as owned ancestry: a local TypeDef when the output owns its core, otherwise the existing
TypeRef. No String storage, reference identity, null, failure or Raven semantics change.
The existing reader accepts the local intrinsic String binding without modification.
Authored and Raven source-core fixtures cover successful casts/tests, null casts,
failed tests and terminal InvalidCast on an incompatible reference.

Nullable-annotated source-core signatures exposed a separate self-reference path
through NullableAttribute emission; this remains an open persistence gap. The cast
fixture uses a default-valued object local to exercise runtime null behavior without
annotation metadata. Full-core emission now reaches another owned Object reference
request; full-library and default-format qualification remain incomplete.

## Source-owned implicit constructors (2026-11-26)

The extended CLI writer now emits a direct MethodDef call to the owned Object
parameterless constructor when supplying an implicit reference-class base call.
External roots retain their existing MemberRef encoding. This follows ordinary CLI
local-method token semantics without changing Raven construction or root selection.
A missing owned parameterless constructor rejects explicitly. The source-core sample
now constructs a reference class in addition to exercising struct and enum values.
Full-core emission passes this path and reaches a duplicate/self AssemblyRef rejection;
complete class-library execution and the default-format switch remain open.

## Source-owned parameter markers (2026-11-26)

NullableAttribute and ParamArrayAttribute constructors now use local MethodDef tokens
when the output owns its core identity. Both metadata readers accept these constructors
and retain the same annotation flags and parameter-array view as external MemberRefs.
The writer requires matching public constructor signatures and reports missing owned
markers explicitly. No new nullable runtime checks or TypeSpec nullability encoding.

Authored scalar/vector nullable markers round-trip without AssemblyRefs. The Raven
source-core fixture now uses Cast(object?) -> string? and a params call with bounded
local marker declarations. Both execution engines preserve success/null/mismatch
behavior. Existing external-marker/CLR controls pass. The sample marker declarations
are metadata fixtures, not complete class-library attribute implementations.

Full-core now reports the missing owned NullableAttribute constructor. Adding its
class-library declaration remains next; IsExternalInit ownership and full-library/
default-format qualification remain open. Runtime Contract mapping in the sample adds
source-owned Byte for marker constructor signatures; compiler source is unchanged.

This retains .NET's ordinary CustomAttribute/MethodDef encoding and byte/byte[] forms;
reference: https://github.com/dotnet/runtime/blob/main/src/libraries/System.Private.CoreLib/src/System/Runtime/CompilerServices/NullableAttribute.cs.

## Nullable compiler marker declaration (2026-11-26)

System.Runtime now declares System.Runtime.CompilerServices.NullableAttribute with
public byte/byte[] constructors and a public readonly NullableFlags array field.
The scalar form allocates one element; the vector form retains the supplied array.
Flags are stored without constructor validation. AttributeUsage follows the .NET
marker targets with inheritance disabled. Raven's ordinary class is sealed by default;
no closed-hierarchy or runtime nullability semantics change is introduced.

The extended writer also resolves explicitly scoped attributes locally when that
scope equals the output identity. This avoids self AssemblyRefs for source-owned
FlagsAttribute/AttributeUsageAttribute and uses ordinary MethodDef constructors.
Raven's sample links the production marker/attribute sources and verifies scalar
values and vector aliasing alongside nullable cast and params behavior in both engines.
Compiler source and existing Runtime Contract mappings are unchanged.

Full-core now advances beyond the missing marker and scoped-attribute path to another
self AssemblyRef rejection. Its origin remains to be traced; whole-library execution
and default-format migration remain open. The public API reference is refreshed by
validating/promoting its existing embedded nullable marker; the historical native
rendered archive has explicit manual coverage until full regeneration is possible.

## Source-owned init-only modifiers (2026-11-26)

IsExternalInit now has its production System.Runtime static marker declaration.
Extended setter signatures use a required modifier whose TypeDefOrRef encoding
selects the local TypeDef when the output owns the core; external cores retain
TypeRefs. Both readers recognize local and external markers and continue to reject
wrong marker names/kinds and invalid return signatures. No runtime initialization
lock or change to init-only semantics is introduced.

Authored constructor-to-setter calls and Raven object-initializer calls preserve 42
in both engines. The owned image round-trips exactly without AssemblyRefs and a
mutated local modifier is rejected. Existing external/CLR init-setter controls pass.
Full-core now advances to GetCustomAttributesData declaration admission (flags 0x1e6,
nonzero RVA); whole-library execution and the default-format gate remain incomplete.

The Raven sample exposed a separate compiler discrepancy: assigning its init-only
property in a constructor reports RAV0200, although the language specification allows
that context. The sample uses supported object-initializer syntax to qualify persistence;
constructor-context binding remains a tracked compiler follow-up, not a new language rule.
No compiler source or Runtime Contract settings change in this slice.

## Inherited interface implementation methods (2026-11-26)

Both extended readers now admit the supported final/virtual/newslot method shape
without requiring the declaring class itself to list an interface. A public base
method can implement an interface introduced by a derived class. The existing writer
already emits this shape, including a final method on RuntimeMemberInfo while its
derived reflection descriptors introduce their interfaces. Other method flag checks
remain in place. This is declaration admission, not new dispatch or Raven semantics.

The authored and Raven closed-family fixture now calls Reader.Read through a Child
that inherits Root.Read; Root has no interfaces. The CLR control and both neoCLR
engines return 42. Existing family boundaries and malformed-image checks remain.
The malformed WrongCategory fixture now identifies Child by its actual token instead
of an obsolete hardcoded row after the Reader declaration was added.

This follows ECMA-335 sixth edition II.15.4.2.2–3: final applies to virtual methods,
and newslot requires virtual; listing an interface on the declaring class is not a
requirement. Source: https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf.
Full-core advances to MVAR outside method scope. The next scoped-signature gap,
full class-library execution and default-format qualification remain open. Compiler
source and Runtime Contract configuration are unchanged; compiler discrepancies
remain assigned to the eventual Raven bootstrapping integration handoff.

## Method-scoped callable invocation (2026-11-26)

Structural function Invoke MemberRefs now retain enclosing method parameters from
their owning function TypeSpec. The C# reader reuses the already parsed owner signature
after its exact signature-byte equality check; the Rust reader admits bounded MVARs
while checking the same shape and retains executable use-site scope validation.
Invoke does not become a generic method: its ordinary instance signature refers to
the enclosing method's parameters. No writer encoding or Raven semantics change.

Authored/Raven Apply<T>((T)->T, T) invokes a generic callback that constructs and reads
Box<T>. Both engines return 42. The equivalent ordinary CLI projection passes the CLR
control. Wrong constructed-owner and coherently mutated callable-owner/Invoke scopes
are rejected before execution. Snapshot checks and API fingerprints pass.

Full System.Runtime source-core emission now succeeds through extended CLI using the
existing full source globs. This proves the compiler/writer/readback gate, not full
runtime loading, verification, execution, dependent class-library builds or default-format
readiness. Those remain the next migration gates. Compiler source and Runtime Contract
settings are unchanged; compiler discrepancies remain for the eventual integration handoff.


## Explicit nominal array backing (2026-11-26)

Required feature `0x4000` appends one little-endian UInt32 TypeDef token after all
previous optional #Nex relationship sections. The token must select an output-owned
ordinary, nonabstract, unnested, unconstrained unary generic reference class. Its
sole field is private instance `SZARRAY VAR 0`; its base is absent or the Object root.
Primitive and memory-view binding tokens cannot also be array backing tokens.
The feature must be present when the payload exists; old readers reject the required
feature, and new readers reject an invalid token, trailing bytes or invalid storage.

This transports the existing `AssemblyBuilder.SetArrayBacking` selection and Raven
RuntimeIterationContract's `arrayShapeTypeName`. It adds no layout/opcode semantics.
The TypeDef and Field rows retain the nominal view; CLI array storage and allocation
remain SZARRAY/newarr. Constructed MemberRefs select declarations by metadata owner,
name and signature before owner arguments are substituted. Non-generic method
references cannot select a same-signature generic method.

Runtime generic owners retain their metadata declaration identity. The selected
backing is distinct from the historical fieldless intrinsic System.Array descriptor;
the existing backing validator still checks storage, base and identity. Native
specialization gives the backing a private executable shape name so its arity-zero
projection cannot collide with bootstrap System.Array descriptors. Source origin and
definition identities are retained.

[Qualification](../validation/cli-array-backing-20261126/README.md). This is existing
neoCLR behavior absent from ECMA-335: .NET has a nongeneric System.Array base and no
configurable nominal generic array backing. All ordinary array instructions and
default initialization remain CLI-aligned. Full-library runtime qualification and
default-format migration remain separate gates.

## Imported field members (2026-11-26)

Extended CLI field imports now use ordinary FIELD MemberRefs with TypeRef or generic
TypeSpec owners. The generic reference-class importer admits extended snapshots;
open VAR signatures survive persistence. Runtime resolution checks the exact provider,
name, signature, access, opcode storage kind and readonly contract, retaining provider
layout ordinals. Authored and Raven consumers return 42 in both engines; malformed
provider contracts are rejected. No Raven source or Runtime Contract changes.
Extended value-owner imports, field-address authoring and broader imported dispatch
remain gaps. Complete dependent-library/default-format qualification is still open.

Qualification: docs/validation/cli-imported-fields-20261126/README.md; sample: samples/metadata-forwarding/imported-fields/Consumer.rvn.

## Imported value-type field reads (2026-11-26)

The public metadata field importer now admits extended CLI value-type snapshots,
including generic struct fields bound through MakeConstructedReference. The existing
MemberRef writer/readers and engine lowering preserve the same direct/addressed read
contract as native snapshots. Authored and Raven consumers read nonzero fields in both
engines; uninitialized addressed reads and external value-field stores remain rejected.
No compiler source, Runtime Contract or instruction change. This closes value-owner
read admission, not the existing external mutation gap or full-library/default-format
qualification. Evidence: neoCLR docs/validation/cli-imported-value-fields-20261126/README.md.

## Imported nongeneric constructors (2026-11-26)

Imported reference-class constructors now persist through standard TypeRef-owned
MemberRefs and newobj. Both readers require instance/void signatures; scoped linking
retains provider identity. Authored and Raven Counter(42) consumers pass both engines,
with malformed constructor rejection and preserved generic-constructor regressions.
No compiler source or Runtime Contract changes. Full-core CancellationTokenSource
allocation now compiles and passes the interpreter, but native compilation rejects
its local-initialization prefix before the base call. That is a separate next slice;
full-library/default-format gates remain open. Evidence: neoCLR
docs/validation/cli-imported-constructors-20261126/README.md.

## Structural type-valued attribute constants (2026-11-27)

Required feature `0x8000` extends only fixed arguments whose constructor parameter
is the admitted TypeInfo/System.Type descriptor. The known feature mask is now
`0xFFFF`; this bit adds no trailing #Nex fields. For such an argument, a leading
byte `0xFE` replaces the ordinary SerString and is followed by a little-endian
UInt32 non-nil TypeSpec token (`0x1Brrrrrr`). The next fixed argument or named-count
follows immediately. `0xFE` cannot start an ordinary CLI compressed string length;
`0xFF` remains the standard null marker and null type constants remain unsupported.
Ordinary nominal/primitive/vector type constants keep standard serialized names.

The referenced TypeSpec must contain a structural tuple, union, intersection or
managed function shape, directly or inside a supported vector/generic construction.
Existing signature feature bits are still required. Free VAR/MVAR and Self reject,
recursively; invalid table/RID, nonstructural signatures and absent feature bits
reject. This is an identity constant, not a type definition or constructor invocation.
Existing bounded TypeSpec/signature budgets apply. Function-result projection handling
retains the existing signature rules; this slice does not add open constant semantics.

This preserves the existing native type-constant semantic API while avoiding invented
assembly-qualified names for types with no nominal definition. Compared with ECMA-335
II.23.3's System.Type SerString, the cost is explicit decoder support for one tagged
value in extended images. An unmodified CLR cannot consume the structural attribute
payload; older neoCLR readers reject the required feature. Metadata tools can still
inspect ordinary rows and parse the TypeSpec once they understand its structural tags.
A separate CustomAttribute-row/argument relationship table was considered, but would
add ownership/sorting bookkeeping and placeholder payloads for the same identity.
The inline token keeps each value self-contained and reuses the authoritative TypeSpec.
No duplicate structural signature grammar, nominal carrier or additional metadata table
is introduced. No Raven semantic or ordinary .NET-target changes.

Evidence: [structural attribute validation](../validation/cli-structural-attributes-20261127/README.md).

## Dependent method signature relationships (2026-11-27)

Required feature `0x10000` adds a final #Nex section after all existing optional sections.
The known mask becomes `0x1FFFF`. Its layout is:

```text
count              UInt32 (1..4096)
records[count]:
    method         UInt32 (non-nil local MethodDef token; unique)
    functionType   UInt32 (non-nil TypeSpec token)
    implementation UInt32 (0 = abstract; 1 = boxed implementation)
```

The TypeSpec contains VAR or MVAR bound to a function-constrained parameter in the
method's owner/method scope. Ordinary GenericParam rows plus existing `0x1000` function
category relationships retain that proof. Mode 0 requires an abstract declaration with
physical VOID/no parameters. Mode 1 requires a body and exact Object(Object[]) transport;
the result's scoped Object identity is reused for the array element. No positional
Param annotations, constructors or type initializers are admitted on dependent methods.
Invalid scope, missing category, token/row, duplicate relationship or transport mismatch
rejects. This profile initially qualifies owner-constrained instance implementations.

The relationship is authoritative for the public signature. Physical signatures are
implementation/placeholder metadata only; readers restore the existing dependent
signature API instead of reporting an arity-zero or boxed public method. Closed local
calls use ordinary TypeSpec-owned MemberRefs with the materialized signature; readers
validate it against the projected public shape, not the boxed signature. Open dependent
call sites and method-generic invocation combinations remain unqualified.

Unlike ordinary CLI generics, neoCLR permits a type parameter to supply the entire
method parameter/result list. Keeping only a boxed CLI signature would lose that
existing contract. This required relationship preserves ordinary rows, IL bodies and
scope checks without introducing a nominal delegate carrier. The cost is reader support;
stock CLR cannot infer the public method or execute the typed call from this transport,
and older neoCLR readers reject the feature. Native format 6 and existing adapters remain
the execution model, with no new instruction or changed Raven semantics.

[Validation and full-library checkpoint](../validation/cli-dependent-signatures-20261127/README.md).

## Imported unit storage (2026-11-27)

The selected dependency's explicit 0x82 binding now resolves imported System.Void
VALUETYPE references to inhabited unit storage, including initobj. Raw CLI VOID
remains no-result. No new encoding is needed. Name-only inference is forbidden;
assembly identity and value/reference category validation remain mandatory.
Imported unit-valued call results still need a distinct no-result discriminator in
the native FunctionImport contract. [Evidence](../validation/cli-imported-unit-20261127/README.md).

## Imported result-shape preservation (2026-11-27)

All imported MemberRef paths now preserve raw CLI VOID versus a value result through
optional native FunctionImport.no_result. Newly decoded imports always set the flag;
legacy native imports without it infer no-result only from Void. The linker validates
the explicit discriminator after generic substitution, including T instantiated with
unit. The CLI image is unchanged. Native consumers using strict older schemas reject
the additional field; Rust struct-literal authors must supply it. This closes the
unit-valued import gap above without changing overload identity or Raven semantics.
[Validation](../validation/cli-unit-import-calls-20261127/README.md).

## Internal nominal execution keys (2026-11-27)

The image continues to use ordinary TypeDef names, visibility, nested ownership and
assembly identity. On loading, non-intrinsic internal top-level declarations and
their descendants receive an assembly-derived execution prefix. Original source
names stay in metadata origins; logical-module ownership and reserved-name/duplicate
checks use source names. This carries the existing native writer's identity separation
into CLI loading without another stream or token kind. Prefix spelling is private
and not a persistence contract. Public same-name assembly types remain a lookup gap,
not a new neoCLR identity rule. [Validation](../validation/cli-internal-owners-20261127/README.md).

## Native unit-box execution (2026-11-27)

Existing box/isinst/unbox.any encodings for the bound unit value now execute through
the native scalar-box projection. Exact tag checks preserve unit versus unrelated
values; null remains a NullReference failure. Separate box operations allocate
distinct references. No-result signatures never supply a value to this operation.
The ordinary CLI fieldless-value control and interpreter agree on these mechanics;
neoCLR's inhabited System.Void remains its existing deliberate unit contract.
[Validation](../validation/cli-unit-boxes-20261127/README.md).

### Imported nongeneric class bases — 2026-11-27

The earlier external-base restriction is lifted for nongeneric reference classes.
TypeDef.Extends carries the provider's TypeRef, whose AssemblyRef retains ordinary
assembly identity. This uses standard CLI metadata without an additional #Nex flag.
The authoring API requires its existing explicit class-base contract. The inspecting
reader preserves the reference without inventing a local definition; declaration-set
loading validates the resolved provider before executable lowering.

Inherited layout remains provider-owned. The loader counts instance fields across
validated nongeneric ancestors to place local derived field operands after the base
prefix. It does not duplicate those fields in the derived TypeDef. Missing, sealed,
value and interface bases reject. Existing construction, virtual-slot, accessibility
and Object-root checks still apply. Dependency ancestry walking is cycle checked and
bounded; constructed ancestry remains a separate migration gap.

The [validation](../validation/cli-external-bases-20261127/README.md) includes .NET
controls, a transitive provider layout with private fields and an override, and direct
Raven two-assembly execution against full core in both engines. Native semantics,
Runtime Contract configuration and format-default selection are unchanged.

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


## Closed structural method constraints (2026-11-27 development)

For the qualified local nongeneric reference profile, GenericParamConstraint (0x2c)
retains its ECMA-335 layout. Owner indexes the method-owned GenericParam; Constraint
uses the TypeDefOrRef coded index with tag 2, `(typeSpecRow << 2) | 2`. The referenced
TypeSpec blob is an existing union (0x51; required #Nex feature 0x04) or intersection
(0x52; feature 0x08) signature, followed by the compressed constituent count and
constituent type signatures. Nominal leaves use CLASS plus TypeDefOrRef as usual.
No new table, token kind, opcode or extension flag is allocated.

Resolution waits until TypeSpecs have been decoded. The facade and runtime retain a
structural TypeBound, rather than flattening its alternatives into nominal rows.
Union requires any alternative; intersection requires all constituents. Bounds must
have closed local reference leaves and cannot combine with special category/function
constraints. Intersection classes must permit subclassing. Imported/constructed,
open and mixed nested constraint profiles remain unqualified; these are migration
gaps, not newly defined language restrictions. Ordinary .NET readers can inspect the
standard table envelope but cannot interpret the structural signature extensions.

[API, Raven and both-engine evidence](../validation/cli-structural-constraints-20261127/README.md).


### Imported constituents in structural bounds (2026-11-27)

The method constraint TypeSpec profile now includes closed nongeneric reference
TypeRefs as composition leaves: CLASS (0x12) plus the ordinary TypeDefOrRef coded
index `(typeRefRow << 2) | 1`. AssemblyRef-scoped identity and existing #Nex union/
intersection feature bits are retained. Inspection does not imply dependency
validation: linked verification resolves providers, checks reference categories and
rejects sealed intersection constituents, even in unused constrained methods.
Constructed/open/mixed nested profiles remain unqualified.
[Evidence](../validation/cli-structural-imports-20261127/README.md).


### Constructed constituents in structural bounds (2026-11-27)

The composition constraint TypeSpec may now contain a closed reference GENERICINST:
0x15, CLASS 0x12, the ordinary TypeDefOrRef-coded definition, compressed arity and
argument signatures. Local TypeDefs and AssemblyRef-scoped TypeRefs retain their
normal roles. No new token/tag/feature bit is assigned. The existing structural
constraint checker enforces the complete instantiated bound; generic argument identity
is not erased. Open structural bound TypeSpecs remain outside this persistence slice.
[Evidence](../validation/cli-constructed-structural-20261127/README.md).


### Mixed closed composition groups (2026-11-27)

Union/intersection TypeSpec constituent signatures may recursively use the other
composition tag. Counts and nesting limits remain unchanged; different operators
retain separate nodes, while the existing same-kind normalization is unchanged.
An intersection's reference/extension-eligibility requirement applies recursively
through any nested union. No new token, table, feature bit or opcode is allocated.
This qualifies native API persistence, not Raven's currently rejected mixed source/
import forms. [Evidence and compiler gaps](../validation/cli-mixed-structural-20261127/README.md).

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

## Scoped nominal intersection operands (2026-12-02)

Extended intersection signatures now preserve scoped VAR/MVAR arguments inside
nominal reference constituents, including standalone TypeSpecs. Existing declaration
and use-site scope validation remains; structural method constraints still require
closed bounds. Existing First<T> & Second field/forwarding signatures and API-authored casts use the
same 0x52 extension and standard generic/cast/field IL. No new type category, runtime
representation, compiler source, Runtime Contract or format default. Full-platform
gates remain open.

[Validation and limitations](../validation/cli-open-intersection-fields-20261202/README.md).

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
