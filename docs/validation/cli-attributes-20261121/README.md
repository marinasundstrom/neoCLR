# Assembly and physical CLI module attributes — 2026-11-21

Port the external-constructor/primitive attribute profile to ordinary CustomAttribute
rows, with separate Assembly and Module parents. The author explicitly selected the
physical CLI module rather than logical Raven declaration modules. No extension bit,
new instruction, language syntax or Runtime Contract change is introduced.

## Validation

- C# metadata suite: 203/203 contract groups pass. Targeted authoring validates
  assembly/module separation, external constructors, String fixed data, malformed
  owner/constructor/prolog rejection and legacy-native rejection. Ordinary and extended
  PE files expose the physical annotation to .NET ManifestModule.GetCustomAttributesData.
- Rust: 13 loader integration tests, 11 nominal integration tests and 2 new blob
  decoder tests pass. Includes String/Int32/Boolean, null/empty strings, named fields
  and properties, malformed/trailing/duplicate data, assembly friend access and
  module-only/stranger denial. Final saved Raven fixtures requalify all 11 nominal tests.
- Native: two focused tests pass, with 26 existing C#/Raven nominal entry executions
  and the Raven module attribute entry returning 42. Faulting dependency constructors
  are never invoked. Shared verification enforces assembly-only friendship.
- Raven `NeoClrMetadataProbe --native-attributes` passes existing attribute checks
  plus separate assembly/module emission, IModuleSymbol reimport and atomic legacy
  rejection. The source-core probe baseline was established before compiler changes;
  no Runtime Contract mapping changed. Fresh compiler build succeeds with zero warnings.
- API reference/source fingerprint check passes. Website content reviewed/updated;
  no unrelated website build was run.

## Exact scope and remaining gaps

The compiler uses neoCLR main based on 155058090 and Raven unified main based on
5d432eb4e (the implementation is in this paired slice's commits). Full System.Runtime
reuses the full-source project from `../cli-project-20261121/full-core.rvnproj` and
its existing source ownership. It still exits 1, publishes no assembly, and reports:

```
NEOMETA003: Native metadata encoding failed: extended assembly/module attributes require assembly-scoped constructors and primitive arguments.
```

Its assembly annotation is the source-local InternalsVisibleToAttribute in
`neoCLR/Runtime/RuntimePayload.rvn`; local constructor admission remains the next gap.
Other targets and enum/type/array arguments remain outside the extended slice.

The module sample compiles against the source-built native System.Runtime artifact
from `target/cli-typespec-20261114/bundle/lib` and the native AttributeDefinitions
reference fixture. CoreProbe alone cannot resolve this concrete constructor dependency.
Legacy native references use hashed native module/type names, so they cannot yet link
directly to the new consumer's AssemblyRef-based runtime identity. Tests therefore
supply explicit matching synthetic core/provider contracts, with faulting constructors.
`tests/support/cli_nominal*.rs` defines those substitutes. This is NOT full source-core
execution or a claim of general mixed-format linking. AttributeDefinitions.dll is
saved as a compiler reference, not as the executable provider used in these tests.

C# Contracts.dll deliberately places an IVT-shaped raw annotation on the physical
module to verify it never grants assembly friendship. This does not authorize that
placement in Raven's AttributeUsage rules. The Raven sample uses a valid marker.

RavenAttributes.dll comes from the saved AssemblyOnlyAttributes.rvn. RavenModuleAttributes.dll
comes from the checked sample AssemblyAttributes.rvn; both were emitted with the final
compiler/API pair. The final C# fixture includes malformed-row test offsets. SHA256
records identify exact compiler, reference and fixture inputs. PE timestamps can differ
between emissions; the checked-in final images are those executed by saved-fixture tests.

## Reproduction

Use the repository .NET SDK environment (`DOTNET_ROOT=/Users/robert/.dotnet`) and
Xcode SDKROOT/toolchain for Rust/native linking. Create output directories first.
Rebuild Raven.Compiler with `UseRavenCoreReference=false` and `NeoClrMetadataProject`
pointing at the matching neoCLR C# metadata project. With `compiler/rvnc.dll` as that
build and `core.dll` as the source-built native core:

```sh
dotnet compiler/rvnc.dll neoclr --library --native-core-reference core.dll -o AttributeDefinitions.dll samples/metadata-forwarding/AttributeDefinitions.rvn
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference core.dll --reference AttributeDefinitions.dll -o ModuleAttributes.dll samples/metadata-forwarding/AssemblyAttributes.rvn
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference core.dll -o Attributes.dll docs/validation/cli-attributes-20261121/AssemblyOnlyAttributes.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-attributes-authoring
dotnet run --project ../Raven/tools/NeoClrMetadataProbe -p:UseRavenCoreReference=false -p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -- --native-attributes api-docs/reference/NeoCLR.CoreProbe.dll
cargo test --lib cli_metadata::attributes
cargo test --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_physical_module_attributes_execute_natively
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
python3 scripts/build-api-docs.py --check
```

For the full-core gate, run the compiler `neoclr --project` command against the
unchanged full-core project named above. The failure log is preserved verbatim.
