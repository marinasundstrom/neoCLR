# Ordinary CLI fixture

`scalar.dll` is a deterministic, unsigned CLI assembly emitted by the adjacent
System.Reflection.Metadata generator. It contains global Identity(Int32) and
Main() methods, one Int32 local signature, and no #Neo stream. The generator also
loads the image in .NET and verifies result 42. `report.json` records independent
PE/signature offsets for mutation tests and the comparison runtime.

Regenerate from the repository root:

```sh
dotnet run --project tests/fixtures/cli-authoritative/generator -- tests/fixtures/cli-authoritative
```

`cargo test --test cli_metadata` tests direct runtime admission and malformed-input
rejection. The [profile](../../../docs/cli-metadata-profile.md) records its limits.

`nominal.dll` is emitted by `generator/Nominal.cs`. It declares Demo.Cell (class)
and Demo.Pair (struct), each with an Int32 field and constructor. Global paths pass
constructed values through typed identity methods and locals, then read the field.
Both return 42 in .NET. `nominal-report.json` records the actual core identity and
independent table/blob/body offsets for malformed-input tests.

`tests/support/cli_nominal.rs` supplies the minimal native Object/ValueType foundation
under that explicit identity, then selects its Object root. This tests mapping the
CLI application onto the existing runtime contract; it is not a CLR core-library
importer or a replacement runtime library. `cargo test --test cli_nominal` exercises
the interpreter path; the codegen linking suite executes both paths natively.

## Extended CLI namespace/tuple fixture

`tuple-library.dll` and `tuple-consumer.dll` use `neoCLR.CLI.1` and #Nex with real
MethodDef/MemberRef/AssemblyRef rows and nested named tuple signatures. The library
exports Example.Values.Echo, a same-named function in another namespace, and a global
scalar function. The consumer forwards a tuple through the scoped Echo import.
The C# metadata API authors, reads and imports these declarations; both execution
engines execute them with an existing native host constructing nonzero tuple values.
These extended images are not programs for an unmodified CLR.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-cli tests/fixtures/cli-authoritative
cargo test --test cli_extended
cargo test -p neoclr-codegen --test linking extended_cli_namespace_tuple_imports_execute_natively
```

The [compiled C# consumer](../../../tools/metadata/NeoCLR.Metadata.Experimental.Tests/ExtendedCliChecks.cs)
uses the existing function/tuple/import APIs and the new persistence entry points.
`tuple-report.json` records table/blob offsets independently through .NET's
System.Reflection.Metadata for malformed-image tests. GUIDs are per-authored-graph;
regeneration preserves semantic shape, not byte-identical MVIDs.

Scalar-union fixtures are generated with:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-unions tests/fixtures/cli-authoritative
```

`UnionLibrary` and `UnionConsumer` forward Int32/Boolean unions with reversed
parameter/result order, preserving existing set identity. See
[validation](../../../docs/validation/extended-cli-union-20261114/README.md).

The intersection fixture uses ordinary empty interface TypeDefs and a namespace
function whose parameter/result are reordered intersections:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-intersections tests/fixtures/cli-authoritative
```

The native host constructs an object implementing both interfaces; both engines
verify its reference identity and field value across the call. See
[validation](../../../docs/validation/extended-cli-intersection-20261114/README.md).
