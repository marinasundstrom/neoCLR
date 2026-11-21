# String signatures and #US literals — 2026-11-21

This prerequisite for source-owned Object.ToString ports existing String semantics
through ordinary CLI STRING (0x0E) signatures and ldstr (0x72), with standard #US
storage. The C# writer uses MetadataBuilder.GetOrAddUserString. The execution reader
validates UTF-16LE entries and converts to the existing valid UTF-8 String value.
No new instruction or feature bit is assigned; source root admission is still pending.

## Validation

- 203/203 C# metadata contract groups pass, including ordinary and extended .NET
  execution comparisons for text, Echo(String), local storage and empty values.
  The extended metadata snapshot preserves the String result signature.
- 13 loader + 15 nominal Rust integration tests pass. C# and Raven images preserve
  exact `Neo ☃😀` plus NUL, empty text, and supplementary text through typed arguments,
  locals and results. A cross-assembly consumer returns the correct UTF-8 byte count.
- One dedicated heap unit test covers the 65,536-byte literal boundary, multibyte
  overflow, high/low/unpaired surrogates, invalid tokens, missing/truncated data,
  invalid heap framing, length parity and terminal flags. Image-level mutations
  exercise the execution-reader path before invocation.
- One native test runs both C# and Raven exported String-returning methods through
  a cross-assembly consumer. Each returns 12 via the existing StringByteCount binding,
  including the embedded NUL. Native binding is explicitly selected with
  --bind-utf8-text. Exact content assertions are in the interpreter tests; the native
  check asserts the byte length and functioning String argument/result ABI.
- Raven compiler main 5049260be builds and emits the sample without diagnostics
  using the matching metadata DLL. No compiler source or Runtime Contract changes.
- API reference/source fingerprint check passes. Website content reviewed/updated;
  no unrelated website build is run.

The source-built native core models a class's Object base explicitly. This exposed
an existing writer gap: only implicit Object bases and explicit Attribute bases were
admitted. The writer now accepts explicit fieldless selected-core Object bases too,
including the real parameterless constructor call. The Raven sample exercises that
reader/writer path; it is not a new inheritance rule or an inferred runtime root.

## Representation and limits

The #US format remains UTF-16LE as specified by CLI, unlike the runtime's UTF-8 value.
Malformed UTF-16 cannot represent a neoCLR String and rejects without replacement,
matching existing IL authoring behavior. Per-literal UTF-8 size is at most 65,536 bytes;
all expanded literal occurrences together are capped at 4 MiB per module. This is
bounded development admission. Existing String boxing/identity behavior is unchanged;
this slice does not claim new CLR reference/null/interning equivalence. String fields
and general methods are still separate migration gaps.

The source-built System.Runtime from the 2026-11-14 bundle is a compiler reference.
Execution still uses the explicit synthetic core in tests/support and the native
consumer's registered StringByteCount service. This does not establish full-core
execution or direct linking to the legacy native reference artifact.

The previous full-core failure at source-owned System.Object remains authoritative:
see ../cli-local-attributes-20261121/full-core.log. This slice leaves the root admission
guard in place and only supplies its String prerequisite; an unchanged failing full
project was not rerun. Root declaration, actual members/body dependencies, full class
library/consumer qualification and default-format cleanup remain required.

C# fixture emission precedes the explicit-Object-base admission fix; its implicit base
path is unaffected. The full metadata suite includes that fix. Raven fixture emission
uses the recorded compiler/API pair with the fix. The final XML remarks do not alter
emission. Saved artifacts are those used by the interpreter and native checks.

## Reproduction

Use the repository .NET and Xcode SDK/toolchain environments and fresh output paths.
Build Raven.Compiler with UseRavenCoreReference=false and NeoClrMetadataProject pointing
at this repository's matching metadata project; refresh its metadata DLL after edits.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/string-authoring
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference source-built-core.dll -o fresh/Strings.dll samples/metadata-forwarding/Strings.rvn
cargo test --lib user_string_tests
cargo test --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_strings_execute_natively
python3 scripts/build-api-docs.py --check
```

Primary CLI references and the existing UTF-8 difference are documented in
../../design/extended-cli-v1.md#string-signatures-and-literals-2026-11-21.
