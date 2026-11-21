# Grapheme storage — 2026-11-21

Extended CLI now persists existing System.Character runtime storage using #Nex
binding kind 0x80, ordinary ValueType ancestry and VALUETYPE signatures. CLI UTF-16
Char is not repurposed. The runtime's immutable UTF-8 grapheme semantics are unchanged.

## Validation

- 203/203 C# metadata contract groups pass, including ordinary CLI Char code-unit
  preservation. Focused extended authoring verifies grapheme facts and introspection,
  Read/Replace methods with typed ldobj/stobj, and rejected kinds/flags/reserved bits.
- 13 CLI loader and 37 extended nominal tests pass (50 total). C# and Raven artifacts
  preserve A, decomposed e + combining acute, a ZWJ emoji and a regional-indicator flag
  through argument/local/call/storage flows. The C# image also exercises stobj.
- Native macOS ARM64 executes both saved images as extended dependencies. A host
  creates a decomposed grapheme, passes it through the library and checks its original
  three UTF-8 bytes remain, returning 42. The helper links the existing native text
  kernel when character bindings are requested; other nominal tests keep their setup.
- Raven's standalone driver probe passes with the canonical ownership manifest and
  a matching isolated CLI bootstrap. Five target/profile cases pass on net11.0,
  including explicit .NET non-admission and wrong-assembly/reference-class rejection.
- API reference/source fingerprint check passes. Raven whitespace format commands
  completed; two reported workspace-loading warnings. No unrelated website build.
- The actual 263-source System.Runtime retry now passes Character declaration admission
  and reports NEOMETA003 for System.Text.EncodingError. This does not prove complete
  Character bodies/interfaces, full-core emission/execution or format-default readiness.

## Compiler corrections and bounds

Standalone ownership selected historical System.Char rather than System.Character.
Source provider signatures also needed canonical grapheme normalization, and the CLI
special-type view needed to recognize the selected Character value declaration for
neoCLR only. Those fixes are in Raven main. Ordinary .NET policy remains unchanged.

The retained documentation CoreProbe still declares Char. The driver probe copies it
privately and renames that declaration to Character using Cecil; it never overwrites
the API reference. This explicitly scoped temporary transport fixture is not proof
that the old bootstrap supports every current Character API. A real native core
cannot be combined with a duplicate executable Character owner. An attempted expansion
of standalone native ownership options was reverted; configuration restrictions remain.
The original sample's m_value mutation was also removed: Raven preserves immutable
grapheme payloads and now replaces a whole local value. C# authoring separately tests
whole-value replacement through stobj.

## Reproduction and provenance

Base neoCLR b016beca7 and Raven c1be7d727. This slice rebuilds Raven main with the
matching metadata project; it does not reuse the older compiler binary. Driver probe
hashes record its private bootstrap and saved output. Runtime tests supply the explicit
synthetic core. Full-core compilation uses the source-owned project from the earlier
project migration evidence.

```sh
dotnet build /path/to/Raven/src/Raven.Compiler/Raven.Compiler.csproj -f net10.0 -p:UseRavenCoreReference=false -p:NeoClrMetadataProject=/path/to/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -p:WarningLevel=0
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project /path/to/Raven/tools/NeoClrMetadataProbe -p:NeoClrMetadataProject=/path/to/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj -p:WarningLevel=0 -- --grapheme-driver /path/to/Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll /path/to/neoclr fresh/driver
dotnet test /path/to/Raven/test/Raven.CodeAnalysis.Tests/Raven.CodeAnalysis.Tests.csproj -p:WarningLevel=0 --filter 'FullyQualifiedName~CliCharacterStorageRequiresTheSelectedNeoClrValueProvider|FullyQualifiedName~CharacterIdentityFollowsTheSelectedTarget'
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
cargo test --test cli_nominal_extended --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_grapheme_storage_executes_natively
python3 scripts/build-api-docs.py --check
dotnet /path/to/Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use the repository .NET/Xcode SDK environment and fresh output directories. The profile
project targets net11.0; an initial net10.0 invocation failed before running tests and
was corrected. Final XML remarks do not alter emission. Imported grapheme bindings,
reference-only grapheme providers and full source-core qualification remain gaps.
[Encoding](../../design/extended-cli-v1.md#grapheme-storage-binding--2026-11-21).
