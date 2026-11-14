# System.Data.Json foundation review

Date: 2026-11-14. Original status: **proposal**; implementation update below. Author-directed review;
converters have priority. “System.Data.Json” identifies the neoCLR API under review;
System.Text.Json is the .NET comparison. This does not change milestone sequencing.

## Recommendation

Build a small token reader/writer contract and typed converter dispatch together as
the next implementation slice. Register converters through JsonSerializerOptions
and apply the same resolution at the root, object properties and collection elements.
Do not publish a DOM-only JsonConverter API that would need replacement when token
processing arrives. Full incremental streaming is not a prerequisite.

Review the mutable DOM in parallel as a separate subsequent implementation: use
JsonNode for the common base, reserve JsonValue for scalar values, and add useful
editing, cloning and typed access. Do not introduce a public JsonDocument merely
because the internal parser file already has that name.

The target is familiar structure and behavior, with neoCLR Result failures, UTF-8
ownership and async-first I/O. API sketches below describe intent, not compiled
Raven declarations or a claim of .NET parity.

## Current source, rather than historical limits

Reviewed runtime/System.Data/src/System.Data/System/Data/Json at server-provider
checkpoint 17333fc48, especially JsonSerializer.rvn, ObjectMapper.rvn,
JsonDocument.rvn, JsonValue.rvn and the two options types.

| Area | Current behavior | Foundation gap |
| --- | --- | --- |
| Serializer | String, borrowed UTF-8 and async stream input; text/UTF-8/stream output; generic and TypeInfo reads | No converters; read overloads do not accept serializer options; output starts from Object rather than a declared generic contract |
| Mapper | DOM intermediate; string/int/bool, supported arrays/collections and nongeneric objects; rejects unsupported shapes | No per-value dispatch; null mapped values rejected on write; built-in type admission precedes any extension point |
| Read validation | Two mapper passes: validation, then construction | A converter must not be invoked twice, nor have arbitrary validation-only semantics imposed on it |
| Reader | JsonDocumentOptions: comments/trailing commas, depth default 64; no fixed byte/value count cap | Token cursor is internal/nonexistent as a public contract; stream path buffers text to EOF |
| Writer/mapper | Writer still limits output to 1024 bytes, 32 node occurrences, depth four; mapper also has depth/collection bounds | Read improvements did not remove write/mapping limits; these remain gaps, not intentional .NET equivalents |
| Options | JsonSerializerOptions only controls indentation | Converter registration, common read policy, stable lifetime and dispatch resolution |
| DOM | JsonValue base; JsonObject/JsonArray and explicit scalar subclasses/JsonNull; owned values; add-only containers | Name mismatch with .NET; no replacement/removal/clone/parent contract; numeric conversion only AsInt32 |
| Errors | JsonError union preserves IO/reflection payloads | No consistent byte position/path or converter boundary error |

The DOM currently permits shared child references and does not enforce a parent
relationship at insertion. Existing snapshot enumeration is shallow. Writer depth
limits eventually reject cycles; they are not a general cycle/ownership contract.
These details must be considered before adding mutation or claiming tree semantics.

## .NET baseline and sources

Use .NET 10 source for shipped comparison; live Learn pages also describe .NET 11
additions, which are outside this proposal.

- [JsonConverter<T>, .NET 10 source](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Text.Json/src/System/Text/Json/Serialization/JsonConverterOfT.cs): typed Read/Write, exact-type default CanConvert, null handling and serializer checks around converter consumption.
- [Converter guide](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/converters-how-to): property attribute precedes options registration, then type attribute, then built-ins; the first matching registered converter wins. Basic converters cover closed types; factories support runtime selection of constructed converters.
- [UTF-8 reader](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/use-utf8jsonreader) and [writer](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/use-utf8jsonwriter): forward token processing is the serializer extension substrate. Borrowed reader storage constrains lifetime; writing tokens is separate from transport delivery.
- [Options lifetime](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/configure-options): .NET freezes options after first use, supports reuse and a copy constructor, and maintains thread-safe metadata caches.
- [JsonNode, .NET 10 source](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Text.Json/src/System/Text/Json/Nodes/JsonNode.cs) and [DOM guide](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/use-dom): mutable nodes have parent ownership and deep cloning; read-only JsonDocument/JsonElement is a separate lifetime model. JsonValue is a scalar node, not the root of the whole hierarchy.

