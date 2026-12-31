# Introspection

> **Preview availability** — The generic type and value metadata examples use the development libraries.

Describe a program's types, members and assemblies without executing the members
you discover. `System.Introspection.TypeInfo` is the shared description contract.
Use [reflection](/features/reflection/) when you need to construct objects or invoke them.

<a id="walkthrough"></a>

<a id="object-contracts"></a>

<a id="type-classification-development"></a>

## Get a type description

`typeof(Widget)` describes a declared type. Calling `GetType()` through an Object
still describes the concrete allocation:

```raven
{{TOUR_ACQUISITION}}
```

Compare descriptions with `Equals`, not reference identity or a display name.
Names and metadata tokens are not global or persistent identifiers. Calling
`GetType()` on null faults.

<a id="context"></a>

<a id="tokens"></a>

## Find assemblies and modules

`RuntimeContext.Current` describes the loaded program. Its `ExecutingAssembly`
identifies the source caller's assembly, including when called from a dependency.

```raven
{{TOUR_DISCOVERY}}
```

An assembly contributes logical modules, each corresponding to a namespace.
Dotted names are conventions, not a metadata hierarchy. More than one assembly can
contribute the same module name. Discovery lists retained, loaded definitions.

<a id="collections"></a>

<a id="members"></a>

## Inspect members

Type descriptions expose methods, fields, constructors and properties. These
sequences describe members; reading them does not invoke an accessor or method.

```raven
{{TOUR_MEMBERS}}
```

Queries enumerate declarations on the requested type rather than walking its base
types. Inspect `BaseType` explicitly when needed. Nonpublic metadata visibility
does not grant permission to invoke or read those members.

## Work with the results

Iterate the results to find a member, or use a query to filter them. For
example, you can read attribute data without constructing the attribute
object. A native build must retain the metadata you plan to inspect.

<a id="try"></a>

<a id="design"></a>

<a id="limits"></a>

<a id="objects"></a>

<a id="records-development"></a>

<a id="direction"></a>

<a id="feedback"></a>

<a id="development-case-inspecting-route-declarations-at-startup"></a>

<a id="development-union-classification"></a>

<a id="union-classification"></a>

## Identify a union

Use `TypeInfo.IsUnion` for structural unions and
`NominalTypeInfo.IsUnionDeclaration` for a named Raven union. For a structural
union or intersection, inspect the direct constituents of `UnionTypeInfo` or
`IntersectionTypeInfo`. Check the [descriptor limits](/docs/introspection.html#structural-composition-descriptors-experimental-2026-10-14)
before querying members, inheritance or open generic types.

<a id="generic-state"></a>

## Does a type still need arguments?

A closed `ArrayList<int>` is a generic type with a known element type.
`ContainsGenericParameters` tells you whether any part of the description
still depends on an unbound parameter. This also matters for methods: a
nongeneric method on an open generic type can still have unbound parameters.
[TypeInfo API](xref:System.Introspection.TypeInfo) · [MethodInfo API](/docs/api/System/Introspection/MethodInfo/index.html)

## Generic parameter information

Inspect the generic arguments of an open definition to see its type
parameters. For each one, `GenericParameterTypeInfo.Variance` gives
`Invariant`, `Covariant` (`out`) or `Contravariant` (`in`). On a closed
type, the arguments give the actual types, such as `int` in `ArrayList<int>`.
Use `ParameterInfo.IsOut` to check whether a method writes to an argument.

For JIT or AOT discovery, retain `typeCatalogs` to find open definitions
and their variance. Queries for members and relationships on open types
are currently unsupported. [Reflection reference](/docs/reflection.html)

<a id="development-field-and-initializer-facts"></a>

<a id="field-and-initializer-facts"></a>

## Inspect a field without running its initializer

Use `FieldInfo.IsInitOnly` to identify readonly fields. For an `Int32` constant,
check `IsLiteral` and read `ConstantValue`. `TypeInfo` exposes `IsBeforeFieldInit`
and an optional
`TypeInitializer` constructor descriptor. Inspection never runs the initializer.
See the [introspection reference](/docs/introspection.html) and
[reflection execution limits](/docs/reflection.html#fields-and-type-initializers-development).

When reading or writing a field whose declared type is a union, preserve that
type even if the current value is an integer. See the [reflection example](../reflection/#read-and-write-members).

## Read further

- [Introspection contracts](/docs/introspection.html) — identity, visibility, attributes and limits.
- [TypeInfo](xref:System.Introspection.TypeInfo) and [module APIs](xref:System.Introspection.ModuleInfo).
- [Reflection](/features/reflection/) — construct, invoke and access members.
- [Native compilation](/features/native-compilation/) — retain metadata for dynamic use.

[Download the complete introspection tour](/samples/library-introspection-tour.rvn).
The tour covers type identity, modules, metadata tokens and member classification.
