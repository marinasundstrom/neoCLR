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
