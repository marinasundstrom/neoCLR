# Compiler and runtime notes from the API guides

These notes preserve implementation and qualification details from the development reference. Version-specific limits describe the work at the time.

## Garbage collection

### Native metadata consumers

Separately compiled consumers can use the source-built GC facade for counters,
collection and KeepAlive, including `KeepAlive(null)`. The matching compiler and
metadata tools preserve the nullable parameter annotation across assembly boundaries.
This metadata contract does not add pinning or change the reachability rules above.

### Compiled runtime-await experiment

The explicit macOS ARM64 runtime-async JIT/AOT POC also binds `GC.Collect()`.
Collection visits published roots on both active and parked compiled stacks; the
existing nonmoving collector still scans object payloads conservatively. This does
not provide native implementations of the counter properties or `KeepAlive` above.
Those remain gaps in this profile. [Qualification and limits](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/runtime-async/README.md#compiled-runtime-suspension-jit-and-aot--2026-10-11).

## Tuples

### Resolved host tuple descriptors (development)

In the standard runtime, `LoadedProgram::resolve_type_identity` returns
`TypeIdentity::Tuple(Vec<TypeIdentity>)` for admitted closed tuple signatures.
Element keys retain resolved nominal identities where applicable. Order, repeated
elements and nesting contribute to identity; a one-element tuple differs from its
element. The tuple has no TypeDef or nominal metadata token.

`LoadedProgram::describe_type` returns a `TypeDescriptor` with ordered
`tuple_elements: Vec<TypeDescriptor>` and a recursive `tuple<...>` name. Each element
has its own descriptor. `generic_arguments` and `constituents` remain empty for a
tuple; `tuple_elements` is empty for other shapes. These APIs use the same feature,
closedness, arity and element-admission checks as executable tuples, returning
`Fault` for unsupported signatures. Descriptor access does not grant layout or
construction rights. This host inspection underlies the guest `TupleTypeInfo` provider.
Unlike .NET ValueTuple reflection, the tuple itself has no nominal generic definition.


### TupleTypeInfo (development)

`System.Introspection.TupleTypeInfo`
extends `TypeInfo`. Its read-only `ElementTypes: Sequence<TypeInfo>` property
returns a snapshot in positional order, including repeated types and recursive
`TupleTypeInfo` descriptors for nested tuples. It is not a nominal generic type;
elements are separate from `GetGenericArguments`. `IsValueType` is true and
`IsUnion` is false. Element labels are not part of runtime identity.

`ElementNames: Sequence<string>` returns a fresh snapshot of effective names in
matching positional order. Declared native names are preserved; an unnamed position
uses `ItemN` (one-based). Equal tuple types can expose different names because each
signature retains its descriptive metadata. This query does not distinguish an
explicit `ItemN` label from the same synthesized default; host signature APIs retain
that distinction. Identity-only handles cannot recover declared names.

Requires the standard runtime and the matching native source library.
There is no public constructor. The runtime selects this provider when a type handle
contains an admitted structural tuple signature. The same arity, closedness and
element-admission limits apply as for tuple execution. Unsupported signatures fault.
Nominal `System.Tuple<T...>` descriptors do not implement this interface. Synthesized
field/constructor introspection, nominal module ownership, native layout and unrestricted
Raven tuple emission remain incomplete. Do not infer those APIs from ElementTypes.

The executable [Raven consumer](https://github.com/marinasundstrom/neoCLR/blob/codex/structural-union-intersection/docs/experiments/structural-tuples/TypeInfo.rvn)
checks ordered duplicates, nested names, value classification, equal renamed types and
repeated snapshot queries. A documented test fixture substitutes two native tokens;
this validates guest introspection, not compiler tuple lowering.


### Native tuple element names (2026-10-14 development)

Rust `metadata::Type::Tuple` now contains `metadata::TupleSignature`. Its
`new(elements: Vec<Type>, names: Vec<Optional<String>>) -> Result<Self, Fault>`
constructor stores native names directly. `names() -> &[Optional<String>]` returns
the declared names; empty means entirely unnamed. `element_name(index: usize) ->
Optional<String>` returns the declared name or positional `ItemN`, and returns None
for an out-of-range index. `From<Vec<Type>>` creates an unnamed signature; callers
constructing the old variant migrate to `Type::Tuple(elements.into())`. Deref and
borrowed iteration expose the ordered element types.

A nonempty name vector must have one entry per element. Names must be nonempty,
NUL-free, at most 1024 UTF-8 bytes and unique after unnamed positions receive their
`ItemN` fallback. These bounded validation rules are provisional development limits.
Invalid names/counts return Fault; malformed named serialized shapes fail decoding.
The existing one-to-256-element and nesting checks still apply during normalization.

Named signatures encode as `{"Tuple":{"elements":["Int32","Int32"],"names":["x","y"]}}`.
Unnamed signatures retain `{"Tuple":["Int32","Int32"]}`. Matching native readers are
required for the new object payload; the updated experimental C# reader supports
it while older readers reject it. This is
direct signature metadata, without a nominal carrier or tuple-name attribute.

Equality/hashing of TupleSignature and Type ignore names recursively; TypeIdentity
also remains the ordered element identities. Names are preserved through native
serialization, scope binding and type/method/Self substitution.
`TypeDescriptor::tuple_element_names: Vec<Optional<String>>` returns names in the same
order as `tuple_elements`, including None for unnamed elements; non-tuples return
an empty vector. Descriptors obtained from differently named signatures retain their
respective names while their `identity` values compare equal. Identity alone cannot
recover names: consumers must retain the descriptive signature/descriptor rather
than intern it solely by structural identity. Synthesized runtime field layouts use
declared names with the existing `ItemN` fallback.

Unlike the CLR's ValueTuple/name-attribute representation, native names need no
attribute decoding. The cost is an expanded signature payload and explicit separation
of descriptive metadata from equality. Guest ElementNames and Raven tuple import
now preserve these names; named assembler syntax remains a follow-up.
C# authoring/reading/import and Raven native emission now preserve names; see
[the C# contract](../experimental-metadata.md#native-tuple-names-in-c-authoringimport-2026-10-14-development). Existing positional guest element
queries and execution remain supported. Focused tests prove exact name roundtrips,
equal identity/hash under renaming, name-preserving substitution, host descriptors,
invalid-name rejection and interpreter parameter compatibility (result 42).

### Raven native binding contract (development)

Raven hosts select `CompilationOptions.NeoCLR`; structural tuples require no additional switch. `ITupleTypeSymbol` exposes
ordered fields and names with `UnderlyingTupleType == null`, no nominal declaration
or constructors, and empty TypeArguments. Positional ItemN aliases are available.
Names do not affect structural equality/hash; substitution preserves names. CLI
emission rejects this profile. Ordinary .NET tuple APIs are unchanged.

Local-rooted element mutation supports nested writeback and preserves copies;
immutable let roots and nonlocal roots are rejected. The current native emitter
still admits only closed scalar/nested elements. The nominal runtime tuple declarations have been removed. Historical CLI bridge
fixtures are compatibility tooling, not executable native API declarations.
These are compiler-host contracts, documented in Raven's runtime-contract and
neoCLR integration guides; they do not add a guest class-library API.

### Native execution development

The structural branch admits ordered tuple storage in the shared native backend.
macOS ARM64 AOT tests cover nested integer/floating-point tuples, copying, calls,
returns, element mutation through managed addresses and default initialization.
Elements use the existing private eight-byte scalar slots, capped at 256 flattened
slots. Tuple construction itself allocates no heap carrier. Element names remain
metadata; positional access and compatibility are unchanged.

Nested tracing recipes retain reference slots and omit numeric slots. This bounded
storage slice does not complete native tuple reflection, boxing, array storage,
Windows qualification or full Raven application integration. Direct JIT tests also execute two- and sixteen-integer tuple copy/call workloads;
managed-host and collector qualification remain open. These are
integration gaps, not permanent restrictions of structural identity.

Initial AOT microbenchmarks compare two- and sixteen-integer tuples with equivalent
nominal records: each pair emits byte-identical native objects with no allocator
imports. This is evidence for those copy/call workloads, not a general performance
guarantee. Reference-bearing values, boxing and union workloads remain unmeasured.

Development native specialization also admits tuples as closed generic arguments
and inline fields of nominal records. Recursive cycles and the flattened-lane budget
remain checked. See the [native structural qualification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/native-structural-types/README.md).

## Pointer binding and callable metadata

### Structural pointer binding experiment

Main includes development interpreter/neoIL address mapping
through `function.bind.native`. It produces the existing structural Function type,
not a delegate. [Contract and restrictions](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-interop.md#structural-native-function-bindings-development).
No new guest attribute or RavenDoc type is introduced.

The Rust metadata API adds `metadata::NativeAbi` and
`Instruction::BindNativeFunction { function_type: Type, abi: NativeAbi }`. The ABI
record has public fields `calling_convention: CallingConvention`,
`string_marshalling: Optional<NativeStringMarshalling>`,
`parameter_marshalling: BTreeMap<String, NativeMarshalling>` and
`return_marshalling: Optional<NativeMarshalling>`. `From<&NativeImport>` copies only
ABI/conversion fields, excluding library/export identity. Validation uses the same
rules as named imports; zero-based keys must be canonical decimal strings. The
function_type must be a supported structural Function signature. The instruction
consumes a pointer and produces that signature's Function value. Unsupported shapes,
conversions and output contracts fail validation; null/tracked data addresses fail
at binding. Loading metadata never resolves the pointer.

Trusted execution is required both to bind and invoke. Native wrappers retain the
loaded library owners, but external pointers still need an explicit host lifetime
guarantee. Clones share binding identity; independent mappings are distinct.
Direct scheduler submission requires a managed wrapper. The independent C# metadata
API and Raven emitter do not yet author this instruction; public AOT exports and
sidecar generation remain [design work](https://github.com/marinasundstrom/neoCLR/blob/main/docs/design/native-import-export-contract.md).


<a id="callable-abi-metadata-development"></a>

### Callable ABI metadata

Both Rust `metadata::NativeImport` and `metadata::NativeAbi` additionally expose:

| Field | Type and meaning |
| --- | --- |
| `callback_parameters` | `BTreeMap<String, NativeAbi>`: canonical zero-based parameter index to that callable's independent ABI. Empty by default and omitted in serialization. |
| `function_return` | `Optional<Box<NativeAbi>>`: ABI of a returned native pointer mapped to the declared structural Function. None by default and omitted in serialization. |

`From<&NativeImport>` copies these fields as well. The new public fields require
updates to Rust struct literals; wire records without them retain their previous
meaning. A matching runtime is required for records containing them. No new guest
attribute or generated RavenDoc type is introduced; this manual entry documents the
experimental Rust API. The independent C# metadata API now authors the bounded
scalar subset through NativeCallbackDefinition, CallbackParameters and FunctionReturn;
see [host API reference](../experimental-metadata.md#native-imports-development-2026-10-12).

## Object equality design

### Direction under review

The intended baseline is .NET-compatible reference/value semantics. Class display,
reference identity and class equality/hash have bounded implementations. General
boxed-value dispatch still has coverage gaps. Raven record classes support integer,
string and nested components with generated equality, hashing, display and deconstruction. Generic/inherited records and
nullable string/value and arbitrary component types are not supported by this target contract. See Microsoft's
[Object contract](https://learn.microsoft.com/en-us/dotnet/api/system.object?view=net-10.0)
for the comparison baseline; neoCLR does not yet provide that entire surface.

System.Runtime.Value remains the explicit erased-payload carrier described above. Shallow
cloning, finalization and broad implicit boxing remain outside the supported surface.

Application classes retain Object as their metadata base. A class
that supplies ToString should declare an override; same-name hiding is rejected by
the current importer/runtime profile. Use matching reference/library artifacts.

<a id="hashcode-and-records-development"></a>

## Host dispatch

### Host class dispatch helper (development 2026-10-11)

`neoclr::native_metadata::class_implementation(module: &Module, concrete: &metadata::Type,
contract: &metadata::Function) -> Result<metadata::Function, Fault>` resolves a class
virtual slot using the interpreter's ancestry rules. Use a verified complete load set.
It returns the concrete or inherited implementation, preserving the declaring owner;
invalid receiver ancestry, a nonvirtual contract or an unimplemented abstract slot
returns a Fault. It does not invoke the method or permit dynamic loading.

This host-only helper supports AOT target selection and is not a guest reflection
member. AOT keeps direct base calls separate from virtual dispatch, matching CLR
call/callvirt semantics. Native metadata's `TypeDef.is_sealed` now means the type
cannot be inherited; verification checks all definitions, even unreachable ones.

## Embedding the console

### Embedding

The CLI opts into process standard streams. Rust Console implementations can add
`write_bytes(error, bytes)` and `flush(error)`; `error = true` selects stderr.
Their default implementations return Unsupported. A host must implement these
hooks to support Console.Write or stream-based output; line-only hosts can still
support WriteLine.
The current isolated-worker output host and debugger do not implement the byte
output hooks; these calls return IoFailure there. Worker stream forwarding is not supported.

Without a supplied host, Execution.stdout and Execution.stderr retain exact bytes.
Execution.output retains the line records from WriteLine and joined workers;
it is not a complete rendering of the byte channels. With live host I/O, captured
channels are empty. Neither channel is implicitly redirected to the other.

## Terminal host

### Terminal input host foundation (development)

The Rust host API offers a scoped POSIX input transport, now used by the public key reader below. Windows and async scheduler integration remain pending. The grapheme text reads above use the existing stream provider. The host types are documented here manually because
RavenDoc renders class-library metadata, not the Rust embedding crate.

| Rust API | Contract |
| --- | --- |
| `Console::capabilities() -> ConsoleCapabilities` | Non-mutating discovery; custom hosts default to no capabilities. |
| `ConsoleCapabilities` | Boolean `input_is_terminal`, `output_is_terminal`, `error_is_terminal`, `terminal_input`; no encoding or protocol inference. |
| `Console::open_terminal(TerminalOptions) -> io::Result<Box<dyn TerminalInput>>` | Exclusive scoped input; unsupported by default and on redirected Stdio input. |
| `TerminalOptions { capture_interrupts: bool }` | Defaults to false; POSIX true captures all ISIG characters, including Ctrl+C/quit/suspend. |
| `TerminalInput::try_read(&mut self, &mut [u8]) -> io::Result<TerminalRead>` | Nonblocking bytes into caller storage; `Pending`, `Data(usize)` or `End`. Empty buffers fail. |
| `TerminalInput::read(&mut self, &mut [u8], Optional<Duration>) -> io::Result<TerminalRead>` | Synchronous wait: None waits indefinitely, duration returns Pending on timeout, zero tries immediately. POSIX uses OS readiness; other hosts default to Unsupported. Same buffer/closed errors as try_read; unrepresentable deadlines are InvalidInput. |
| `TerminalInput::close(&mut self) -> io::Result<()>` | Restores modes and releases input; retryable on restoration failure, idempotent after success. Drop makes a best-effort attempt. |

`StdioConsole` shares ownership across instances, rejecting concurrent terminal or
legacy byte readers with `WouldBlock`. Raw bytes retain their native encoding.
No String or Promise is created per read. Mode restoration requires orderly cleanup;
process signals/forced exit do not run Drop, and interrupt cancellation remains open.
The [host implementation and validation](https://github.com/marinasundstrom/neoCLR/blob/main/docs/console-io.md#development-terminal-host-transport--2026-10-20)
cover errors, platform limits and a runnable byte diagnostic. Managed signatures and
reference snapshots are unchanged by this host-only foundation.

## Host strings and memory views

#### Rust host String payloads

`Value::String` holds the immutable `StringValue` host type. Construct it with
`Value::String(owned_text.into())` or `Value::String("text".into())`. Cloning
retains the text owner. `as_str()` borrows text; `into_owned()` returns a Rust
String, copying only when other owners remain. A retained host Value keeps its text
alive after heap collection. This host representation is not a new guest type and
does not enable String ReferenceEquals. Array budgets still count text bytes per
logical occurrence; GC object counts exclude these text allocations.

#### Rust host memory-view payloads

Development-only `Value::MemoryView(MemoryView)` is an opaque interpreter payload.
`MemoryView` exposes no public constructor, fields or memory-access methods; the
runtime creates it internally. It implements `Clone`, `Debug` and `PartialEq`.
Rust hosts with exhaustive matches on `Value` must handle the added variant.
Cloning preserves the owner/window and access capability. Host equality compares
view kind, owner, bounds and readonly capability, not element contents; this is
not a guest equality operator. `Value::ty()` reports the intended closed generic
Span/ReadOnlySpan/Memory/ReadOnlyMemory type, but does not register a guest type.

Borrowed views reject heap/field/array storage and erasure, including empty views
and views over heap-owned arrays. Persistent views can be stored; normal VM tracing
follows their owner. Holding a Rust Value does not itself root its managed owner.
Host publication validates the execution heap, and expired owners fault. Immutable
UTF-8 views share the String owner and are borrowed capabilities for storage checks.

Nominal metadata admission and interpreter suspension rules are implemented.
Public Raven APIs are implemented; native execution currently covers a bounded array-backed byte-view subset. This payload is not a
supported host factory; checked guest factories are documented in the
[memory-view reference](../memory-views.md). See
the [implementation status](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-memory-views.md).


With the `native-metadata` feature, the Rust compiler bridge exposes `retain_memory_view_shape`
(target TypeDef, source Module, source index, lowered type arguments) and
`memory_view_element(&TypeDef) -> Optional<&Type>` for private specialization IR.
Retention validates the source opaque declaration, matching view kind and unary
arity; errors return Fault. Ordinary types are unchanged. Callers supply verified
source IR and lowered arguments. The retained element is remapped by
`restore_interface_proofs` alongside other private type facts. These facts are
omitted on serialization and rejected if supplied as metadata fields. They grant
no native ABI or execution rights on their own. Selection and value profiling now
admit exact array-backed byte-view shapes with a dedicated owner/offset/length layout;
other view shapes remain rejected.


#### Private native byte-window helpers

`runtime/native/memory/memory-views.h` declares the provisional `neoclr_byte_view`
carrier (`owner`, `offset`, `length`, `kind`) and these internal C entry points:

- `neoclr_byte_view_create_v1(context, array, start, count, kind, output)`.
- `neoclr_byte_view_create_all_v1(context, array, kind, output)`: validates the owner and borrows its entire length.
- `neoclr_byte_view_slice_v1(context, view, start, count, output)`.
- `neoclr_byte_view_convert_v1(context, view, kind, output)`.
- `neoclr_byte_view_get_v1(context, view, index, outputByte)`.
- `neoclr_byte_view_set_v1(context, view, index, byte)`.
- `neoclr_byte_view_copy_v1(context, source, destination)`.

They return Int32 native fault codes: zero on success, IndexOutOfRange (8) for
invalid windows/indexes, RuntimeError (3) for invalid storage/capabilities or
uninitialized reads. Outputs and data remain unchanged on failure. Kinds are
Span, ReadOnlySpan, Memory and ReadOnlyMemory; conversion only restricts access
or borrows a persistent view. Start/count/index use signed 32-bit inputs.
The owner is a mutable byte-array allocation base from the live supplied context.
These are trusted compiler/runtime helpers, not a stable host ABI or public guest
factory. They do not root values, allocate, collect or authorize borrowed escapes.
Callers publish the owner across GC boundaries; empty nonnull windows also retain
it. Arena mode trusts allocation-base provenance; GC mode validates live ownership.
Copy transfers the entire source into the destination prefix with overlap-safe
snapshot semantics and no temporary allocation. It preserves the destination
suffix and both descriptors. Both views must be valid, the destination writable
and long enough, and every source byte initialized before any write occurs.
Only copied destination bytes become initialized. Short destinations return 8;
readonly destinations and uninitialized sources return 3. Empty copies still
validate both descriptors and destination capability. This is a private byte
kernel, not a public Raven CopyTo member or a generic reference-element copier.
The [native implementation status](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-memory-views.md#native-byte-window-kernel-2026-10-19)
records layout costs, tests and the bounded generated-code binding for persistent byte views.

## Interface metadata queries

Development native compiler metadata queries also expose
`native_metadata::interface_views(module, owner)` to the in-repository backend.
It reuses runtime interface closure and Self/owner substitution, without running
guest code. Native specialization retains concrete inherited interface views on
the implementing type; symbolic Self edges on an interface declaration are not
executable generic instantiations. This is an unstable build-time Rust helper,
not a guest reflection method or Native API ABI commitment.

## Module discovery in the backend

The unstable Rust backend bridge
`neoclr::native_metadata::type_module(&Module, &metadata::Type) -> Result<Value, Fault>`
produces the same module descriptor recipe without allocating a guest wrapper or
executing user code. Unknown types, absent/ambiguous catalog scope or invalid ownership
return Fault. It is an in-repository compiler helper, outside the guest API and
RavenDoc type selection; native snapshot factories materialize its result under
explicit retention.

The unstable helper
`neoclr::native_metadata::declaring_type(&Module, &metadata::Type) -> Result<Value, Fault>`
returns the interpreter's optional enclosing-type recipe. Top-level declarations
produce None; nested declarations preserve exact enclosing definition identity;
unknown types return Fault. The native adapter answers only explicitly retained
nongeneric declarations and faults for unretained handles. It grants no callable
rights. [Interpreter/JIT/AOT consumer and limits](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/declaring-type/README.md).
This backend-only helper is outside guest RavenDoc selection; guest signatures are unchanged.

The development helper
`neoclr::native_metadata::base_type(&Module, &metadata::Type) -> Result<Value, Fault>`
returns the interpreter's optional base-type recipe. Native `TypeInfo.BaseType`
queries use closed type tokens retained by the compiled program and return the same
base identity or None; unretained handles fault. This grants no constructor or
member invocation rights. The helper is outside guest RavenDoc selection and adds
no guest signature. See the [type-semantics experiment](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/type-semantics/README.md).

`neoclr::native_metadata::has_value_type_base(&Module, &metadata::Type) -> bool`
checks the validated fieldless ValueType ancestry contract, including intrinsic value primitives and the additional
Enum foundation for enum definitions. Native compilation can
preserve it across private Object-root renaming using a compiler-only proof that
serialized applications cannot supply. False means this special storage-category
exception is unavailable; it does not grant general reference-base inheritance.

The same unstable backend bridge provides
`module_assembly(&Module, identity: &str, name: &str) -> Result<Value, Fault>` and
`assembly_name(&Module, identity: &str) -> Result<Value, Fault>`. These validate
against the loaded catalog; missing assemblies or invalid module ownership return
Fault. The AOT adapter admits only retained ownership pairs/full assembly identities,
otherwise faults with `native assembly ownership metadata was not retained`.
These helpers do not enumerate assemblies, load dependencies, or grant invocation.
`assembly_modules(&Module, identity: &str) -> Result<Value, Fault>` returns the
complete declared logical-module recipe, rejecting absent assemblies and legacy
metadata without an explicit declaration table. The AOT adapter requires a matching
catalog root, otherwise faults with `native assembly module catalog was not retained`.
See the [private retention policy](https://github.com/marinasundstrom/neoCLR/blob/main/docs/declaration-modules.md#native-module-catalog-retention--development-2026-10-10).
Catalog retention admits module ownership/name queries, not the contained types or
callable bodies. No guest signature or RavenDoc type-selection change is required.

`executing_assembly(&Module, facade: &metadata::Function, caller: &metadata::Function)
-> Result<Value, Fault>` is an unstable backend recipe helper. It uses the interpreter's
scoped facade-skip rules and loaded catalog; missing caller/catalog metadata returns
Fault. It neither executes the supplied functions nor loads assemblies. The native
backend admits direct calls to the verified RuntimeContext getter. Binding the getter
itself as a function is unsupported and diagnosed; ordinary function callbacks whose
bodies query RuntimeContext retain their own assembly identity. The temporary lowering
adds a private caller-identity argument, preserving call/callvirt and receiver checks.
Source metadata and guest signatures remain unchanged.

The author's shared-namespace direction allows a module name to span referenced
assemblies. Current ModuleInfo identity and its singular Assembly property describe
an assembly-local contribution to that namespace. This does not require a separate
aggregate descriptor. These APIs must not be interpreted as exclusive ownership of
a namespace name; Namespace supplies the name and Module supplies scoped navigation.

## Module function selection

<a id="module-function-selection-bridge-development"></a>

#### Module function selection bridge

`native_metadata::module_function_definitions(&Module, identity: &str, name: &str)
-> Result<Vec<metadata::MemberId>, Fault>` is an unstable Rust backend helper, not
a guest ModuleInfo member. It returns ownerless function definition identities in
loaded metadata order for the exact assembly identity and module namespace.
It includes all visibility levels and generic definitions, but excludes type-owned
methods, child namespaces and instantiated generic bodies. Empty declared modules
return an empty list. Unknown assemblies/modules, missing or duplicate definition
identities and ambiguous legacy physical scopes fault. The native bridge requires
an explicit declaration-module table; inferred legacy namespace catalogs are rejected.

Selection executes no bodies, loads no dependencies and grants no AOT retention or
invocation rights. It supplies the definition keys needed for later signature and
attribute descriptors. The helper alone does not provide in-process TestAttribute registration; the guest
enumeration API is described below. This backend API is documented here
manually; it is outside RavenDoc's guest class-library assembly.


The same unstable backend module also exposes:

- `module_function_snapshot(&Module, identity: &str, name: &str, definition: &MemberId)
  -> Result<Value, Fault>`: a source-library MethodInfo recipe for an admitted free
  function, including its signature, parameter descriptors, token and module owner.
  DeclaringType is absent. A structural signature is used only as a private parameter
  identity key, matching the existing bound-function descriptor path.
- `module_function_attributes(&Module, identity: &str, name: &str, definition: &MemberId)
  -> Result<Value, Fault>`: declared method-level CustomAttributeData recipes,
  including fixed and supported named arguments. Explicit parameter/return targets
  are excluded. Constructors and test bodies are never executed.

Both validate the definition against the explicit assembly-local module catalog and
fault for foreign definitions. Open generic method signature snapshots currently
fault explicitly; their attribute data can still be inspected. Unsupported attribute
payloads or provider contracts retain the existing snapshot diagnostics. Recipes
must pass the existing provider/materialization checks before becoming guest values;
these helpers alone do not change native retention. Guest enumeration is described below.

## Imported artifact access

### Imported artifact access information

The Rust host's `metadata_origin::MetadataOrigin` adds optional `publicly_visible`
for type origins and `member_access` for method origins. The former includes all
containing types. `SourceAccess` preserves Public, Private, Assembly, Family,
FamilyOrAssembly, FamilyAndAssembly and CompilerControlled. Fields on the wrong
kind of origin are rejected. Reflection requires explicit public source access on
imported definitions, in addition to runtime checks; older origins lacking these
fields are denied. Definitions without source origins use ordinary runtime access.
Rust callers constructing MetadataOrigin literals must supply the new optional fields.
Newly imported artifacts need the matching runtime. These host/artifact contracts
are not additional guest APIs or permissions to bypass normal runtime access checks.

<a id="constructor-arguments-methods-and-fields-development"></a>

## Storage design alternatives

### Additional information

Information and attributes should be queryable through storage objects without
tying the common model to filesystem-specific flags. Typed information, optional
capabilities and extensible queries remain alternatives. Availability, absent
values, failures and freshness need explicit contracts. No general attribute-query
API is implemented yet.

<a id="development-migration"></a>

## Asynchronous storage

### Future asynchronous operations

Lookup, enumeration and stream opening may later return Task-wrapped Results to
support providers with asynchronous I/O. Parsing and represented properties can
remain synchronous. Current methods block; task signatures, scheduling, cancellation
and ownership rules are not implemented by this POC.

## Task scheduling

The first backend starts native threads, with one invocation owning their heap,
services and instruction/frame quotas. A blocked host call releases managed graph
access so other contexts can progress. Guest instruction intervals still serialize
through that graph gate; there is no promise of parallel guest CPU execution or
native-thread affinity. Arbitrary shared updates need application coordination.
Promise completion and queue bookkeeping have runtime-supported atomic regions.

## Task limits

Total submissions currently share the `Limits.frames` bound; completed jobs retain
internal result registrations until invocation exit. Captured output uses the existing
per-job `worker_result_bytes` cap. These host quota choices are provisional. This
runtime-owned, invocation-scoped backend differs from .NET's process-wide thread pool.

## AOT implementation and qualification

### Bounded AOT import execution (development)

`neoclr-codegen --native-imports` enables the macOS ARM64 scalar AOT backend's
existing NativeImport descriptors for nongeneric free functions with at most 16
parameters, using Int32/UInt32, Int64/UInt64, Single/Double, IntPtr/UIntPtr or raw pointer metadata to Void, Byte or Int32 for parameters
and results, or no-result Void returns, without marshalling. Pointer locals and helper calls preserve native
address width. Explicit pointer casts, implicit void-pointer erasure and null/default
pointer values are supported within the same pointee set. Casts retain address bits
without reading storage. Raven's local-address/default initialization is lowered only
for exact scalar locals; managed local addresses cannot escape as native pointers.
Unsupported layouts, mismatched types and integer-to-pointer conversion still reject.
IntPtr/UIntPtr transport uses 64-bit registers/storage on this target. Unchecked
integer widening/narrowing is supported for native sizes, including unsigned widening and low-bit truncation; native-width arithmetic, checked
conversions and pointer/integer conversion remain rejected in this profile. The scalar backend does
not support the managed adapter for `Ptr<T>`.
Managed/value profiles, class members, other types, callbacks, managed JIT and SDK integration remain
unsupported. The flag is required; the default still rejects imports.

Development source qualification accepts explicit `--system`, `--module` and
`--object-root` inputs to verify Raven's original metadata references. A load context
requires `--system`; ordinary loader/verification errors reject before output. These
libraries are verification inputs, not emitted managed code. Scalar restrictions and
external-managed-call rejection remain in force. Use `@entry` for the Raven executable
entry point. The tested Raven consumer performs C allocation, pointer transport and
no-result release; no neoIL intermediary is involved.

Link `runtime/native/interop/imports.c` into the executable. Its private adapter
`neoclr_native_import_resolve_v1(const char *library, const char *symbol, void **output)`
returns 0 on success and 3 (RuntimeError) on failure, leaving output unchanged on
failure. Inputs are valid NUL-terminated UTF-8 metadata strings; output points to
writable pointer storage. This helper is a provisional runtime implementation ABI,
not the future public native hosting API. Successful lookups retain code ownership
until process exit, with a 256-entry library/symbol cache. Failed lookups can retry.

Generated thunks preserve the existing private managed status/result ABI while
calling the native C ABI. No interpreter fallback, managed object marshalling or
sandbox guarantee is provided. See [reproduction and limitations](https://github.com/marinasundstrom/neoCLR/blob/main/docs/experiments/aot-native-imports/README.md).


Within this profile, imports and scalar helpers with the existing no-result Void
contract produce no operand-stack value. C void calls have no return register;
success leaves the private result slot untouched. Missing symbols still fault before
continuation and preserve the exported caller's result. The distinct Void value
carrier is not supported by this profile, and the host entry remains Int32-returning.

#### Development AOT pointer checks

The opt-in macOS ARM64 scalar NativeImport profile accepts pointer equality and
null checks, and equality/zero tests for native-sized integers. Comparisons preserve
all address bits and do not dereference memory. Raven can check a native allocation
against `default(*int)` before use. A non-null pointer does not prove ownership,
allocation lifetime or accessible bounds; ordered pointer comparisons remain outside
this profile. Managed memory pinning remains unimplemented.

#### Development AOT native memory access

The same trusted scalar profile supports direct Byte/Int32 pointer reads and writes.
Raven can dereference an imported allocation, update it and release it through the
native owner. Null and misaligned Int32 access returns a runtime fault. Bounds,
initialization and lifetime are the caller's responsibility; other invalid addresses
can crash the process. This does not expose managed storage or provide pinning,
native-backed Span borrowing or managed-library AOT integration.

#### Development scalar JIT imports

`--jit-scalar <input> <root> <Int32 argument> --native-imports` enables the same
bounded import signatures and pointer operations in the macOS ARM64 development
JIT probe. It shares the AOT C resolver and library ownership; the default rejects
imports. With this opt-in it accepts trailing `--system`, `--module` and
`--object-root` inputs and `@entry`, using the same verification rules as AOT.
Dependencies are verification-only; this does not enable imports in the ordinary
managed JIT/SDK pipeline.

## Storage Provider design background

### Design comparison

.NET System.IO primarily exposes native-path File/Directory operations and concrete
FileInfo/DirectoryInfo objects. WinRT Storage objects separate retrieval from opening.
The selected neoCLR contract follows that separation while returning interfaces and
typed errors over a provider's logical namespace. It allows the same consumer to
use disk and memory, at the cost of dispatch and provider-specific identity rules.
Async operation, metadata queries and portable replacement semantics remain open.

## Storage Items design background

### Design comparison

The .NET/WinRT comparison separates a storage object from its opened stream. Here
File and Directory are interfaces, so providers can supply implementations without
inheriting native filesystem classes or caching rules. This supports common
consumers across storage kinds; the costs are interface dispatch and explicit
contracts for provider differences. Metadata freshness, item identity and async
opening remain open. The initial POC still exposes address factories; interface
migration alone does not finish the proposal's resolved-item model.

## Storage Lookup design background

Compared with [.NET FileInfo.Exists](https://learn.microsoft.com/en-us/dotnet/api/system.io.fileinfo.exists?view=net-10.0),
this API distinguishes supported kinds and typed errors rather than a cached boolean.
That adds result handling and still cannot eliminate lookup/open races. The internal
host service uses [Rust metadata](https://doc.rust-lang.org/std/fs/fn.metadata.html),
which follows links and reports I/O errors. Sources reviewed 2026-09-23. The sample's
provider API, directory model and async completion remain exploratory.

## Streams design background

.NET offers paired synchronous/asynchronous Stream methods. neoCLR deliberately
uses ordinary names and separate directional contracts, reducing requirements on
providers at the cost of compatibility with old synchronous implementations. Full
write success and short-read/EOF semantics follow .NET's asynchronous I/O contracts.

## HTTP header design

### .NET comparison

ASP.NET Core's [IHeaderDictionary](https://learn.microsoft.com/en-us/dotnet/api/microsoft.aspnetcore.http.iheaderdictionary)
returns multiple values and an empty result for a missing name. neoCLR retains that
lookup shape, with `Sequence<string>` snapshots and `Result<Optional<string>, HttpError>`
for checked single-value access instead of an out parameter. Incoming and outgoing contracts deliberately separate read and mutation access.
This prevents incoming-message APIs from implying outgoing configuration semantics. Compact storage saves eager entry objects
but positional iteration now materializes them. Neither a dictionary nor a parsed
header cache is imposed on every message; those tradeoffs can evolve behind this API.

A dedicated `HttpHeaderValues` type is a follow-up candidate, not implemented here.
The current named indexer returns `Sequence<string>`. Such a value view could
specialize zero/one/many values while keeping repeated fields distinct from
comma-separated syntax within a field. The author raised this during the collection
slice; it does not change the snapshot contract implemented here.

## HTTP message design

.NET separates [client request messages](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httprequestmessage?view=net-10.0)
from [ASP.NET Core request/response surfaces](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/use-http-context?view=aspnetcore-10.0).
ASP.NET Core permits middleware to modify incoming request values. neoCLR's
read-only received-message contract is a deliberate author-directed difference:
it protects the received view, but middleware rewriting will need an explicit
future adaptation contract rather than direct header mutation.
neoCLR deliberately names both pairs by role and separates read-only/mutable header
interfaces. Benefits are explicit ownership and room for specialized storage; costs
are additional public types and a breaking migration. HttpContent remains shared in
this slice, with server-specific body APIs open for later work. Deferred wrappers
can reduce allocations, but throughput improvements must be measured against direct
HttpServer handling; the API split alone establishes no speedup.

## Cookie references

[.NET handler defaults](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclienthandler.usecookies)
and [cookie domain matching](https://github.com/dotnet/runtime/blob/main/src/libraries/System.Net.Primitives/src/System/Net/Cookie.cs).

## Console design background

### Comparison with .NET

.NET also exposes Console.In as TextReader and Console.Out/Error as TextWriter,
with separate OpenStandard methods for byte streams. Its ReadLine recognizes CR,
LF and CRLF and uses null for EOF. This development API instead uses Result/Optional,
strict bounded UTF-8, a shared input reader and fresh non-owning output wrappers; it does not yet offer .NET's
redirection, encoding selection or synchronization facilities. The bounds make
resource use explicit but require callers to handle limit failures. Fresh output wrappers
avoid shared closed-state management but allocate on each access. Shared input
retains lookahead and avoids recreating the reader; closing it affects later text reads. These are
provisional tradeoffs, not claims of superiority. Sources reviewed 2026-09-23:
[Console.In](https://learn.microsoft.com/en-us/dotnet/api/system.console.in?view=net-10.0),
[Console.ReadLine](https://learn.microsoft.com/en-us/dotnet/api/system.console.readline?view=net-10.0).

Node exposes separate standard streams too, but output blocking behavior depends on
the destination/platform. neoCLR currently chooses explicitly synchronous host calls;
the Task contract describes possible future completion without claiming that this provider is nonblocking.
[Node process I/O](https://nodejs.org/api/process.html#a-note-on-process-io).
