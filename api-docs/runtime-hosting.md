---
title: Experimental runtime hosting
---
# Experimental runtime hosting

Development API (2026-10-05), on `codex/extended-cli-metadata`. These Rust APIs are
host-only; they are not guest System members or a stable native hosting ABI.

## PE metadata admission (development, 2026-11-14)

```rust
pub fn metadata_container::decode(image: &[u8]) -> Result<Module, Fault>;
pub fn metadata_container::decode_modules(images: &[&[u8]]) -> Result<Vec<Module>, Fault>;
pub fn metadata_container::load(image: &[u8]) -> Result<Module, Fault>;
```

`image` is a complete PE metadata image. `decode` now accepts the bounded ordinary
CLI profile as well as recognized legacy #Neo containers. In the ordinary profile,
CLI tables, signatures, local MethodDef tokens and method bodies are authoritative;
there is no duplicate native payload. It retains assembly/module identity and source
method tokens, validates stack/local/return rules, and returns the internal runtime
Module without executing code. Full linking and runtime verification remain separate.

`load` adds existing bundled-System validation. For explicit dependency sets, pass
`assembler::ModuleInput::MetadataPe(image)` to `assembler::read_linked_modules`, then call
`verify()` on the returned program for typed verification. The input variant name covers both supported PE formats.
Malformed images, unsupported tables/signatures/instructions or unknown streams return
Fault. A #Neo marker/stream selects the legacy path and cannot fall back to ordinary
CLI after a validation failure. Existing NEOX/JSON inputs remain supported separately.

The ordinary profiles admit scalar methods and bounded local classes/structs,
Int32 fields, constructors and exact nominal signatures. Nominal consumers require
an explicitly supplied Object/ValueType foundation. This is not general .NET
assembly loading; see the [full limits and executable
example](../docs/cli-metadata-profile.md). No managed type/member signatures change.

## Explicit PE dependency sets (development, 2026-11-21)

`decode_modules(images)` decodes a supplied set of complete PE images and returns
owned Modules in the same order. Empty input returns an empty vector. At most 256
images and 65,536 collected nominal definitions are admitted, in addition to existing
per-image limits. Inputs remain borrowed during decoding; no filesystem discovery or
implicit core selection occurs. All output is returned together, or a Fault.

Ordinary CLI declarations are collected in bounded passes before dependent body
lowering. Imported CLASS/VALUETYPE signatures use the exact AssemblyRef-selected
provider's declaration category. Every nominal image is rechecked against the complete
catalog before lowering, including images collected in earlier passes. Missing or
mismatched dependencies, duplicate nominal CLI provider identities, inaccessible types,
contradictory categories and invalid bodies fail. Linking and full runtime verification
remain required after decoding; this method does not execute guest code.

Current limits: mutually dependent unresolved value declarations cannot yet be
collected. Ordinary imported structs now support box/isinst/unbox.any and ldobj/stobj
with provider-resolved storage. Imported primitive storage beyond existing String
support and imported enum/generic/structural value operands remain unsupported. Legacy #Neo images decode normally but do not
supply declarations to this CLI catalog; NEOX/JSON/source inputs are not accepted by
this PE-only method. Single-image `decode` retains its prior unresolved-import behavior.

Use `assembler::read_modules` or `read_modules_with_object_root` for mixed inputs:
they batch their PE inputs through this method and then perform their existing linking
checks. The native code generator uses the same PE-set path for its root and explicit
`--module` inputs. A separately supplied System artifact still follows its existing
load path and is not automatically a CLI declaration provider.

## CLI assembly identity and native scope projection (2026-11-14)

```rust
metadata::ModuleReference::Assembly {
    name: String,
    revision: String,
    assembly: String,
}

// With the native-metadata feature:
pub fn native_metadata::normalize_scoped_types(
    context: &Module,
    source: &Module,
) -> Result<Module, Fault>;
```

