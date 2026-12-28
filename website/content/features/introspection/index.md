# Introspection

> **Preview availability** — The generic type and value metadata examples use the development libraries.

Describe a program's types, members and assemblies without executing the members
you discover. `System.Introspection.TypeInfo` is the shared description contract.
Use [reflection](/features/reflection/) when you need to construct objects or invoke them.

## Get a type description

`typeof(Widget)` describes a declared type. Calling `GetType()` through an Object
still describes the concrete allocation:

```raven
{{TOUR_ACQUISITION}}
```

Compare descriptions with `Equals`, not reference identity or a display name.
Names and metadata tokens are not global or persistent identifiers. Calling
`GetType()` on null faults.

## Find assemblies and modules

`RuntimeContext.Current` describes the loaded program. Its `ExecutingAssembly`
identifies the source caller's assembly, including when called from a dependency.

```raven
{{TOUR_DISCOVERY}}
```

An assembly contributes logical modules, each corresponding to a namespace.
Dotted names are conventions, not a metadata hierarchy. More than one assembly can
contribute the same module name. Discovery lists retained, loaded definitions.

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

[Download the complete introspection tour](/samples/library-introspection-tour.rvn).
The tour covers type identity, modules, metadata tokens and member classification.

## Read further

- [Introspection contracts](/docs/introspection.html) — identity, visibility, attributes and limits.
- [TypeInfo](xref:System.Introspection.TypeInfo) and [module APIs](xref:System.Introspection.ModuleInfo).
- [Reflection](/features/reflection/) — construct, invoke and access members.
- [Native compilation](/features/native-compilation/) — retain metadata for dynamic use.

<a id="walkthrough"></a>

<a id="object-contracts"></a>

<a id="type-classification-development"></a>

<a id="context"></a>

<a id="tokens"></a>

<a id="collections"></a>

<a id="members"></a>

<a id="try"></a>

<a id="design"></a>

<a id="limits"></a>

<a id="objects"></a>

<a id="records-development"></a>

<a id="direction"></a>

<a id="feedback"></a>

<a id="development-case-inspecting-route-declarations-at-startup"></a>

<a id="development-union-classification"></a>

### Union classification

`TypeInfo.IsUnion` describes structural unions. Use
`NominalTypeInfo.IsUnionDeclaration` for nominal Raven union declarations.
UnionTypeInfo and IntersectionTypeInfo expose direct constituent snapshots.
Interface constituents remain nominal and require explicit implementation.
Member/hierarchy queries, open-generic compositions and backend coverage remain
limited; further structural work is parked. See the
[descriptor contract](/docs/introspection.html#structural-composition-descriptors-experimental-2026-10-14).

## Generic parameter information

Generic type parameters expose `GenericParameterTypeInfo.Variance`:
`Invariant`, `Covariant` (`out`) or `Contravariant` (`in`). Obtain parameters from
an open definition's generic arguments. Closed constructions expose actual argument
types. Method `ParameterInfo.IsOut` continues to describe an output argument.
Native discovery supports retained assembly/module type catalogs,
including open definitions and their variance annotations. AOT/JIT require explicit
`typeCatalogs` retention; open member/relationship queries remain unsupported.
See the [reflection reference](/docs/reflection.html).

<a id="development-field-and-initializer-facts"></a>

## Field and initializer facts

FieldInfo distinguishes readonly storage and Int32 literals through `IsInitOnly`,
`IsLiteral` and `ConstantValue`. TypeInfo exposes `IsBeforeFieldInit` and an optional
`TypeInitializer` constructor descriptor. Inspection never runs the initializer.
See the [introspection reference](/docs/introspection.html) and
[reflection execution limits](/docs/reflection.html#fields-and-type-initializers-development).

## Generic state

A closed `ArrayList<int>` is a generic type with a known element type.
`ContainsGenericParameters` tells you whether any part of the description
still depends on an unbound parameter. This also matters for methods: a
nongeneric method on an open generic type can still have unbound parameters.
[TypeInfo API](xref:System.Introspection.TypeInfo) · [MethodInfo API](/docs/api/System/Introspection/MethodInfo/index.html)

When a reflected member accepts a structural value, its declared type can
matter even when the value happens to be an integer. The [reflection example](../reflection/#read-and-write-members)
shows how to preserve that type on a read or write.
