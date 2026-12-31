# Modules

> **Preview availability** — The module APIs are under development.

A module gives a name to a group of types, functions and constants. Import
that name to use the declarations in another file. If the module comes from
a library, reference the assembly that provides it.

## Raven declarations and imports

This example declares a function in one module and reserves another name for later.

```raven
module Example.Numbers {
    public func Answer() -> int {
        42
    }
}

module Example.Reserved {
}
```

The consumer uses the file-scoped form:

```raven
module Example.App

import Example.Numbers.*

func Main() -> int {
    Answer()
}
```

The import makes `Answer()` available in `Example.App`. The interpreter reports
`Int32(42)`, and the native sample prints `42`. [Sample source and run instructions](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/declaration-modules)

## Names and ownership

The sample assembly is called `DifferentPackage`. That is the name a consumer
references when it adds the library. In Raven source, the consumer imports
`Example.Numbers`, the module that owns `Answer`. Naming an assembly after its
main module is a useful convention, and the two names can differ.

A module can own types, functions and constants. Types own their methods and
fields. A dotted module name can have a parent path with no declarations of its
own. Two assemblies can contribute to the same namespace. Each declaration
retains its defining assembly, and ordinary import ambiguity rules apply.

<a id="what-the-foundation-provides"></a>

## Find a module at runtime

`Example.Reserved` has no members. It still appears in the assembly’s module
catalog. If you list modules in a native executable, check which catalogs
the build retains. See [module discovery](/docs/introspection.html#logical-modules-development-2026-10-10)
and [library modules](/docs/namespaces.html).