The Assembly variant retains a CLI AssemblyRef identity in the runtime model.
`name` and `revision` select the supplied module exactly; `assembly` is the canonical
full identity including version, neutral culture and public-key token. Linking
requires a matching assembly manifest on that module. Missing dependencies,
revision differences or identity mismatches return Fault. Identity matching does
not authenticate a signature. Name/Exact variants retain their previous behavior.
The new enum variant affects exhaustive Rust matches; native envelopes containing
it require matching readers. No managed API or CLI table encoding changes.

`normalize_scoped_types` returns a copy with scoped type uses bound against the
context's original definition identities using the runtime binder. Unknown/mismatched
scopes and invalid type expressions return Fault. It preserves source artifacts and
definition IDs and retains existing nominal `Array<T>` signatures for the compiler's
separate array handling. It does not add array conversions. Native codegen calls it
**after** original load-set verification and
**before** relocation; it does not replace reference/access/ancestry/body checks or
grant access to otherwise unavailable members. It is an unstable compiler integration
API rather than a guest reflection API.

## Explicit Object-root loading

```rust
impl LoadedProgram {
    pub fn with_modules_and_object_root(
        module: &Module,
        library: &Module,
        dependencies: &[Module],
        object_root: &metadata::TypeDefId,
    ) -> Result<Self, Fault>;
}

pub fn assembler::read_linked_modules(
    inputs: &[ModuleInput<'_>],
    library: &Module,
    object_root: Option<&metadata::TypeDefId>,
) -> Result<(Vec<Module>, LoadedProgram), Fault>;

pub fn assembler::read_modules_with_object_root(
    inputs: &[ModuleInput<'_>],
    library: &Module,
    object_root: &metadata::TypeDefId,
) -> Result<Vec<Module>, Fault>;
```

- `module`, or the first reader input, is the application. Additional inputs are
  dependencies. `library` is the retained `System` module without an entry point.
- `object_root` selects a library definition by exact module name, optional revision
  and zero-based type row. It cannot select an application definition. The host must
  obtain this identity from its validated dependency catalog; a row is not stable
  across rebuilds and a revision label does not itself authenticate artifact contents.
- The selected definition must be the only `System.Object`, public, abstract,
  fieldless, non-sealed, nongeneric, top-level, reference Record, with no base.
- Required slots are public concrete virtual instance `String ToString()`,
  `Boolean Equals(System.Object)` and `Int32 GetHashCode()`, with ordinary receivers
  and parameters and no generic/interface implementation contracts.
- Missing/duplicate roots, wrong identities, incompatible shapes/slots, malformed
  modules, missing references and inaccessible uses return `Fault` during loading.
  Existing visibility, native-service and instruction validation still applies.
- With explicit selection, `System` may refer to supplied dependencies. Its reference
  list and uses are validated against the complete load set. Default loading retains
  its self-contained System requirement.

`read_linked_modules` returns the separate artifacts in input order alongside the
validated, immutable program for that load set. Pass `None` for ordinary loading.
Hosts can execute or analyze that program directly. The artifact-only readers
discard the snapshot. Typed verification remains a separate call to `verify()`.

Selection is load-context state, never serialized in JSON, NEOX or PE/#Neo. It must be
supplied again after reading artifacts. Existing `read_modules`, `with_library`,
`with_modules`, `new` and free execution helpers do not select an external root.
The CLI and Raven driver do not yet expose the option. Source Object compilation and
metadata-writer root authoring remain pending.

The Rust `Module` now includes private transient context. Hosts previously using
struct literals must construct artifacts through assembler/metadata readers or JSON
deserialization; existing public metadata fields remain accessible. This is a Rust
source-compatibility change, not an artifact-format change.

## Example

Given application/System/Core artifacts whose identity catalog identifies the Object
row in Core, select it explicitly:

```rust
let root = neoclr::metadata::TypeDefId {
    module: "Core".into(),
    revision: Some("r1".into()),
    index: 0,
};
let program = neoclr::LoadedProgram::with_modules_and_object_root(
    &application, &system, &[core], &root,
)?;
program.verify()?;
let execution = program.run(neoclr::Limits::default())?;
```

