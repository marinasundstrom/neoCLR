# Init-only setter persistence — 2026-11-21

Extended CLI uses the existing ordinary writer's .NET encoding: required IsExternalInit
modifier on the instance setter's Void return, with ordinary Property/MethodSemantics.
Both readers retain the property contract; constructed setter MemberRefs must match
the modifier on their definition. No new runtime initialization barrier or #Nex bit.
See [the format contract](../../design/extended-cli-v1.md).

## Validation

- Raven samples/metadata-forwarding/init-setters/Consumer.rvn emits explicit init
  accessors on a generic class and a struct. Constructor backing-field assignment and
  getter calls return 42 in interpreter and native ARM64. This qualifies emitted
  accessor metadata and consumers, not a source-level setter invocation.
- An authored generic constructor calls its init accessor through an open-owner
  MemberRef. The accessor writes readonly backing storage using the existing associated
  init-accessor privilege. The program returns 42 in both engines and .NET directly
  from the same extended PE. CLR reflection reports the required IsExternalInit modifier.
- Exact snapshots and PropertyDefinition.IsInitOnly retain the contract.
- Optional modifier, wrong marker, non-Void result and a constructed MemberRef omitting
  the required modifier reject in both readers. General custom modifiers remain outside
  the profile. Only external AssemblyRef-scoped IsExternalInit markers are admitted.
- All 75 nominal metadata tests, 203 C# metadata groups and API fingerprints pass. The
  focused native test executes both Raven entries and the authored setter invocation.
- All 263 source-core files remain in the fresh project. This attempt stops at
  System.IO.StreamWriter.buffer array storage. First-error order varies; this does not
  imply complete record, generic constraint or class-library qualification.

The initial Raven probe assigning an init-only property from its constructor returned
RAV0200. Changing val to var or qualifying self did not change that result. The final
sample assigns its backing field and retains explicit accessors; no compiler behavior
was changed to bypass the existing source rule. Full record synthesis also remains
unqualified with the minimal CoreProbe reference, as recorded in the preceding audit.

Compiler source is 5cadb9164 on unified main, with a refreshed metadata DLL. Runtime
Contract/AsyncLibrary configuration is unchanged. The project, terminal logs and
fixture checksums are retained. Imported init setters, local marker definitions,
array storage, generic constraints and full-core/default-format qualification remain
open. Call sites remain ordinary calls: the accessor flag is not a runtime lifetime
state machine, matching the existing native property contract.

## Reproduction

Use repository .NET/Xcode SDK environments and fresh Raven output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-init-setters fresh/authored
dotnet target/cli-init-setters-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenInitSetters.dll samples/metadata-forwarding/init-setters/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking init_setters
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and use `neoclr --project <copy>` for the
full-core attempt. No sources were excluded or changed.
