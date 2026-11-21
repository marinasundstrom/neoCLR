# Local Int32 enums — 2026-11-21

Standard TypeDef/FieldDef/Constant rows now preserve existing local Int32 enum
contracts, including System.Enum ancestry, FlagsAttribute, aliases and negative values.
CLI I4 evaluation-stack values adapt to nominal runtime storage at calls, returns,
locals, fields and typed managed-address boundaries. No engine redesign or #Nex bit.

## Validation

- 203/203 C# contract groups pass. Final focused authoring additionally invokes
  EnumMain in both ordinary and extended assemblies on .NET, exercising class fields,
  local addresses, ldobj/stobj and calls. Reflection confirms enum/underlying/Flags
  identity; RoundTrip preserves -1, 0, 42, 99, Int32.MinValue and Int32.MaxValue.
- 13 CLI loader and 33 extended nominal tests pass (46 total). Both saved C# and
  Raven images verify and execute; malformed flags, value__ storage, literal flags,
  constant kind and ancestry reject in both readers.
- Native macOS ARM64 execution passes both saved images. The Raven entry also checks
  negative, unnamed and extreme values; the C# entry exercises ldobj/stobj and fields.
- Raven compiles EnumStorage.rvn without diagnostics against the explicitly selected
  source-built native core. Runtime tests use the explicit synthetic core with
  Object/ValueType/Enum ancestry. No full source-core execution is claimed.
- The actual 263-source System.Runtime retry still fails with NEOMETA003:
  `extended attributes require primitive arguments` (see full-core.log).
- API source/reference fingerprint check passes. No unrelated website build.

## Reproduction and bounds

Base neoCLR 37a4342c3; Raven main 6651f3e06. Reuse compiler binaries built from Raven
1bd81e786 (later Raven commits are documentation), replacing the metadata DLL with
this slice's build. The core reference is the source-built 2026-11-14 System.Runtime.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet target/cli-enum-20261121/compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenEnumStorage.dll samples/metadata-forwarding/EnumStorage.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_enums_execute_natively
python3 scripts/build-api-docs.py --check
dotnet target/cli-enum-20261121/compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use the repository .NET and Xcode SDK/toolchain environment and fresh output paths.
Saved fixtures were generated before the final added .NET EnumMain assertion; the
emitted graph is unchanged. Final authoring is logged separately; PE image IDs can
vary between emissions. Hashes identify the saved artifacts executed by Rust tests.

Imported/wider enums, source-owned System.Enum, enum-valued attribute arguments,
readonly String/Boolean storage and broader core declaration admission remain gaps.
The full-core retry is recorded separately; full class-library qualification and the
extended-format default switch remain open.
[Encoding/research](../../design/extended-cli-v1.md#local-int32-enums--2026-11-21).