The matching revision and artifact-loading cases execute in
`tests/object_root_identity.rs`. See the repository's `docs/loaded-program.md` for
snapshot/execution lifetime and resource limits. This API does not authorize native
P/Invoke; existing safe/unsafe execution boundaries remain unchanged.

<a id="structural-composition-identity-keys-development-2026-10-14"></a>

## Structural composition identity keys

On `codex/structural-union-intersection`, the Rust `TypeIdentity` enum adds:

```rust
Union(Vec<TypeIdentity>),
Intersection(Vec<TypeIdentity>),
```

`LoadedProgram::resolve_type_identity(&Type) -> Result<TypeIdentity, Fault>`
(and the existing free resolution helpers) resolve admitted composition signatures
in the standard runtime. Each constituent preserves its
resolved definition key, including module/revision, row and generic arguments.
Union and intersection keys are distinct; same-kind flattening, sorting and
deduplication follow existing signature normalization. Duplicate-only compositions
resolve to the surviving type. Mixed nesting is preserved. This is structural
signature identity, not equality inferred from assignment or nominal ancestry.

Compositions nested inside admitted closed reference generic arguments retain their
keys. Invalid, inaccessible, unresolved, open or disabled compositions return Fault;
existing sealed-bound rules apply before intersection normalization. Keys belong to
one resolved build and are not persistent cross-build identifiers. The new enum
variants require downstream exhaustive Rust matches to be updated. This identity change does not alter the serialized metadata format.

