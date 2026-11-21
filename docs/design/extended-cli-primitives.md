# Source-owned primitives: extended CLI migration plan

2026-11-21 implementation audit under the existing metadata migration goal.
**Original audit and proposal, now partly implemented:** progress entries below
record the bounded admitted slices. Full-core qualification remains incomplete. Keep existing source and runtime semantics, including Object/ValueType
ancestry, primitive ownership and exception-free terminal failures.

## Observed gap

The first full-core guard after property persistence is System.SByte. Removing that
one guard would be insufficient and unsafe:

- `TypeDefinition.SetNativePrimitive` explicitly designates runtime storage, validates
  canonical identity/category and excludes ordinary record fields. It is distinct from
  `SetNativePrimitiveReference`, a memberless storage reference requiring one executable
  implementation at linking. Neither may be inferred solely from a System name.
- Native persistence records `Representation::Runtime` and `primitive_reference`.
  Runtime verification rejects ordinary records disguised as primitives and runtime
  representations attached to nonprimitive names (`src/vm.rs`). The linker resolves
  memberless references and rejects absent/duplicate owners (`src/library.rs`).
- The authored core can use `SetValueTypeBase(TypeBuilder)` for an intrinsic value
  declaration, binding to the local fieldless ValueType/Object foundation. Extended
  C# reading currently classifies value types only from a ValueType TypeRef; it does
  not yet cover the local foundation chain. This must be fixed alongside primitive
  declaration admission, preserving reference semantics for ValueType itself.
- Extended signatures lack I1/U1/I2/U2 and other primitive forms used by the real
  library. Extended bodies lack the conversion and storage operations used by these
  methods. A new isolated Raven Echo(sbyte)/Narrow(int) probe emits successfully in
  the existing native format and fails extended encoding at the signature guard.
- Real SByte also implements Number, EquatableTo<sbyte> and Formattable and returns
  Result from parsing. Native imports/services, generic interfaces, unions and richer
  body support remain independently necessary. A small scalar fixture cannot qualify
  the actual class library.

Evidence: [reproducible probe and baseline contracts](../validation/cli-primitive-audit-20261121/README.md).

## Standard CLI baseline

