# Runtime reflection

<a id="runtime-reflection-development"></a>

Import `System.Runtime.Reflection.*` to execute a small set of operations on
runtime-backed `System.Introspection` descriptors. Introspection itself remains
descriptive. These provisional extensions also support the existing bounded JSON object mapper.
See the separate [Reflection feature page](/features/reflection/) for a walkthrough.

- `TypeInfo.CreateInstance() -> Result<Object, DefaultConstructionError>` invokes a public
  parameterless constructor on a concrete, nongeneric reference class.
- `PropertyInfo.GetExactValue(receiver: Object?) -> Result<Value, PropertyReadError>` invokes the getter and packs its declared return type.
- `PropertyInfo.SetExactValue<T>(receiver: Object?, value: T)` packs the static argument type. The overload taking `Value` uses its represented type directly. Both return `Result<(), PropertyWriteError>`.
- `GetValue(receiver: Object?) -> Result<Object?, PropertyReadError>` and `SetValue(receiver: Object?, value: Object?) -> Result<(), PropertyWriteError>` serve mappers that work with boxed scalars and compatible object references.

Parameterless construction on a retained primitive such as `typeof(int)` returns
`DefaultConstructionError.UnsupportedType`. For JIT execution, select
`System.Int32` with `constructors` in the project retention file to make that
lookup available.

An exact constructor checks its arguments and can report a missing constructor.
Only constructor search can report an ambiguous match. Typed construction additionally
checks the requested result type and wraps search failures in `TypedConstructionError.Construction`.
A getter can reject its receiver or accessor. Only a setter can reject an assigned value.
A method checks both the receiver and arguments.

Use `?` to propagate an operation’s error. At a boundary that deliberately combines
reflection operations, `.MapError(error => error.ToReflectionError())` preserves
the failure category in the general reflection union.
The [Type extensions](xref:System.Runtime.Reflection.TypeReflectionExtensions),
[Property extensions](xref:System.Runtime.Reflection.PropertyReflectionExtensions)
and [ReflectionError](xref:System.Runtime.Reflection.ReflectionError) document the
individual contracts.

## Values and execution

Properties must be nonindexed and declared on nongeneric reference classes.
Development getters also support nongeneric, non-enum value records: the receiver
is the exact boxed record, and getter mutations affect that box, not the original
unboxed value. Value-record setters remain unsupported.
Compatible derived receivers are supported, and ordinary virtual dispatch selects
the implementation. Getters and setters execute user code; reflection does not
read or overwrite a backing field directly.

`GetExactValue` returns a [Value](value.md) carrying the declared property type. If the property
type is known, extract it with `TryGet<T>()`. If it is discovered at runtime,
inspect the carrier’s `Type`. For example, a consumer of an `int | bool`
property can write and read the union directly.

```raven
let answer: int | bool = 42
property.SetExactValue(model, answer)!
let packed = property.GetExactValue(model)!
if let Some(choice) = packed.TryGet<int | bool>() {
    if choice is int number { Console.WriteLine(number) }
}
```

Passing a bare integer returns `PropertyWriteError.InvalidValue` before the setter runs. The same exact-type
rule applies to supported scalar, reference, enum and value-record properties.
Use `SetExactValue<string?>(receiver, null)` to supply a typed null.

The boxed accessors preserve reference assignability and exact scalar boxes for
object-based mappers. Use the Value accessors for structural union properties.
Native execution requires retention of the selected accessor.

Metadata that is not backed by the current runtime returns UnboundMetadata. Unsupported
shapes, access restrictions, missing constructors/accessors and invalid receiver/value
arguments return explicit error cases. Failures raised inside a constructor or accessor
remain terminal runtime Faults, including allocation and execution limits. Setters may
have side effects before a fault; operations are not transactional.

Both engines support argument-based constructor search and method invocation on
nongeneric reference classes. In a native project’s retention file, use
`constructors` for constructor search and `invokeMethods` for method invocation.
Search requires exactly one compatible public constructor. For example, a null
argument matches both `string` and `Object` parameters and can produce
`AmbiguousConstructor`. Instance calls use virtual dispatch. A descriptor retained
only for inspection returns `MethodInvocationError.UnboundMetadata` on invocation.

