# Raven project persistence selection — 2026-11-21

Project output now selects the existing NeoClrEmitOptions format through temporary
RavenNeoClrOutputFormat configuration. Native/omitted remains the current default;
ExtendedCli reaches the same writer as direct-source emission. Names are insensitive
to case, whitespace is trimmed, and numeric/composite/unknown values are rejected.
Runtime Contract manifests, binding, references and target semantics are unchanged.
Native core consumers, reference-core consumers and source-core configurations all
retain the selection in the immutable NeoClrProjectConfiguration.OutputFormat property.

This option is migration infrastructure. Author direction requires extended CLI to
become the default neoCLR format after full-library/consumer qualification, with
redundant format selectors and legacy-default paths removed. Keeping extended output
as a permanent opt-in does not meet the goal.

## Validation and findings

- Targeted baseline: native source-core probe passes before the change. Its first
  invocation used a relative directory that the probe resolves twice; rerunning with
  an absolute directory succeeds. No product change was needed for that invocation.
- New extended-project probe passes through real MSBuild evaluation: default/explicit
  Native, ExtendedCli/case-insensitive selection, artifact validation, invalid values,
  and NEOMETA003 rejection with no emitted bytes for unsupported Int64 forwarding.
- Native source-core regression probe passes after the change, including selection
  checks for source-core and native-core consumer configuration branches.
- Fresh net10.0 rvnc build succeeds. A project containing the existing nominal sample
  emits the saved RavenNominal.dll. The checked-in NominalContracts.rvnproj also builds.
- Six Rust nominal tests and one native nominal test pass against the project-built
  saved fixture; native test comprises 24 executions (C#/Raven eleven scalar entries
  and tuple forwarding). Existing class/struct/reference and interface behavior holds.
- Touched C# files were passed through dotnet format whitespace --no-restore. Workspace
  load warnings were reported. No syntax/binding or ordinary .NET target paths changed;
  no claim of a new .NET target matrix is made. No website build was necessary.

## Full-library attempt

A copy of System.Runtime.rvnproj selects ExtendedCli and resolves the original source
Includes and ownership manifest to absolute paths, preserving every source file and
all other project properties. The effective project is full-core.rvnproj; the source
hash inventory records the complete original source set. The driver exits 1 with only
NEOMETA003 as an error (existing source warnings remain), and publishes no assembly.
The first extended writer guard rejects assembly attributes/module constants. Source
inspection confirms InternalsVisibleTo in RuntimePayload.rvn and Pi/E/Tau constants
in System/Math/Functions.rvn. Source-owned Object/primitive declarations, generics,
custom attributes and richer members remain further unsupported metadata.

This establishes the actual first library's persistence blocker, not full-library
success. No input was removed to make the build pass and no legacy fallback occurred.
Downstream libraries are not attempted without a valid extended System.Runtime.
The next slices should port required declarations/metadata, then repeat this build
and the dependent graph from scripts/build-native-class-library.py.

## Reproduction

Use repository .NET/Xcode SDK environments from adjacent records. Build rvnc and
NeoClrMetadataProbe against this repository's metadata project. Compiler build:

```sh
dotnet build ../Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false -p:WarningLevel=0 -p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -o target/cli-project-20261121/compiler
dotnet target/cli-project-20261121/compiler/rvnc.dll neoclr --project samples/metadata-forwarding/NominalContracts.rvnproj
dotnet target/cli-project-20261121/probe/NeoClrMetadataProbe.dll --extended-project api-docs/reference/NeoCLR.CoreProbe.dll target/cli-project-20261121/final-checks
dotnet target/cli-project-20261121/probe/NeoClrMetadataProbe.dll --native-source-core /Users/robert/Projects/neoclr/target/cli-project-20261121/source-core-final
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
```

For the full-core attempt copy full-core.rvnproj to a fresh output directory, update
absolute repository paths if needed, and run `rvnc neoclr --project <copy>`. A clean
output directory is required when checking failure publication. Build probe/driver
serially when project properties differ, to avoid shared restore asset races.

Matching Raven implementation: `19e0e5d90` on unified main.