## Alternatives considered

A DOM-in/DOM-out converter would be smaller against today's mapper and convenient
for transformations, but requires complete intermediate nodes and gives users a
contract different from .NET's token converters. Keep DOM helpers as optional
composition over the serializer, not its only extension point. Implementing full
incremental streaming first would establish transport behavior early but unnecessarily
expands the initial scope into resumable parsing, cancellation and partial writes.
A complete-buffer token API provides the familiar converter boundary while deferring
those transport concerns; its cost is a new parser/writer surface and buffered memory.

## Minimum converter contract

### Typed dispatch and options

Propose JsonConverter plus JsonConverter<T>, with a typed Read returning
Result<T, JsonError> and Write returning Result<unit, JsonError>. Read receives a
mutable UTF-8 token cursor, requested TypeInfo and options; Write receives a UTF-8
writer, T and options. The nongeneric dispatch adapter belongs to the library;
users should not manually box values or implement reflection dispatch.

JsonSerializerOptions.Converters is an ordered registration collection. Initially
support explicit closed-type converters, first match wins, then built-ins. Resolve
before built-in mapping admission so a converter can handle an otherwise unsupported
value object or union. Keep property/type attributes and factories deferred, with
the .NET precedence above reserved when introduced. No implicit polymorphic search.

Add options to generic and TypeInfo reads, and declared-type serialization entry
points. Resolve nested properties by their declared type and root generic values by
T. Runtime-type Object serialization remains a documented separate entry point.
All byte/text/stream wrappers must reach the same resolver. Preserve built-in
collection behavior while allowing element converters; do not restrict the first
slice to root-only conversions.

Freeze options and registrations on first use; offer a mutable copy constructor.
This deliberately changes today's mutable formatting-only behavior, but avoids
mid-operation mutation and inconsistent nested resolution. Reconfiguration creates
a new options instance. Start without a shared metadata cache; cache/thread-safety
claims require their own evidence. Converter instances must not retain call state;
reader/writer and traversal state belong to each operation.

### Reader, writer and composition

The minimum cursor exposes token kind, depth and byte position; Read, Skip, string,
boolean and supported numeric access. It must distinguish end of input from malformed
input, preserve numeric lexemes, handle escaping, and traverse objects/arrays. Begin
with one complete UTF-8 buffer. Avoid allocating a DOM just to simulate tokens.

The minimum writer emits property names, scalars and container boundaries into owned
UTF-8 storage and validates token ordering. Formatting and depth policy must be
shared with serializer/DOM output. No raw unvalidated fragment API is needed.

Read enters on the first token of one value and exits on that value's final token;
scalar reads leave the cursor on the scalar. Write emits exactly one complete value.
The serializer checks under/over-consumption and incomplete/multiple output values.
Provide nested serializer read/write entry points over the existing cursor/writer,
using the same options and depth/error context. Converting a child must not create a
fresh root operation and reset limits. Calling the serializer for the same type with
the same selected converter recurses; do not invent silent converter suppression.
A built-in/default converter lookup can follow when a concrete wrapping use needs it.

Converters execute in-memory work synchronously; no task per token. Async stream
wrappers own the buffer across await and invoke converters while no IO is pending.
Ordinary names remain appropriate for memory operations; actual blocking IO variants,
if added, use Sync. A borrowed ReadOnlySlice must never be captured by a heap cursor
or retained across await. Before publishing the signature, compile a scoped/ref
cursor probe on the supported Raven bridge. If unsupported, use an explicitly owned
input cursor and document its copy/allocation cost; do not weaken borrowing rules.

### Null, failures and execution

Adopt .NET's default distinction: serializer handles reference/null-capable nulls;
converters for non-nullable value types see null and can reject it. An explicit
HandleNull opt-in allows custom null handling. Pin exact Raven nullable/Optional
representations in tests: Optional.None is not automatically JSON null or a missing
property. Keep an explicit mapping decision for union cases.

Syntax, type mismatch and converter-reported validation failures use Result.
Preserve underlying IO/reflection reasons and attach current JSON path/byte location
when available. Contract violations such as consuming a sibling should produce a
structured converter error; programmer faults outside supported recovery are not
silently caught. Avoid exposing nested stringified exceptions as the contract.

