# Local Enum foundation — 2026-11-26

The source-core build exposed System.Enum (flags 0x100081, local TypeDef base) being
classified as a value type by the extended reader. This disagreed with the documented
API and ordinary CLI reader: Enum itself is a reference class, while its concrete
enum descendants are value types. Both extended readers now retain that distinction,
including local enum bases. Immediate authored base binding had the same classification
bug (deferred base binding did not); the constructor is corrected as well.

Reference: [Type.IsValueType](https://learn.microsoft.com/en-us/dotnet/api/system.type.isvaluetype?view=net-10.0).
No type-system redesign, instruction change or custom encoding is needed. The foundation
remains abstract, fieldless and nongeneric with the owned ValueType/Object ancestry.

Validation:
- C# authored local foundation, concrete enum classification, byte-preserving snapshot
  and malformed sealed foundation rejection pass. CLR Type.IsValueType/IsEnum controls
  confirm the classification. `--enum-definitions` also exits successfully.
- The Raven project compiles in source-core mode using its own primitive/unit ownership
  manifest. It does not reference NeoCLR.CoreProbe; a preliminary source-object-root
  attempt did and was not used as qualification. The checked-in fixture is the final
  source-core output, stored as RavenEnumFoundation.dll.
- Both authored and Raven RootValue consumers return 42 in interpreter and native
  execution, using the source-owned Object root. The interpreter asserts foundation
  and concrete enum classifications and rejects the malformed image.
- All five focused interpreter enum tests pass, retaining existing enum storage and
  custom-attribute cases. The native test passes both images.
- RavenDoc source/reference fingerprints pass. No public guest API changes or website build.

Reproduction (matching repository SDK/compiler environment):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-enum-foundation /tmp/enum-foundation-output
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --enum-definitions
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project samples/metadata-forwarding/enum-foundation/EnumFoundation.rvnproj
cargo test --test cli_nominal_extended enum
cargo test -p neoclr-codegen --test linking cli_local_enum_foundation_executes_natively
python3 scripts/build-api-docs.py --check
```

Copy generated images to tests/fixtures/cli-enum-foundation before Rust tests. Build
Raven against the matching local NeoClrMetadataProject with UseRavenCoreReference=false.
No compiler source was changed. The C# authoring test uses the existing CoreProbe
identity as its bootstrap reference; all enum ancestry under test is locally owned.

Full-core retry uses the unchanged source list from
`target/cli-method-bounds-20261121/full-core/full-core.rvnproj`, copied to a fresh
output directory. It advances from the Enum type-shape rejection to
`MVAR outside method scope`. Whole-core/class-library execution, remaining persistence
gaps and making extended CLI the target default remain open. This bounded source-core
sample is not a usable replacement for System.Runtime or proof of full-core readiness.

Raven qualification documentation commit: `ebb53336d`; compiler source remains `71da739d8`.