Only the current loaded program is supported. Dynamic loading, separate execution
contexts, generic-class invocation remain future work. These
extensions do not make every introspection descriptor executable.

Development FunctionTypeInfo.InvokeMethod and TypeInfo.GetMethods expose a synthesized
Function Invoke descriptor. It has no declaration index, token or module; optional
properties return None. MethodReflectionExtensions.Invoke returns UnboundMetadata
for it. Use typed Function invocation to execute a binding. Declared MethodInfo
DefinitionIndex and MemberInfo/ParameterInfo metadata now require Optional matching.

## Imported artifact access information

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

## Constructor arguments, methods and fields

[ConstructorInfo](xref:System.Introspection.ConstructorInfo) describes a constructor
through MemberInfo identity, accessibility and GetParameters; GetConstructors defaults
to public instance declarations. Constructors are not inherited or included in GetMethods.
Adding ConstructorInfo extends the closed MemberInfo family: update exhaustive matches.

[TypeReflectionExtensions](xref:System.Runtime.Reflection.TypeReflectionExtensions)
adds `CreateInstance(params Object?[])` and `CreateInstance<T>(params Object?[])` returning
`Result<Object, ConstructorSearchError>` and `Result<T, TypedConstructionError>`. The described type is
constructed; T is a checked result view, validated before invoking user code.

[MethodReflectionExtensions](xref:System.Runtime.Reflection.MethodReflectionExtensions)
adds `Invoke(receiver: Object?, params arguments: Object?[]) -> Result<Object?, MethodInvocationError>` for boxed arguments and results. A void return produces null.

Use `InvokeValues(receiver: Object?, params arguments: Value[]) -> Result<Value, MethodInvocationError>`.
Use null for static methods and a compatible non-null object for instance methods.
Pack each argument using its declared parameter type. For example, `Value.From<int | bool>(42)` passes an integer as a structural union. A successful call packs the declared return type, including unit for a void method and the reference type for a null result. Virtual calls dispatch normally.

[FieldReflectionExtensions](xref:System.Runtime.Reflection.FieldReflectionExtensions)
adds `GetValue(Object?) -> Result<Object?, FieldReadError>` and
`SetValue(Object?, Object?) -> Result<(), FieldWriteError>`. Fields must be public instance or static fields (including readable literals);
source read-only and literal fields cannot be assigned. Private helper visibility
does not grant permission. New origins retain field_access and field_readonly arrays;
old imported fields without those admission flags cannot execute through reflection.

Constructor arguments require exact boxed built-in scalars or assignable references/null. No numeric
coercion, optional defaults, byref/out, generic-class execution, custom value payloads or
params expansion of the selected target is provided. Multiple compatible constructors
return AmbiguousConstructor; none returns MissingConstructor. Invalid method arguments
return InvalidArguments. Incompatible T returns InvalidResultType. UnsupportedMethod
and UnsupportedField distinguish unsupported metadata shapes. User Faults stay terminal.

<a id="retained-constructor-invocation-development"></a>

## Retained constructor invocation

`ConstructorReflectionExtensions.Invoke(self: ConstructorInfo, params arguments: Object?[])
-> Result<Object, ConstructorInvocationError>` invokes the selected constructor directly.
Import `System.Runtime.Reflection.*` and call `constructor.Invoke(arguments)`.
Keep the descriptor after startup discovery to avoid overload selection on each call.

This extension supports concrete nongeneric reference classes and value records,
including admitted standard union cases and carriers. Use `InvokeValues` to pack each argument at its declared parameter type. For example, `constructor.InvokeValues(Value.From<int | bool>(42))` passes the integer alternative of a structural union. Passing `Value.From(42)` to the same constructor yields `InvalidArguments`. The result is the constructed object, boxed for a value record.

Use `Invoke(params arguments: Object?[])` when the source supplies boxed objects, as in dependency injection. It accepts compatible references, nulls and exact boxed scalar or record values. No implicit boxed case-to-carrier conversion,
coercion, enum construction, generic value construction, optional defaults, byref/out
arguments or private execution is supplied. The TypeInfo.CreateInstance overloads
retain their existing reference-class-only contract.