A composition has no nominal definition row or declaring type. Internal definition
token lookup returns no definition (token zero), never a constituent's token.
Guest construction now selects UnionTypeInfo/IntersectionTypeInfo in the experimental
interpreter, including nested descriptors inside admitted generic wrappers. See the
[guest contract](introspection.md#structural-composition-descriptors-experimental-2026-10-14).
Member and hierarchy queries remain unsupported for direct compositions. These host Rust APIs are
excluded from the guest RavenDoc selection and documented here.

<a id="host-composition-descriptors-development-2026-10-14"></a>

### Host composition descriptors

`LoadedProgram::describe_type(&Type) -> Result<TypeDescriptor, Fault>` now supports
admitted closed compositions in the standard runtime. `TypeDescriptor`
adds a public `constituents: Vec<TypeDescriptor>` field containing direct union
alternatives or intersection bounds in normalized signature order. Other types
return an empty vector. Inspect `identity` to distinguish Union from Intersection.

Each constituent is a complete recursive host snapshot with its own identity, name,
generic arguments and constituents. For `Box<union<Left,Right>>`, Box remains a
nominal descriptor with one generic argument; that argument has two constituents.
For `intersection<Box<Int32>,Left>`, the Box bound has its own Int32 generic argument.
Constituents are never reported as generic arguments of the composition itself.
Direct compositions have no declaring type. Their diagnostic names use
`union<...>`/`intersection<...>`; names are not identity keys. Normalization can
collapse a duplicate-only composition to its remaining nominal descriptor.

Resolution checks visibility, feature admission and constituent validity before
returning snapshots. Invalid inputs return Fault; inspecting snapshots neither
executes guest code nor grants construction/invocation rights. Rust callers
constructing TypeDescriptor literals must initialize the new field.

Guest type-token and TypeInfo providers retain the existing gate. In particular,
the Raven `TypeInfo.IsUnion` property is now reserved for structural unions, while
`NominalTypeInfo.IsUnionDeclaration` checks nominal metadata. Host description does
not by itself enable guest structural descriptors. The guest API
snapshot, native metadata encoding and CLI bridge are unchanged.

### Experimental structural generic bounds (2026-10-14)

In the standard runtime, metadata GenericConstraint.kind may hold
TypeBound(Type::Union(...)) or TypeBound(Type::Intersection(...)) with the existing
closed reference composition rules. Module::instantiated_fields and loaded generic
method resolution enforce any-of/all-of membership after substitution, including
full coverage of union arguments. Invalid arguments fault; bypassing verification
does not bypass method constraint checks. Default builds reject structural bounds.
The metadata preserves the structural bound, not multiple conjunctive nominal rows.
No new guest constraint reflection API is introduced. See
[validation and limits](https://github.com/marinasundstrom/neoCLR/blob/codex/structural-union-intersection/docs/experiments/composition-constraints/README.md).

## Provisional dynamic Function lowering (2026-10-16)

```rust
pub fn function_invocation::lower(
    module: &Module,
    service: &metadata::Function,
    shapes: &[metadata::Type],
) -> Result<metadata::Function, Fault>;
```

Experimental runtime/compiler helper, not a stable native hosting ABI. It validates
an `InvokeFunction` InternalCall contract and returns an ordinary checked IL adapter
for the supplied closed structural function shapes. The caller must supply the
reachable binding inventory and use the matching linked module. Duplicate shapes
are deduplicated. Invalid service/shape metadata returns Fault; unsupported runtime
inputs and signatures fault when the adapter executes. It neither executes code nor
changes its inputs. It preserves the service identity and signature, clears the
InternalCall flag and supplies the adapter body and initialized result local.
See [the primitive contract and validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/dynamic-function-invocation/README.md).


The provisional `function_invocation::lower` adapter also accepts the reserved
`neoCLR.Runtime.InvokeFunctionCheck(Object, Object[]) -> Int32` contract. It performs
no target call: status 0 means valid, 2 unsupported signature, 6 invalid receiver,
and 8 invalid arguments. JIT/AOT use the same closed-shape adapter as the interpreter.
This internal status protocol supports the public Result-returning FunctionReflection
facade and is not a stable host ABI.

## Provisional enum conversion lowering (2026-11-14)

```rust
pub fn native_metadata::enum_conversion_plan(
    module: &Module,
    service: &metadata::Function,
    owner: &metadata::Type,
    create: bool,
) -> Result<metadata::Function, Fault>;
```

Runtime/compiler implementation helper, not a stable hosting ABI or a guest API.
Validates an exact private `ReflectionEnumCreate(TypeInfo, Int32) -> Object` service
when `create` is true, or `ReflectionEnumValue(Object) -> Int32` otherwise. `owner`
must identify an Int32-backed enum in the supplied module. Returns ordinary IL for
exact enum construction/boxing or unboxing/numeric conversion, preserving the service
signature and clearing InternalCall. Invalid types or modified service contracts
return Fault. The plan neither executes code nor mutates inputs. Callers must use
the matching module, select the exact enum before execution, and provide checked
runtime TypeInfo for creation. This supports the [JSON numeric defaults](json-converters.md#jsonstringenumconvertertenum);
it does not reinterpret an integer box as an enum or expose private field names.

### Extended CLI function imports

Development Rust host contract, 2026-11-14:

```rust
pub struct FunctionImport {
    pub module: String,
    pub revision: String,
    pub namespace: String,
    pub returns: Type,
}
// Added to FunctionRef:
pub import: Option<FunctionImport>
```

An import constrains an ownerless nongeneric function reference to its external
module/revision/namespace and expected result. Existing `name` and `parameters`
identify the qualified overload; its containing module retains the exact assembly
identity requirement. The complete declaration must match, and ordinary linked
visibility checks still apply. `None` preserves existing unscoped references.
Return types validate the selected contract; they do not distinguish overloads.

The extended CLI decoder supplies this field from AssemblyRef-scoped MemberRefs;
callers do not guess a definition row in another image. Native selection resolves
it to an exact source definition before relocating IDs. Signature mapping retains
and maps the expected result. The field survives native envelope serialization.
Rust struct literals need the new field; native envelopes carrying it need matching
readers. The [byte contract](../../docs/design/extended-cli-v1.md) and
[compiler-facing persistence API](experimental-metadata.md#extended-cli-persistence)
describe the profile and existing load-set collision limitation.
