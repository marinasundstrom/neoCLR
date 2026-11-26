# neoCLR metadata format

Current reader/writer overview, reviewed 2026-10-09. This documents the implemented
transport and semantic model, not a finalized CLI extension standard. The
[extended metadata design](design/extended-cli-metadata.md) records the longer-term
CLI-derived direction and unresolved representation choices.

![PE, NEOX, execution schema and semantic model layers](../website/metadata-format.svg)

## CLI-authoritative migration (development, 2026-11-14)

The runtime now also admits a [bounded ordinary CLI profile](cli-metadata-profile.md)
directly from PE tables, signatures and method bodies. Those images have no #Neo
execution payload. Existing #Neo/NEOX libraries retain their legacy encoding;
the descriptions below refer to that transport. Unknown extensions are rejected,
not retried as ordinary CLI. The broader [migration design](design/cli-authoritative-metadata.md)
records the author-directed move to ordinary CLI authority with explicit neoCLR
extensions. Local classes/structs, Int32 instance fields and constructors are now
admitted with explicit core identity; broader nominal and structural features remain
pending. The runtime model's new assembly-identity reference form needs matching
native readers, while ordinary CLI table/signature encoding remains unchanged.

## Branch-only reference compositions

On `codex/structural-union-intersection`, the optional Cargo feature
`experimental-compositions` admits `Union`/`Intersection` arrays of closed nominal
reference signatures in the format-5 execution model. Existing JSON and CBOR/NEOX
transport carry them; no published encoding/version is reassigned. Default builds
reject admission. This is separate from the experimental structural signature
library's wire tags and from Raven's CLI union carriers. See the
[interpreter contract and limits](experiments/structural-compositions/README.md#opt-in-interpreter-signatures).

## Four different version and identity boundaries

| Layer | Current contract |
| --- | --- |
| Optional PE wrapper | Recognized PE/CLI metadata image containing `#Neo` |
| NEOX envelope | Magic `NEOX`, major 0, minor 1, section directory |
| Execution section | Kind 256, required; schema selects encoding and admission budgets |
| Semantic model | `Module.format = 5`; definitions, references and instruction bodies |

These numbers are independent. A schema-4 execution section is not semantic format 4.
A file extension is not sufficient evidence of either compatibility or validity.

## Envelope layout

The following offsets are relative to the start of NEOX. Integers in this header and
directory are unsigned little-endian. CBOR payloads follow CBOR's own encoding rules.

| Offset | Width | Field |
| --- | --- | --- |
| 0 | 4 bytes | ASCII magic `NEOX` |
| 4 | 2 bytes | Major version, 0 |
| 6 | 2 bytes | Minor version, 1 |
| 8 | 4 bytes | Section count, at most 64 |
| 12 | 4 bytes | Total envelope length |
| 16 | 16 bytes per section | Directory entries, followed by contiguous payloads |

Each directory entry contains `kind: u16`, `version: u16`, `flags: u32`,
`offset: u32`, `length: u32`. Flags 0 and 1 mean optional and required. Kinds are
nonzero and unique; section offsets must follow the directory and prior payloads
without gaps. The reader rejects trailing bytes and unknown required sections.
The native execution section must be required and have a supported schema.

| Execution schema | Payload | Envelope budget |
| --- | --- | --- |
| 1 | UTF-8 JSON, legacy | 1 MiB |
| 2 | Bounded CBOR, legacy binary profile | 1 MiB |
| 3 | Bounded CBOR, library profile | 8 MiB |
| 4 | Bounded CBOR, expanded library profile | 16 MiB |

The current Rust writer produces standalone schema 3, switching to 4 above the
8 MiB envelope threshold. It encodes the module directly, without a JSON intermediate.
Schemas 3/4 are accepted through the library-capable admission path. Older readers
need not accept newer schemas; rebuild with matching tooling rather than relabeling bytes.

## Binary payload

The binary payload serializes the runtime metadata object model using a restricted
[CBOR encoding (RFC 8949)](https://www.rfc-editor.org/rfc/rfc8949.html). It is not a
packed ECMA table heap or a native-memory dump. The reader requires definite lengths,
minimal integer/length arguments, UTF-8 text keys and unique map keys. It rejects
unsupported kinds, including tags, byte strings and floating-point CBOR values.
Floating constants use their model-specific representation rather than raw CBOR floats.

The profile limits nesting to depth 64 and nodes to 262,144 for legacy binary or
2,097,152 for library payloads. The library profile admits full unsigned 64-bit
integers. Profile validation precedes deserialization into the semantic model;
unknown model fields are rejected where the model declares strict field admission.
The implemented layout is defined by [native_binary.rs](../src/native_binary.rs),
[metadata.rs](../src/metadata.rs) and [metadata_origin.rs](../src/metadata_origin.rs).

## PE transport and consistency

The PE path wraps NEOX in the `#Neo` metadata stream. A metadata version marker begins
`neoCLR.NEOX.0.1;sha256=` followed by 64 lowercase hexadecimal digest characters.
The reader binds the metadata streams, ordered by name, using SHA-256 with a domain
prefix and length-prefixed names/payloads. This detects inconsistent stream contents;
it is not authentication or a trusted publisher signature.

Admission validates PE layout, stream ranges, alignment, duplicates, overlaps and
padding. The current profile rejects signatures and overlays. PE images are bounded
at 16 MiB; schemas 1/2 additionally retain the 4 MiB legacy image bound. NEOX may
have up to three zero padding bytes within its PE stream, outside its declared length.

**Native execution is authoritative in `#Neo`.** The runtime does not execute the
CLI method bodies in this wrapper. A CLI tool being able to open the PE does not
mean it can understand or execute the native payload. The temporary transport permits
existing PE tooling around a native model, at the cost of an additional representation
and consistency checks. Moving authority to standard CLI tables/bodies with explicit
extensions remains a design direction, not completed behavior.

## Contents and ownership

The format-5 module carries a name/revision, dependency references, optional entry point,
assembly manifests, type definitions and functions. Types and functions retain
signatures, generics, constraints, definition/reference identities, source origins
and applicable member metadata. Bodies carry typed instruction records. Runtime IR
branch indices and field indices must not be mistaken for ECMA byte displacements
or metadata tokens. Original metadata tokens and physical scopes are separate facts.

Assembly identity owns declarations. Logical declaration modules organize top-level
types, functions and constants; type-owned members retain their declaring type.
The manifest's `declaration_modules` version-1 table preserves explicit module names,
including empty modules. A module name plus its owning assembly identifies that
logical container. The existing `modules` list instead describes physical images.
Neither a dotted name nor a logical module creates a separate load lifetime.
See [declaration modules](declaration-modules.md) for validation and older-input projection.

```text
Assembly identity
  +-- physical metadata image(s): token/source scope
  +-- declaration_modules (version 1)
       +-- logical module name
            +-- top-level type --> fields, methods, properties
            +-- free function --> signature + instruction body
            +-- constant --> typed literal
```

## Admission is more than decoding

Container checks establish framing; payload checks establish encoding; dependency
resolution establishes owners and referenced definitions; typed verification checks
executable bodies. Successful decoding alone establishes none of the later guarantees.
Introspection and compiler import can inspect metadata without running application code.
See [architecture](architecture.md) and [IL inspection](il-inspection.md).

The maintained implementation evidence includes [container tests](../tests/metadata_container.rs),
[origin tests](../tests/metadata_origin.rs), [generic metadata tests](../tests/generic_metadata.rs)
and the binary reader's unit tests. These are existing evidence, not a fresh full-suite
qualification by this documentation change.

## Baseline and open direction

[ECMA-335, partitions II and III](https://ecma-international.org/publications-and-standards/standards/ecma-335/)
provides the CLI metadata and CIL baseline used by the project's recorded design research.
CBOR supplies object encoding, not type-system or instruction semantics (RFC reviewed
2026-10-09). Reusing ordinary CLI tables/opcodes where their meaning fits remains the
intended direction. The current object payload makes experiments and direct model
round trips practical, but requires coordinated reader/writer updates and does not
provide standard CLR execution, full CLI tooling interoperability or a frozen ABI.
See the [design comparison and migration limits](design/extended-cli-metadata.md).

## Init accessor extension (development, 2026-10-10)

Native property declarations optionally carry `init_only: true` (missing is false).
It requires an instance setter; the accessor association identifies a compiler-only
initialization restriction and grants that method the declaring type's readonly
field-write privilege. It adds no runtime freeze or new call instruction. Older
strict readers reject the new field. Both container codecs preserve the semantic
model. See [init accessors](init-accessors.md) for CLI projection, enforcement limits
and migration requirements.


## Development static storage (2026-10-14)

The runtime model now admits optional `static_fields` rows on a type, separate from
its instance `fields`. Each has `name`, `ty`, optional `visibility` (public by
default), and optional `readonly` (false by default). Structured `ldsfld`/`stsfld`
operands contain `owner` (a type signature) and `index` (static ordinal); their
stack effects are 0→1 and 1→0. Generic signatures substitute the declaring owner's
arguments. See [implementation scope and remaining layers](runtime-static-storage.md).
This initial interpreter slice does not yet implement type initializers, textual
assembler syntax, the C# metadata tooling, Raven emission or JIT/AOT operations.
It is not a new wire-version guarantee; matching development tools are required.

## Opaque interpreter memory views (development)

Rust `TypeDef.memory_view: Optional<MemoryViewKind>` is serialized only when present.
Values are `slice`, `read_only_slice`, `memory`, `read_only_memory`; old artifacts
without the field are unchanged. The enum's `name()` returns the required canonical
System name and `is_borrowed()` identifies the two slice kinds. Canonical names
without this metadata are rejected, as are mismatched identity/shape declarations.
See [admission and lifetime rules](native-memory-views.md) and the
[neoIL directive](neoil.md#interpreter-memory-view-declarations-development).
The experimental native metadata writer/reader preserves this contract through
`TypeBuilder.SetMemoryView`, `TypeDefinition.MemoryView` and
`NominalTypeInfo.MemoryView`. The CLI reference projection rejects view-bearing
assemblies; no empty-record substitute is permitted. Native metadata support does
not imply JIT/AOT ABI support.

### Extended CLI array cast operands (2026-11-26)

Array isinst/castclass operands use TypeSpec tokens containing standard SZARRAY
signatures, recursively for jagged arrays. No #Nex feature or signature extension
is required. Runtime type checks retain existing exact-element identity and
mutable-array invariance. See [validation](validation/cli-array-casts-20261126/README.md).

### Extended CLI tuple construction (2026-11-26)

NewTuple writes newobj (0x73) with a MemberRef whose parent is the structural tuple
TypeSpec. Its intrinsic .ctor signature is HASTHIS/default, void return, and the
ordered element types as parameters. No additional #Nex bit or opcode is added.
The runtime loader validates the entire signature and lowers newobj to the existing
tuple construction operation; direct call/callvirt to this intrinsic is not admitted.
There is no nominal tuple TypeDef or user constructor body. See
[encoding rationale and validation](validation/cli-tuple-construction-20261126/README.md).

### Extended CLI generic isinst (2026-11-26)

An isinst generic operand is a TypeSpec containing VAR or MVAR, validated in its
method/owner scope. It does not introduce a new signature element or #Nex feature.
The generic test retains Object storage until specialization; a value match returns
the original box and a reference match the original reference. Generic castclass
remains outside this slice. See [validation](validation/cli-generic-isinst-20261126/README.md).