UnboundMetadata, UnsupportedType, AccessDenied, MissingConstructor and
InvalidArguments distinguish validation failures. Argument validation precedes
execution; constructor faults remain terminal. Descriptor identity resolves within
the current loaded program; access and arguments are rechecked per invocation.
This retains constructor selection, not a compiled execution plan.
See the [tested union construction case](/features/reflection/#development-case-preparing-union-constructors-for-routes).


Each sequence overload, `Invoke(Sequence<Object?>)` or `InvokeValues(Sequence<Value>)`, copies a dynamic argument
collection before using the same retained-constructor invocation contract. This
supports cached route bindings without exposing private array-allocation services.
The caller controls collection mutation while it is copied. It adds no overload
selection or coercion, and provider/constructor Faults remain terminal.

<a id="dynamic-managed-arrays-development-2026-10-07"></a>

## Dynamic managed arrays

[ArrayReflection](xref:System.Runtime.Reflection.ArrayReflection) supplies bounded
operations used by independently compiled JSON mapping:

- `Create(arrayType: TypeInfo, length: int) -> Object` allocates an initialized vector.
  Use an array descriptor such as `typeof(int[])`; `length` must be nonnegative.
- `GetLength(array: Object) -> int` returns vector length.
- `GetValue(array: Object, index: int) -> Object?` boxes scalars and preserves references/null.
- `Create(arrayType: TypeInfo, values: Object?[]) -> Object` creates a new vector from
  a runtime-backed **array** descriptor and copies exact boxed scalars or compatible references.

For example, `ArrayReflection.Create(typeof(int[]), [1, 2])` produces a managed Int32
vector. Input element storage is copied; referenced objects retain identity. Operations
use ordinary VM type, bounds, allocation and rooting checks. Invalid indexes, wrong
boxed types, null array inputs, unbound descriptors and unsupported element types cause
terminal runtime Faults; these methods do not return ReflectionError. Supported elements
are the runtime's built-in numeric/Boolean/Character scalars, Int32-backed enums and
object-reference types, including arrays. Enum elements require exact enum boxes; an
Int32 box is not interchangeable with an enum box. Native enum vectors retain verified
`Array<T>` backing and exact element identity through Object views. Custom structs/unions and multidimensional arrays are unsupported.

Compared with [.NET Array](https://learn.microsoft.com/en-us/dotnet/api/system.array),
which supplies instance GetValue/GetLength and length-based CreateInstance overloads,
this facade takes Object and a vector descriptor because the dynamic caller has no
compile-time element type. The length overload initializes every element to its default (zero or null), using
ordinary managed allocation. Unlike .NET `Array.CreateInstance(elementType, length)`,
both Create overloads accept the array type, preserving this facade’s existing contract.
The values overload additionally copies its input. Native execution requires a retained
supported vector shape; this is not arbitrary runtime code generation. A future checked Result API remains possible without exposing
the internal RuntimeServices surface. Introspection descriptors alone stay non-executable.

<a id="generic-parameter-variance-development"></a>

## Generic parameter variance

`System.Introspection.GenericParameterTypeInfo : TypeInfo` represents an unbound
type parameter returned by an open definition's `GetGenericArguments()` or
`GetGenericArgument(index)`. Its read-only `Variance: GenericVariance` property
returns `Invariant = 0`, `Covariant = 1` (`out`) or `Contravariant = 2` (`in`).
Missing annotations mean invariant. Parameter identity remains declaring definition
plus ordinal; variance is declaration information, not a new type identity.

For example, discover a definition through `AssemblyInfo.GetTypes()` and match
its argument with `GenericParameterTypeInfo parameter => parameter.Variance`.
The [executable consumer](https://github.com/marinasundstrom/neoclr/blob/main/docs/validation/interface-variance/introspection/Main.rvn)
checks all three values. Closed `Producer<Animal>` exposes Animal as its argument,
not the declaration's parameter. Ordinary `ParameterInfo.IsOut` remains the method
output-argument convention and does not mean covariance.

This follows .NET's placement of variance on generic parameter metadata, with a
specialized descriptor and enum instead of the combined GenericParameterAttributes
flags. It does not add method generic-definition discovery. Development native
assembly/module discovery supports open definitions with explicit reflection-root
schema 6 retention: `typeCatalogs` lists exact assembly identities; the `types`,
`moduleCatalogs` and `moduleFunctions` arrays remain required. Retain module names
separately through `moduleCatalogs` when using GetModules. Type-catalog retention
does not grant construction or member invocation. Unretained assemblies and foreign
module scopes fault. Empty declared modules return empty arrays. Ordinary discovered
types still need supported native shapes; open member and relationship queries
remain unsupported. No Raven Runtime Contract change is required.

<a id="generic-argument-sequences-development"></a>

### Generic argument sequences

`TypeInfo.GetGenericArguments()` returns a freshly populated sequence in declaration
order, using the same count and indexed handle queries as `GenericArgumentCount`
and `GetGenericArgument(index)`. Nongeneric types return an empty sequence. Argument
descriptors retain concrete type identity for constructions and owner/ordinal
identity for open parameters; this follows .NET's distinction between a generic
definition's parameters and a construction's actual arguments.

The class-library implementation reserves one result array and fills it through
`RuntimeTypeInfo.FromHandle`; it no longer depends on a separate native snapshot
binding for this operation. Closed nominal constructions are qualified in
interpreter, AOT and managed JIT by the
[consumer](https://github.com/marinasundstrom/neoclr/blob/main/docs/validation/interface-variance/introspection/closed/Main.rvn).
The sibling open-definition consumer qualifies declaration parameters and variance
in interpreter, AOT and managed JIT through explicit type-catalog retention. This
does not grant construction or reflective invocation rights.


## Function invocation (provisional)

[FunctionReflection](xref:System.Runtime.Reflection.FunctionReflection) provides
`Invoke(function: Object?, arguments: Object?[]) -> Result<Object?, ReflectionError>`
for native structural function values. It validates receiver, count and argument
types before calling. Invalid input is a Result error; target faults propagate.
See [function invocation](functions.md#functionreflectioninvoke-provisional-development-api)
for supported signatures, null/no-result behavior and the generic overload that
projects the function return type. Exact boxed owned records, including
CancellationToken, are now supported arguments as well as results. This differs from .NET Delegate.DynamicInvoke's exception contract and
uses the existing neoCLR reflection error convention.

<a id="fields-and-type-initializers-development"></a>

## Fields and type initializers

`FieldInfo.IsInitOnly`, `IsLiteral` and `ConstantValue: Optional<Object>` distinguish
readonly storage from storage-free Int32 literals. `GetFields` applies Public/NonPublic
and Instance/Static flags to all three categories; its default includes public instance
and static fields. Metadata inspection and literal reads never initialize the owner.
`TypeInfo.IsBeforeFieldInit` exposes relaxed initialization timing, while
`TypeInfo.TypeInitializer: Optional<ConstructorInfo>` describes the private static `.cctor`.
It is excluded from ordinary methods and public instance constructor enumeration.
This descriptor does not grant direct invocation of a runtime-owned initializer.

Field `GetValue`/`SetValue` support public instance fields of nongeneric reference
classes and public static fields of nongeneric nominal records. Static operations
ignore the receiver, like .NET FieldInfo. The boxed getter returns `Result<Object?, FieldReadError>`. Exact reads return `Result<Value, FieldReadError>`, preserving the declared type of
supported scalar, reference and structural union fields. For example, reading an
`int | bool` field that contains 42 produces a carrier whose `Is<int | bool>()`
returns true. The generic `SetExactValue<T>` packs the argument using its static type.
For an `int | bool` field, declare `let answer: int | bool = 42` and call
`field.SetExactValue(model, answer)`. Passing a bare `42` packs an `int` and
returns `FieldWriteError.InvalidValue`. Use `SetExactValue<Model?>(model, null)`
to supply a typed null. Passing an existing [Value](value.md) selects the
carrier overload and preserves its represented type. Read the carrier with `GetExactValue(receiver)`. Use `GetValue` and `SetValue` for boxed arguments and results. Both paths use an `Object?` receiver.
Writes return `Result<(), FieldWriteError>`. Both operations can report
`UnboundMetadata`, `UnsupportedField`, `AccessDenied` or `InvalidReceiver`.
A readonly or literal write reports `AccessDenied`. A write with an incompatible
value reports `FieldWriteError.InvalidValue` and leaves the field unchanged.
Use `ToReflectionError()` when combining several reflection operations. Successful storage access runs normal type
initialization, once per closed owner in the invocation; initializer faults remain
terminal and are never converted to successful reflection results.

Interpreter execution and retained JIT/AOT access use ordinary verified field
operations. Native compilation requires reflection-roots schema 7: each type row
adds Boolean `fields`, `fieldGetters`, `fieldSetters`, and `constructors` to the
schema-6 policies. Getters/setters require field metadata; constructor retention
is descriptive and does not make private constructors callable. Existing generic
reflection execution, custom boxed value payload and boxed instance-struct field
limitations remain; these are execution gaps rather than erased type information.
See `docs/validation/field-reflection` for the executable contract and fault checks.

These descriptor additions require a matching runtime and System.Runtime bundle;
old RuntimeFieldInfo provider layouts must be rebuilt. Legacy source-origin token tables
remain readable, with absent tokens reported as None. No change to ordinary Raven/.NET
reflection or compiler Runtime Contract selection is implied.

## Generic definition and construction (development)

`TypeInfo.GetGenericTypeDefinition() -> TypeInfo` returns the exact declaration
of a generic definition or construction; nongeneric inputs fault.
`MakeGenericType(arguments: Sequence<TypeInfo>) -> Result<TypeInfo, GenericTypeError>`
closes a generic definition with ordered, closed arguments. It validates arity,
argument admissibility and constraints. Errors are InvalidDefinition, ArgumentCount,
InvalidArgument and NotRetained. Native execution can only return retained closed
specializations; an absent transition returns NotRetained. Partially open types,
Void, borrowed references, pointers and runtime handles are not supported arguments.
Unlike .NET's exception-based API, recoverable construction errors use Result.
No object is instantiated by either operation; constructor invocation still needs
its own retention/access grant.

### Constructing vector types

`TypeInfo.MakeArrayType() -> TypeInfo` returns the zero-based managed vector
identity for its element type. It allocates no array storage. For example,
`typeof(int).MakeArrayType()` equals `typeof(int[])`, and calling it on
`typeof(int[])` produces `typeof(int[][])`.

This follows the parameterless [.NET Type.MakeArrayType contract](https://learn.microsoft.com/en-us/dotnet/api/system.type.makearraytype?view=net-10.0).
The rank-taking overload is not implemented. Open element types, void, byrefs,
pointers and runtime handles are currently unsupported and fault; these are
bounded implementation gaps, not a new general array contract. Native/JIT
construction requires the resulting vector shape to be retained in the image,
including through an executable array cast or an explicit type token. Type
construction and reflective array creation share this inventory.

Useful consumers include `ArrayReflection.Create(arrayType, values)` and
`JsonSerializer.Deserialize(text, arrayType)` when an element type is selected
at runtime. Both have built-in tests. The JSON mapper already receives a complete
target type and therefore does not reconstruct it unnecessarily.
`MakeGenericType` has a production consumer in DI's open-registration closure:
requested service arguments close the implementation definition before constructor
planning and per-closed-type caching.

### Length-based allocation (development 2026-11-21)

```raven
let values = ArrayReflection.Create(typeof(int[]), 2)
let count = ArrayReflection.GetLength(values)
```

The [Raven usage example](../samples/metadata-forwarding/dynamic-arrays/Consumer.rvn)
shows length, null reference defaults, empty arrays and terminal invalid inputs.
Its standalone extended-CLI execution is not yet qualified; the validation record
tracks the remaining bootstrap/metadata prerequisites.
Both engines support allocation of their existing scalar/reference array shapes;
this does not broaden the native GetValue boxing profile. Custom value types and
multidimensional arrays remain unsupported. Negative lengths, unbound/nonvector
descriptors and allocation limits fail terminally, consistent with the existing facade.
