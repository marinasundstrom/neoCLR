# Local reference fields — 2026-11-21

Port the existing class-reference field contract from docs/class-semantics.md to
standard FIELD signatures, CLASS TypeDef references and ldfld/stfld. Local class and
interface fields are supported in class and struct owners. Raven's current emission
already supplies these instructions; no compiler special case or new extension tag
is needed. Preserve Object/ValueType ancestry and existing reference/value behavior.

## Finding and correction

The initial native run rejected a struct reference-field null store: null adaptation
spilled the unchanged managed receiver into a byref local outside the native profile.
Adaptation now leaves the lower stack below the first null conversion intact. This
retains the receiver and converts the stored value without unnecessary temporaries.
The C# fixture exercises that path for class and struct owners. The Raven sample
checks shared identity, interface dispatch through a stored field and independent
field replacement after copying a struct. Every successful entry returns 42.

## Validation

- 203/203 metadata contract groups pass, including ordinary .NET execution of the
  authored reference-field cases and extended inspection/round-trip.
- Final focused authoring adds malformed FIELD prefix and CLASS/VALUETYPE/category
  rejection cases. The saved C# fixture and report come from that final run.
- Nine Rust tests pass: cli_nominal_extended six and cli_null_flows three, including
  the final fixtures and existing null-flow regressions.
- Native nominal test passes with 24 executions: eleven scalar entries and tuple
  forwarding for both the authored and Raven fixture. This run precedes the final
  C# fixture regeneration adding negative signature checks, which change no executed
  bodies; final artifacts are covered by the Rust recheck.
- Raven compilation succeeds without diagnostics. API fingerprint check passes.
  No website build was needed. Compiler/metadata/source/artifact hashes are recorded
  in provenance.txt; the compiler from the previous slice was reused with the newly
  built metadata DLL. No Raven compiler source was changed.

Reproduction uses the repository .NET SDK and Xcode SDK environment from adjacent
validation records. Emit to fresh paths and copy the resulting DLLs/report into
 tests/fixtures/cli-nominal-extended before execution checks.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-reference-fields-20261121/final-authoring
dotnet target/cli-abstract-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-reference-fields-20261121/raven/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test cli_nominal_extended --test cli_null_flows
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
python3 scripts/build-api-docs.py --check
```

## Remaining end-to-end requirement

The author explicitly requires the full class library to compile, then Raven consumers
to compile and run against it. The minimal selected core used here is only a fixture,
not evidence of that gate. Static inspection of Raven NeoClrCommand.RunProject and
NeoClrProjectMetadataProvider shows project builds currently select native persistence;
--extended-cli is a direct-source switch. scripts/build-native-class-library.py builds
System.Runtime first, followed by its dependent libraries through those project APIs.
Project format selection and source-core declaration admission therefore precede
full extended-format qualification. No full-library extended build is claimed here.

Other field types, static/readonly storage, source-owned core roots/primitives,
generics, attributes and broader members remain migration gaps. The next work should
be driven by the actual library build graph, preserving its Runtime Contract setup.
