# CLI-authoritative reader validation — 2026-11-14

Host: macOS arm64. Independent writer/comparison: .NET SDK
11.0.100-rc.3.26522.148 targeting/running .NET 10.0.0. No Raven producer changes.
This qualifies the bounded [reader profile](../../cli-metadata-profile.md), not the
entire [migration](../../design/cli-authoritative-metadata.md).

## Checks

```sh
dotnet run --project tests/fixtures/cli-authoritative/generator -- tests/fixtures/cli-authoritative
cargo test --test cli_metadata --test metadata_container --test pe --test cil --test object_root_identity
cargo test -p neoclr-codegen --test linking ordinary_cli_tables_and_bodies_drive_native_selection
python3 scripts/build-api-docs.py --check
```

Cargo checks used `SDKROOT=/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX26.2.sdk`
and prepended `/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin`
to PATH for the installed native toolchain.

- [Independent emission/comparison](dotnet-comparison.log): the ordinary CLI image
  runs in .NET with result 42. The checked-in report records source offsets and
  runtime version; the generator uses System.Reflection.Metadata, not neoCLR codecs.
- [Runtime tests](runtime-tests.log): 46 passed (9 new CLI admission tests, 7 CIL,
  6 legacy containers, 4 PE framing and 20 existing Object-root/ValueType tests).
  The new CLI tests include the user-facing interpreter CLI, changed IL changing
  the result, void/no-result distinction, init-locals semantics, signature/stack/token
  errors, unsupported streams/tables, overlapping streams and every truncated prefix.
- [Native execution](native-test.log): 1 passed. The same PE image drives native
  inspection/selection and compilation; the macOS arm64 host links and executes
  result 42, with no unresolved native imports. Total focused tests: **47 passed**.
- [API snapshot](api-snapshot.log): existing reference assembly/source fingerprints
  pass. No guest type/member changes; expanded Rust input behavior is manually
  documented in runtime hosting. Website content reviewed; no unrelated site build.

## Boundaries and retained work

The reader imports global scalar methods only. It does not import ordinary nominal
TypeDefs, generic signatures, dependency references, structural extensions or the
runtime library cohort. The native runtime's existing Object/ValueType behavior is
unchanged; the ancestor suite is regression evidence, not proof of importing a full
CLI core library. Required neoCLR extension negotiation and producer migration are
subsequent slices. Existing #Neo authority remains for legacy library artifacts.

The previous uncommitted ValueType classifier is shelved in the named git stash
recorded in the development timeline. It is not part of this change and its failed
native fixture is not included in these passing results.
