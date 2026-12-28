# Modules

> **Preview availability** — The module APIs are under development.

Modules are neoCLR's named containers
for types, functions and constants. They provide the qualified names used by imports.
Assemblies retain deployment and dependency identity.

## Raven declarations and imports

This checked sample uses a module with a function and a reserved empty module:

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

## What the foundation provides

The sample also declares `Example.Reserved` with no members. neoCLR metadata
preserves that module and its assembly owner. On the .NET target Raven projects
modules onto namespaces, so an empty module has no separate metadata identity.

Use [the module catalog contract](/docs/introspection.html#logical-modules-development-2026-10-10)
when enumerating modules at runtime. It covers empty modules and catalog retention
in native executables. For the authoring and persistence rules, see the
[declaration module specification](https://github.com/marinasundstrom/neoCLR/blob/main/docs/declaration-modules.md).
To find an API by subject, browse [library modules](/docs/namespaces.html).
