# External core Object signatures — 2026-11-21

Baseline neoCLR a4bf541f4 / Raven dadb68dcc. Compiler build 548420ba5, with
matching metadata DLL copied into an isolated compiler directory; no compiler
source or Runtime Contract settings changed. The earlier native core reference
is used, not a complete source-core build. Runtime tests use a synthetic selected core.

## Results

- Focused C# nominal authoring suite passes, including exact OBJECT signature bytes,
  facade parameter/return identity, and actual object/null round-tripping on .NET.
- Raven sample compiles; ObjectMain returns 42 in the interpreter and native macOS
  ARM64. The sample passes a Cell through Object arguments and an Object return.
- All 49 extended nominal runtime tests pass, retaining prior ancestry/cast coverage.
- API fingerprint check passes. No website build was needed.
- Reduced Choice now advances past System.Object signature emission and fails at
  reference.test (isinst). This is evidence of the next gap, not union qualification.
- Full-core generic TaskRunWork<T> admission is unchanged; prior evidence is reused.

The first interpreter attempt exposed pre-link classification of external Object:
its definition is not loaded yet. Persistence validation now preserves the scoped
reference while admitting its reference stack category; normal linking and explicit
host Object-root selection still validate the actual declaration. It does not adopt
a host assembly by name. Source-owned Object short-form signatures and general
external nominal signatures remain gaps.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenObject.dll samples/metadata-forwarding/object-signature/Object.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_core_object_executes_natively
python3 scripts/build-api-docs.py --check
```

Use repository .NET/Xcode SDK environment settings. SHA256SUMS records the saved
fixture and copied compiler used for Raven qualification. Final XML comments and
diagnostic wording do not change emitted code.