The current validate-then-construct mapper cannot call custom Read during both
passes. Validate JSON syntax first, then invoke converters once while constructing.
A later conversion failure can follow earlier converter/model side effects, as with
ordinary .NET deserialization. Document this breaking relaxation of whole-model
prevalidation; arbitrary user conversions cannot be guaranteed side-effect-free.

Keep buffer-before-stream-write semantics initially: conversion/encoding failures
occur before the first transport write; subsequent IO can still partially write.
Incremental streaming would change this observable contract and needs a later slice.

## JSON node direction

Propose JsonNode as common base and JsonValue as scalar base, retaining concrete
JsonString/JsonNumber/JsonBoolean where useful. Rename existing general JsonValue
references to JsonNode across configuration, HTTP, tests and docs together. Keep
System.Data.Json as the namespace; namespace relocation brings no needed capability.

Minimum useful mutable DOM: parse, ToJsonString/WriteTo, object lookup/add/set/remove,
array add/insert/set/remove, Clear, DeepClone, and checked scalar extraction. Provide
Result-based access for expected wrong-kind/range errors and Optional lookup for
missing properties. Preserve original number text and checked numeric conversions;
do not round-trip everything through floating point. Node-to-typed-value conversion
must reuse serializer options/converters instead of maintaining a second mapper.

Recommend single-parent mutable trees with attachment checks and detach on removal,
aligned with .NET. Reject cycles and an already attached child; clone for independent
reuse. This breaks current shared mutable child graphs, but makes editing and paths
predictable. Costs include parent tracking, attachment checks and explicit clones.
Validate identity, reparenting, ancestor insertion and clone independence.

Retain explicit JsonNull as a deliberate neoCLR difference: missing is None, present
JSON null is Some(JsonNull), and wrong kind is a failure. .NET uses nullable JsonNode
references for JSON null. The neoCLR choice fits existing Optional/map contracts and
avoids conflating absence with a present null; cost is different construction and
lookup idioms. Do not claim exact signature compatibility. Keep duplicate-rejecting
Add and make Set the explicit replacement operation. Parsing duplicate properties
needs a separate policy review: current rejection is stricter than common .NET DOM
behavior and must not silently change configuration-provider duplicate validation.

Defer a read-only JsonDocument/JsonElement API. It needs explicit buffer ownership,
disposal, element validity and Clone semantics; mutable nodes already provide the
first useful DOM. The internal JsonDocument.rvn file is not a public document API.

## Bounded sequence and acceptance

1. **Converters and necessary token foundation:** cursor/owned writer, typed adapter,
   options resolution/freeze/copy, nested dispatch, null and errors. Preserve existing
   limits explicitly where not removed; no new claims of scalable streaming. Include
   a compiled value-object converter sample registered through options, used both at
   root and in a model/collection. Compile the borrow/generic dispatch probe first.
2. **Mutable node foundation:** hierarchy migration, editing, single-parent ownership,
   clone and typed access. Migrate configuration and HTTP consumers in the same slice.
3. **Consistent general-purpose coverage:** remove provisional output/mapper limits in
   favor of documented depth/resource budgets; expand primitive/enum/UUID/optional
   coverage, property naming/ignore rules and constructor mapping as independently
   testable changes. These are gaps, not promises folded into slice one.
4. **Later:** converter attributes/factories, non-string dictionary key hooks, metadata
   contracts/source generation, polymorphism/reference preservation, read-only DOM,
   incremental async parsing/writing and cancellation. No legacy framework hosting
   abstractions or global serializer settings are needed.

Slice-one tests must cover first-registration precedence and built-in override;
unsupported custom value types; root/property/array/map nesting; exactly-once Read;
null handling; malformed JSON before callbacks; under/over-read and malformed write;
shared depth limits; options freeze/copy; matching text/byte/stream results; IO payload
preservation and stream ownership; existing no-partial-output on mapping failure.
Run a representative native sample plus focused JSON and affected configuration/HTTP
contracts. Update XML/reference snapshots and document source-breaking changes in the
implementation commits. Performance claims require measurements; none are made here.

