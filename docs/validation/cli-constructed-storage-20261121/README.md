# Constructed generic field storage — 2026-11-21

The writer/runtime field whitelist now admits existing local constructed generic
signatures. No new encoding is needed: FIELD followed by GENERICINST retains the
nominal definition and formal arguments. The C# reader already supported this form.
See [the format contract](../../design/extended-cli-v1.md).

## Validation

- Raven Consumer.rvn in samples/metadata-forwarding/constructed-storage initializes,
  reads and replaces Box<T>/Cell<T> fields through Holder<T>, and closes an owner over
  another Box<int>. Four entries return 42 directly from extended CLI in interpreter
  and native ARM64. No compiler/source semantic changes or special codegen were needed.
- An authored Holder<T>.Stored: Box<T> consumer returns 42 in both engines and on .NET
  from the same PE. Snapshot bytes and the public ReferencedGenericInstance facade
  retain the formal field argument.
- Wrong VAR scope, generic arity and class/value category mutations reject in both
  C# reading and runtime admission. The focused interpreter test includes all three.
- All 203 C# contract groups and the API snapshot check pass. The native focused test
  executes all five entries. Unaffected broad suites were not rerun.
- Full core includes all 263 files with unchanged Runtime Contracts/AsyncLibrary
  settings. It advances beyond HashSet<T>.comparer and stops at readonly
  System.Range.start, flags 0x21. This is writer progress, not full-core execution.

Raven compiler source remains 5cadb9164 on unified main; later commits are docs only.
The fresh compiler bundle uses the matching metadata DLL. sha256.txt identifies fixture
images. Full-core project and terminal logs are retained. Readonly fields, imported
generic definitions and full-core/default-format qualification remain open.

## Reproduction

Use the repository .NET and Xcode SDK environment, with fresh Raven output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constructed-storage fresh/authored
dotnet target/cli-constructed-storage-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenConstructedStorage.dll samples/metadata-forwarding/constructed-storage/Consumer.rvn
cargo test --test cli_nominal_extended constructed_generic_field_storage
cargo test -p neoclr-codegen --test linking constructed_generic_field_storage
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and invoke the same compiler with
`neoclr --project <copy>`. No class-library sources were changed or excluded.
