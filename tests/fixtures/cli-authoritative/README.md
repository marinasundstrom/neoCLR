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
