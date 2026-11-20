# Direct instance-method persistence — 2026-11-21

Port existing local nonvirtual class/struct instance methods to extended CLI without
changing Raven semantics. Reuses the ordinary CLI receiver model: MethodDef HASTHIS,
receiver excluded from declared parameters, class reference versus managed struct
pointer. The writer and both readers admit the same bounded declarations. The
runtime marks all value-type instance receivers byref, not just constructors.

## Qualification

- C# authoring fixture executes all four scalar entries on ordinary .NET (42), then
  writes extended metadata and checks ownership, ancestry and snapshot round-trip.
- 203/203 C# metadata contract groups pass.
- 14 focused Rust tests pass: ordinary nominal (6), extended nominal (3), interface
  inheritance (2) and Self (3). Final receiver-classification assertions pass (3 tests).
- Native extended nominal test passes with ten executions: C# and Raven class/static,
  struct/static, class/instance, struct/instance and nominal tuple forwarding.
- API reference source/snapshot fingerprint check passes. No website build needed.

`NominalContracts.rvn` is compiled with unified Raven main `238ec3302` and the changed
metadata library against `api-docs/reference/NeoCLR.CoreProbe.dll`. Class instance reads
and mutable struct setters execute in both engines. The Raven struct consumer checks
that changing a copy leaves its source unchanged. C# additionally calls a class setter.
The fixture core is the existing minimal selected Object/ValueType foundation, not a
claim of complete core-library migration. The malformed global-instance flag case is
rejected by both readers. Existing malformed fields/ancestry/signatures remain covered.

## Reproduction

Use the repository .NET SDK and Xcode SDK environment as in adjacent qualification.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-instance-20261121/final-fixture
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-build
dotnet target/cli-nominal-extended-20261121/compiler-fixed/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-instance-20261121/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test cli_nominal_extended --test cli_nominal --test cli_self --test cli_inheritance
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
python3 scripts/build-api-docs.py --check
```

The driver from the previous slice is reused with its metadata DLL refreshed from
this slice's build. Emit Raven to a fresh output path. Fixture DLLs/report are copied
to `tests/fixtures/cli-nominal-extended` before Rust/native tests. Saved hashes identify
actual compiler, library and fixture inputs; logs record final checks.

## Remaining scope

Only direct local nonvirtual calls are added. Nominal callvirt, virtual declarations,
inheritance/implementation classes, external member imports, generic types and richer
fields remain migration gaps. No nullable annotation, allocation, lifetime, dispatch
or exception semantics are redesigned. Existing CLI/native contract research from
[the nominal profile](../../design/extended-cli-v1.md) applies; no new extension tag
or provisional bridge representation is introduced.