This review is source- and documentation-backed only. No new JSON API has been
implemented or runtime-qualified, and proposed cursor representation/generic converter
bridging remain implementation probes. See also [byte-processing design](json-byte-processing.md).


## First implementation update (2026-11-14)

Author selected token reader/writer, options registration, nested conversion and a
sample, then added type/member converter attributes and reiterated permission for
breaking changes. Implemented contracts and limitations are in the
[API guide](../../api-docs/json-converters.md). The cursor owns fully validated token
data, rather than borrowing a slice across callbacks. The existing DOM mapper uses
internal adapters to those tokens; this incurs intermediate encoding/allocation and
local subtree offsets. It is not direct streaming object mapping.

Options freeze/copy and exactly-once mapping replace the earlier mutable options and
whole-model prevalidation assumptions. The native generic-base compiler probe fixes
source-owned converter type arguments. Internal boxed dispatch uses an ordinary
interface adapter because internal virtual methods are not admitted by the current
native bridge. This is implementation machinery, not a public boxed converter API.

The author explicitly required typeof-valued attribute arguments after the initial
proposal deferred them. Native attribute constants now carry owned type signatures,
and the constructor form is `[JsonConverter(typeof(MyConverter))]`. The nongeneric
attribute remains the common discovery base; parameterless derived factories share
the same property/options/type/built-in precedence. A generic subclass is a future
language/API extension, not required for discovery. Nullable model mapping/HandleNull, original mapping paths and
positions, consistent larger quotas and incremental streaming also remain gaps; the
first implementation does not complete every recommendation in this review.

Follow-ups requested by the author: enum-to-string conversion; union and closed
hierarchy converters informed by .NET 11; consider inheritance-hierarchy converters.
Research their actual shipped/proposed .NET 11 contracts before selecting wire formats
or discriminator defaults. Those converters and the separate node redesign are not
implemented here.

## Requested default-converter follow-up (2026-11-14)

The author asked to proceed after type-valued attributes with the previously
mentioned converters, including defaults for structural and nominal unions, then
consider endpoint-oriented response serialization and content negotiation.
These are subsequent slices, not behavior implemented by the token foundation.

The [.NET 11 union documentation](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/union-types)
describes unwrapped active values with token-kind classification by default. Shared
shapes require an explicit classifier; ambiguity must fail before trying arbitrary
constructors. This is the appropriate comparison for Raven's structural `A | B`.
Raven's named, payload-bearing cases instead resemble F# discriminated unions. The
[.NET 11 supported-types guide](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/supported-types)
describes strings for fieldless cases and `$type` objects for payload-bearing cases.
Do not conflate these two models or expose native carrier/tag field names as JSON.

Closed-hierarchy inference is opt-in in the
[polymorphism contract](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/polymorphism).
Prefer an explicit derived-type allowlist and stable discriminator strings for open
inheritance. Unknown discriminator values must not activate arbitrary runtime types.
Enum-string conversion remains explicit, matching JsonStringEnumConverter; numeric
enum defaults and supported scalar defaults need separate coverage.

Current runtime inspection exposes structural UnionTypeInfo.Types and nominal
IsUnionDeclaration/IsClosedHierarchy flags. It does not expose a general nominal
case-construction/deconstruction contract or a closed-family member list. Add or
qualify the required introspection contracts before implementing automatic mapping;
JSON must not depend on private compiler field names. Preserve explicit native
retention and qualify both encoding and reconstruction, including inactive values,
ambiguous shapes, nested values and custom-converter precedence.

