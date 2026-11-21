# Reference isinst — 2026-11-21

Baseline neoCLR 8ac8c8364 / Raven 6061d809b. Compiler source build 548420ba5 with
matching metadata DLL; no Raven compiler source or Runtime Contract setting changes.
Raven uses the earlier native core reference; runtime tests supply a synthetic core.
This does not establish full class-library compilation.

## Evidence

- Focused C# nominal authoring passes. Ordinary and extended .NET images preserve
  matching class/String reference identity and return null for mismatch and null input.
  Extended snapshot read/write is byte-identical.
- 25 CIL decoder tests and 50 extended nominal runtime tests pass. Decoder checks
  include complete/non-nil TypeDef/TypeRef/TypeSpec operands and invalid/truncated tokens.
- Raven TypeTestMain combines class/String matches/misses and returns 42 in the
  interpreter and native macOS ARM64 engine. Final saved fixture includes String tests.
- API reference fingerprint check passes; no website build.
- Reduced Choice advances to imported System.String.Replace instance ownership.
  The initial diagnostic was too broad to identify the test target. A provisional
  value-type explanation was corrected: the failing isinst targeted String.
- A nullable Raven probe exposed unsupported nullable method metadata. It is not
  part of the committed sample; null identity behavior is covered by the C#/.NET test.
- Full-core generic TaskRunWork<T> admission remains open; prior evidence is reused.

No engine representation changes are needed: existing IsInstance receives the
resolved reference type and returns a compatible view or null. String uses existing
UTF-8 intrinsic storage. Boxed-value and structural targets are still rejected by
this persistence profile, not removed from the runtime's broader native contract.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenTypeTest.dll samples/metadata-forwarding/type-test/TypeTest.rvn
cargo test --test cil --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_reference_type_tests_execute_natively
python3 scripts/build-api-docs.py --check
```

Create output parent directories first; use repository .NET/Xcode SDK environment
settings. Hashes record the compiler and saved fixture used for execution. Final
XML/comments and diagnostic wording do not change emission or execution.
