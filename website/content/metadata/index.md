# Metadata and compiled libraries

How does a tool list the types in a compiled library when it has no source files?
The compiler records declarations in the assembly’s metadata. A running Raven
program can read the declarations through `System.Introspection`.

## One library, several uses

The [introspection tour](/samples/library-introspection-tour.rvn) starts with
the assembly containing the running code. It prints that assembly’s name,
the assemblies it references, and the types it finds in each of its modules:

```raven
{{TOUR_DISCOVERY}}
```

Use the reference list to see which libraries this assembly depends on. Use
the module list to see what the assembly itself declares. For the source-level
view of the same ownership, see [Raven declarations and imports](/features/modules/#raven-declarations-and-imports).

## From a type to its members

The same tour asks for the methods declared on `int`. It prints the count,
classifies the first descriptor as `Method` and lists that method’s parameter names:

```raven
{{METADATA_TOUR_METHODS}}
```

The method name and parameter list are enough for an editor to offer completion.
A tool that needs to call the method can use [reflection](/features/reflection/).
For descriptor identity and member lookup, see the [introspection contracts](/docs/introspection.html).

## When a type is missing

Check the assembly name first. A referenced assembly can supply a type
that the current module uses without declaring it. Look in the defining
assembly, then check the [module name and imports](/features/modules/).
If you need to call a member, check the [reflection requirements](/features/reflection/)
as well. Finding a declaration alone does not guarantee that you can invoke it.