For Neo.Web, [Minimal API responses](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/responses?view=aspnetcore-10.0)
use JSON for ordinary object results and let explicit results choose their format.
[MVC formatting](https://learn.microsoft.com/en-us/aspnet/core/web-api/advanced/formatting?view=aspnetcore-10.0)
adds Accept-driven formatter selection and configurable 406/fallback behavior.
Proposed Neo.Web direction: a small response-format selection service plus an async
response serializer registered through DI, with JSON as the initial default and
JsonSerializerOptions supplied through options. Preserve explicit JSON/text results.
Review Accept quality values, wildcards, 406 policy, Vary, request Content-Type and
failure-before-response-write behavior before stabilizing that HTTP contract. No
controller/action-result framework or additional format is implied.

### Enum string converter slice (2026-11-14)

The next implementation adds a closed generic JsonStringEnumConverter<TEnum>,
explicit options registration, case-insensitive names, flags and optional integer
fallback, following the [.NET constructor contract](https://learn.microsoft.com/en-us/dotnet/api/system.text.json.serialization.jsonstringenumconverter-1.-ctor?view=net-10.0).
It reuses public Enum.Parse and enum formatting. It does not inspect boxed fields or
assume an enum box can be unboxed as Int32. Naming policy/member renaming, other
underlying integer widths and nongeneric converter factories remain gaps.
The native compiler does not yet admit the combined struct/Enum class constraint;
like the existing Enum.Parse contract this uses struct plus a runtime enum check.
This loses compile-time rejection of non-enums, which instead fault at construction.
It is a bridge limitation, not a deliberate permanent API divergence.

Qualification exposed prerequisite gaps rather than new JSON semantics:
reflection-created enum arrays are not admitted; a generic structural-union value
boxed as Object is rejected as an unsupported compound operand. Enum-valued model
properties previously hit an overly narrow reflection accessor check; this slice
admits the existing exact enum-box path in interpreter and native adapters.
The enum converter rejects empty, numeric-leading, comma-containing or padded
metadata names at construction so runtime formatting/parsing cannot silently change
their value. Naming policies for unusual Raven backtick identifiers remain open.

### Default conversion and endpoint response boundary

Keep standard scalar/model/collection mapping built in; custom property, options
and type converters retain precedence. String enums stay opt-in, with numeric enum
mapping a separate default capability. Do not make .NET's explicit polymorphism
allowlists disappear merely because a class hierarchy is closed.

Structural unions should serialize the active value without a wrapper and select
one case from the JSON token shape. Ambiguous shapes must fail before conversion;
an explicit classifier can be a later extension. This requires qualifying union
boxing/unboxing and declared-type identity in generic serializer calls first.
Nominal unions need public case identity, payload descriptors and construction,
with compiler-authored metadata rather than inferred carrier fields. Fieldless-case
strings and tagged payload objects are the proposed .NET/F# comparison, not an
implemented wire contract. Ordinary inheritance needs an explicit derived-type
allowlist/discriminator policy. Keep these prerequisites independently reviewable.

For Neo.Web, first wire one JSON options instance into an async response serializer
and retain the declared response type. Default object responses use JSON; explicit
text/JSON results remain explicit. Format selection can then consume parsed Accept
ranges and rank supported serializers by quality and specificity. Distinguish no
Accept header from no acceptable registered representation; decide fallback versus
406 through framework options, and emit Vary: Accept only for negotiated results.
Request Content-Type selects input decoding and is not an output preference.
Buffer serialization failures before committing response headers under the current
JSON contract. Streaming and post-header failures need a separate contract.
These are proposals; no Neo.Web negotiation API is added in this slice.

The enum-name validator also qualifies native TypeInfo.GetEnumNames snapshots.
They preserve unsigned-value ordering and metadata alias order, matching the
interpreter; no new guest API or private-field dependency is introduced.

Source review of Neo.Web confirms that HandlerPlan currently admits only
HttpResult<string>/Task<HttpResult<string>>, while JsonBodyPlan performs its own
cached scalar/object mapping. The first integration must deliberately extend result
admission and route body conversion through the shared serializer/options contract;
otherwise new default converters would work in JSON calls but not endpoint bodies.
Retain registration-time handler validation and request-scoped DI while replacing
duplicated mapping rules. No automatic behavior change is implied by this review.

Closed generic converter attributes now use retained ConstructorInfo invocation.
Native retention discovery includes attribute-only type constants, still gated by
explicit constructor retention on the generic declaration. The enum property test
uses a distinct enum with no options registration or executable converter creation,
so it exercises this path independently.


### Explicit class hierarchy slice (2026-11-14)

Following the author's continuation, implement the next bounded converter capability:
JsonDerivedTypeAttribute(TypeInfo, string), declared-base selection and the default
$type property. This follows the [.NET polymorphism contract](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/polymorphism):
known derived classes opt in, discriminators lead payload properties, missing metadata
uses the base contract, and unknown discriminators/runtime subtypes fail. Explicit
converters retain precedence. Open and closed class families use the same policy;
closedness alone does not discover or authorize derived payloads.

The mapper now enumerates inherited nongeneric model properties explicitly because
current introspection queries return declared members only. Most-derived names win;
base model property/custom-attribute retention is required. This changes derived
object output and required input fields. Integer discriminators, interface/generic
hierarchies, JsonPolymorphic options, fallback policies and automatic closed-family
inference remain gaps. Existing missing-field/null/output limits remain unchanged.
The explicit tagged-object policy does not choose a nominal-union wire format or
repair structural-union boxing.

A combined native consumer exposed the existing per-method instruction limit in
attribute snapshot generation. Split the generated per-owner target lookup into
private helper methods, retaining owner checks, target-token lookup, fresh snapshots
and the original method-size limit. The benefit is bounded generated bodies as model
count grows; the cost is an extra internal call per attribute query. This is no
performance claim, public metadata change or expanded reflection authorization.

Qualification also corrected an older admission error: TypeInfo.IsOpen describes
inheritance extensibility, so it must not reject an ordinary open model/converter.
Use ContainsGenericParameters to reject unbound identities. Raven sealed-family
roots are abstract; a concrete registered member is required when reading them.

### Numeric enum defaults and arrays (2026-11-14)

The next bounded default-conversion slice follows [System.Text.Json's numeric enum default](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/customize-properties#enums-as-strings).
Default mapping accepts integer JSON tokens in the Int32 domain and writes the
underlying integer, including unnamed values, aliases and flags. Explicit converters
still win. Numeric strings require an explicit converter; fractions/exponents are not
coerced. The runtime's Int32-only enum representation remains a gap versus .NET's
other underlying integer types. Typed enum arrays now use the existing exact enum
boxing/unboxing path in native array reflection as well as the interpreter. Native
specialization also retains the verified Array<T> backing for enum vectors, so Object
views preserve their exact element identity. This does not enable arbitrary record
arrays or value-array covariance.

Two private source-owned adapters convert enum boxes to Int32 and construct exact
enum boxes. The interpreter and native compiler share validated ordinary IL plans
(`unbox.any`/`conv.i4` and enum construction/boxing). This keeps JSON policy managed
and avoids reading private carrier fields or treating an enum box as an Int32 box.
A managed-only implementation currently lacks nongeneric enum conversion; an FFI
library would need access to private object/GC identity. Small runtime-owned adapters
are therefore used provisionally, at the cost of an additional trusted binding and
matching runtime/backend versions. Native dispatch is closed over input enum metadata;
it does not resolve names from JSON or authorize arbitrary reflection construction.
A future general Enum/Convert API can replace these private adapters without changing
JSON contracts. No public enum API or compiler feature is added.

Whole-union Object boxing still rejects structural boxed identity, and nominal unions
still lack stable case/payload introspection. Those remain prerequisites for automatic
union conversion; this slice does not work around them by exposing generated fields.

[Numeric enum qualification](../validation/json-numeric-enums-20261114/README.md)
records native and focused interpreter results. Full interpreter converter-suite
qualification remains blocked by an existing type-valued attribute metadata failure,
reproduced with the preceding hierarchy bundle; it is not covered by native success.

### Interpreter attribute parity (2026-11-14)

The next bounded slice closes the source-snapshot gap recorded above. A fixed type
argument is a TypeInfo reference exposed through Object, following the
[.NET CustomAttributeTypedArgument.Value contract](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.customattributetypedargument.value?view=net-10.0).
The interpreter previously sent the erased descriptive recipe through legacy
materialization, which cannot resolve the source-scoped descriptor. It now resolves
the TypeInfo interface in the selected Object foundation's assembly/module scope,
materializes its checked provider, and returns that same reference as Object.
The handle retains nominal/closed generic identity; attribute inspection does not
invoke constructors. Snapshot depth and heap limits remain in force.

This is an implementation correction, not a new wire format, broader reflection
permission, compiler feature or JSON policy. Matching by logical name alone across
all loaded modules would be simpler but would lose provider ownership; scoped lookup
preserves the existing source contract at the cost of an additional metadata scan
when materializing a type-valued attribute. No throughput improvement is claimed.
The validator's opt-in `--interpreter` mode executes the same tests and async sample
in both modes. Generic attribute declarations, named type constants and automatic
structural/nominal union conversion remain separate work.

The async sample additionally exposed enum reconstruction crossing an assembly's
internal-type boundary. The interpreter's generated `new` adapter incorrectly
applied the helper's lexical access to the enum. Numeric reconstruction now reuses
the existing checked EnumBox operation after validating the private service and bound
enum identity, just as Enum.Parse already does. This constructs only the supported
Int32 enum payload and never invokes a user constructor. General constructor/type
access checks are unchanged; the native recipe remains unchanged. The sample keeps
its enum internal to exercise this distinction in both modes.

### Union prerequisite slice (2026-11-14)

The author explicitly requests minimal structural and nominal prerequisites before
converters. The implementation separates active-value transport from declaration
metadata. Structural Object views carry the checked active value and reconstruct
against the declared alternatives; the generic signature retains the union identity.
This corrects the previous blanket rejection without synthesizing a nominal carrier.
The interpreter preserves its existing active payload/reference model. The native
backend lowers supported value unions to checked alternative tests and ordinary
box/cast operations; absent values map to null and unrelated values fail.

This is a deliberate distinction from .NET's nominal union struct boxing, not a
claim that anonymous structural unions are CLR nominal types. A wrapper retaining
the complete union identity would introduce a new heap representation, extra
allocation and GC/dispatch metadata. Keeping the existing active-value model avoids
that expansion; the cost is that callers must retain the declared union TypeInfo
when reconstructing from Object. Nominal union boxing is unchanged.

NominalTypeInfo.GetUnionCases returns source names, declaration ordinals and scoped
case type definitions through UnionCaseInfo. The runtime consumes Raven's existing
compiler-authored case attributes, resolves physical names only within the carrier's
source assembly/module, and rejects malformed or duplicate entries. Public case
constructors and properties describe payloads. No private tag/payload field layout
is a serializer contract. Generic case definitions stay open: automatic substitution
and active-case construction/deconstruction need a further explicit compiler/runtime
contract. This slice does not infer a mapping from generic parameter names.

The [.NET union serialization contract](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/union-types)
separates case metadata, constructors/deconstructors and JSON classification. We retain
that separation. This slice establishes transport and declaration discovery, not
JSON token selection, ambiguity rules or a nominal JSON format. The managed facade
uses a small runtime-owned metadata service because source-scoped identity and
trusted snapshot allocation already belong to that layer. Foreign-function lookup
would expose identity/GC machinery unnecessarily; a managed name search would lose
source ownership. Native code consumes the same checked snapshot recipe.

### Nominal union semantics and Object-independent values (author discussion, 2026-11-14)

During implementation the author reaffirmed the distinction between structural and
nominal unions, asked whether nominal unions should become first-class introspection
concepts like .NET enums, and raised APIs that require Object even for types outside
that inheritance hierarchy. The author presented this as a design question, not a
request to introduce a universal value container in this slice.

The assistant's preferred direction is semantic nominal-union introspection with
compiler-authored case identities, payload descriptors and active-case operations.
Attributes are the current bridge encoding, not a requirement that consumers infer
storage conventions. As with enum queries on .NET Type, GetUnionCases is a semantic
query on a nominal descriptor; it does not make every nominal type a union.

Separately, explicit boxing/adaptation does not imply Object inheritance. The current
structural Object adapter exposes the active value, losing the declared union from
that Object view; callers must retain the declared descriptor separately. It is not
a general representation for every structural type, and it does not claim borrowed
values or unboxable storage can cross Object-based APIs. Nominal active-case APIs
should not be fixed around that erasure choice before reviewing:

- Explicit Object boxing with a documented identity policy for structural values.
- A dedicated owned reflection-value carrier with TypeInfo and a GC-traced payload,
  keeping borrowed lifetimes distinct. This adds a new public abstraction and adapters.
- Typed generic operations that avoid erasure where the call site knows the type,
  alongside a bounded dynamic representation for metadata-driven operations.

These are alternatives to evaluate, not implemented contracts. .NET's Object-based
reflection works because ordinary CLR values have a defined boxing model; neoCLR
must define the equivalent boundary explicitly rather than infer it from inheritance.