Preserve normal TypeDef/Extends, MethodDef, Property, InterfaceImpl and signature
structure. The existing .NET SByte source has an m_value field;
[CoreLib source](https://source.dot.net/System.Private.CoreLib/src/runtime/src/libraries/System.Private.CoreLib/src/System/SByte.cs.html).
neoCLR already maps its source storage marker to intrinsic storage before native
emission, so reintroducing an ordinary recursive record field would change its current
contract. Port that established storage distinction explicitly; do not silently treat
the declaration as an empty ordinary struct or erase its methods/interfaces.

Narrow integers have storage types distinct from their CLI evaluation category.
[conv.i1](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.conv_i1)
truncates an integer to eight bits and sign-extends to the I4 stack category. Unsigned
narrow loads/conversions require zero extension; arithmetic remains I4 until the
appropriate conversion/storage boundary. Existing Raven conversions already route
through shared OpCode.Conv_I1 authoring; ordinary CLI and native writers support it.
The extended path should accept that same operation, not add a Raven workaround.
Checked conversions must retain the existing neoCLR terminal-overflow contract rather
than introducing catchable exceptions. Do not assume narrow-storage metadata alone
establishes load/store/call/return truncation or sign-extension parity.

## Proposed encoding to implement and qualify

Use ordinary TypeDef ancestry for nominal classification and an explicit **required
#Nex primitive-storage binding** only for the existing neoCLR intrinsic storage and
ownership distinction. This is a proposal, not an allocated bit or accepted record.

Candidate layout: append a counted section after the existing optional declaration-
module section, guarded by a new required feature bit. Each fixed-width record contains
its TypeDef token, a primitive kind, owner/reference flags and zero reserved bytes.
Reuse CLI scalar signature element codes for the corresponding numeric/Boolean/String
kinds. Unit Void, RuntimeTypeHandle, erased Value and grapheme Char need separately
specified mappings: CLI VOID is not an inhabited value, CLI CHAR is UTF-16, and no
ordinary element code describes the existing erased-value contract. Do not accidentally
assign these meanings by reusing an unrelated CLI code. Reserve unknown kinds for
rejection until their mapping and tests exist.

Validation must enforce unique tokens and primitive bindings, bounds, canonical
name/category, fieldless runtime storage, allowed ancestry, and the memberless-reference
restrictions. Ordinary tables remain authoritative for members and ancestry. A binding
must not override contradictory TypeDef or member data. Readers must preserve executable
owner versus reference distinction; neither selects the Object root or grants linking
trust. Loaded facade views expose the same NativePrimitive/IsNativePrimitiveReference
facts as the existing native reader, without changing authoring mutability rules.

Alternatives reviewed:

- Infer storage from System names or ValueType ancestry: fewer bytes, but loses the
  explicit owner/reference distinction and would admit accidental declarations.
- Store it only as a custom attribute: looks familiar to CLI tools, but makes required
  runtime storage dependent on annotation interpretation and duplicates the existing
  explicitly designated contract. Ordinary nullable annotations remain attributes.
- Consume otherwise unused TypeAttributes bits: compact, but a multi-kind storage and
  owner/reference contract needs a stable vocabulary and validation. A counted binding
  section localizes that extension while preserving ordinary table flags.

The binding section costs additional reader/writer logic and is not understood by
unmodified CLI execution tools. Its benefit is retaining native storage without
inventing nominal stand-in structs or changing semantics. Confirm exact kind/flag
assignments in the implementation commit; older readers must reject the required bit.

## Implementation order and acceptance

1. Port narrow signed/unsigned integer signatures and conversions with CLI I4 stack
   behavior through the C# writer/reader, instruction decoder, loader and both engines.
   Cover argument, local, result and call boundaries, negative/high-bit inputs,
   truncation and arithmetic followed by explicit narrowing. Compare .NET execution;
   run the same Raven source. Extend the existing integer-width tests rather than
   redefining primitive conversions. Do not claim primitive declarations yet.
2. Add and validate the primitive binding section, local ValueType/Object ancestry,
   facade facts, runtime representation and owner/reference linking. Use source-owned
   primitive methods and storage operations in both engines, not just an unused marker
   with a global function returning 42. Exercise wrong/missing/duplicate owners,
   forbidden fields/constructors, unknown kinds/flags and contradictory ancestry.
3. Port remaining scalar widths, ldobj/stobj and related ordinary instructions needed
   by the source methods; retain exact .NET-compatible behavior where already shared.
   Track native-width target assumptions and checked conversions explicitly.
4. Re-run the actual System.Runtime project after each applicable slice. Continue
   through generic interfaces, Result/unions, native services and other encountered
   dependencies. Only the complete class library plus Raven consumers in both engines
   qualifies the format-default switch and removal of temporary selectors.

These are dependency steps toward the existing goal, not a new feature roadmap or
permission gate. API authoring contracts should remain usable by Raven; any necessary
compiler change must be documented and validated on unified main for affected targets.

## Progress — narrow integer prerequisite (2026-11-21)

Step 1 now has a bounded implementation: I1/U1/I2/U2 signatures and
conv.i1/u1/i2/u2/i4 for I4 inputs, with .NET boundary comparisons and Raven in both
engines. [Evidence](../validation/cli-narrow-20261121/README.md). I8/native-width,
floating-input and checked conversions are still gaps. No primitive storage binding
has been allocated or implemented; the System.SByte declaration guard remains.

## Progress — local struct body prerequisite (2026-11-21)

Standard ldobj/stobj now round-trip local struct storage through typed managed
references, with .NET comparisons and Raven in both engines. This establishes the
body lowering path needed before primitive storage can be admitted. Primitive
bindings, local core ancestry and the System.SByte declaration guard remain open.
[Evidence](../validation/cli-storage-20261121/README.md).

## Progress — explicit bindings and local foundation (2026-11-21)

Step 2 now has a bounded implementation: required feature 0x100 persists nine
existing scalar kinds and the owner/reference distinction. Local ValueType/Object
ancestry, facade facts, Runtime representation and existing owner resolution are
covered. SByte instance read/write methods compile from Raven and execute in both
engines, including signed boundaries. The C# fixture also executes with a local
foundation. Required kind/flag assignments are now specified in
[the format contract](extended-cli-v1.md#explicit-primitive-storage-bindings--2026-11-21).

The full 263-source System.Runtime project was retried and failed at the
System.ObsoleteAttribute nominal declaration guard. This does not qualify the full
SByte implementation with its generic interfaces, parsing Result and native services.
Unsupported kinds and broader bodies remain, as does the complete class-library
completion gate. [Evidence](../validation/cli-binding-20261121/README.md).

## Unit binding implemented (2026-11-21)

Kind `0x82` in the existing required primitive-storage section binds canonical
`System.Void` to neoCLR's inhabited unit value. Ordinary VALUETYPE signatures retain
nominal identity; raw CLI VOID still means no result and remains invalid in value
positions. MethodDef, MemberRef and structural callable decoding retain that raw
signature distinction before resolving runtime storage. Unit fields are admitted;
private null/absent-field analysis markers no longer reuse runtime Type::Void.

This ports an existing divergence: CLR VOID is not a value, whereas neoCLR unit is.
No new instruction or Raven ABI is introduced. Raven consumed no-result unit calls
materialize the selected Runtime Contract unit default after the call. Statement and
discard calls retain their no-result ABI. Ordinary CLR nominal empty-struct flows
provide a control; structural callable extensions are tested only on neoCLR.
[Evidence](../validation/cli-unit-binding-20261121/README.md).
