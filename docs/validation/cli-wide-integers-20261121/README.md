# Wide integer extended CLI persistence — 2026-11-21

Int64/UInt64 now use standard CLI I8/U8 signatures and I8 evaluation-stack behavior.
The importer maps these operations to existing runtime instructions. No engine or
Raven semantic redesign is involved. See the wide-integer section of
[the format contract](../../design/extended-cli-v1.md).

## Evidence

- Raven sample `samples/metadata-forwarding/wide-integers/Consumer.rvn`: six entries
  return 42 in interpreter and native ARM64. Covers signed class fields, unsigned
  struct fields with the top bit set, locals/arguments/results, signed/unsigned
  arithmetic and comparison, I4-count shifts and I8-to-I4 truncation.
- Three authored entries return 42 in both engines and on .NET using the exact
  extended PE: signed I4 sign extension, unsigned I4 zero extension and unsigned
  I8 right shift. The C# reader/writer retains the exact image.
- Int64/UInt64 primitive bindings retain Runtime storage in both readers. Runtime
  admission rejects patched mixed-width comparisons and noninteger shift counts.
  The shared decoder checks all eight ldc.i8 operand bytes and new opcode mappings.
- All 71 nominal tests before the additional negative/binding test pass; the focused
  two wide tests then pass. The native test executes all nine entries. All 203 C# contract
  groups and API fingerprints pass; logs are retained. The old scalar test's rejection
  of UInt64 was obsolete; it now rejects still-unsupported native-int storage instead.
- All 263 class-library source files are included in the fresh full-core attempt.
  Emission passes Instant.StoredTicks and stops at HashSet<T>.comparer field storage.
  No source exclusions or edits. This is progress through a writer gate, not full
  library or runtime qualification.

Raven compiler source is 5cadb9164 on unified main, with a refreshed metadata DLL.
Runtime Contract/AsyncLibrary settings are retained in full-core.rvnproj. The sample
uses runtime conversions for unsigned high bits; unsupported UL literal syntax and
checked constant conversions are not introduced as source-language changes.

## Reproduction

Use fresh Raven output paths and the repository .NET/Xcode environment:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-wide-integers fresh/authored
dotnet target/cli-wide-integers-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenWideIntegers.dll samples/metadata-forwarding/wide-integers/Consumer.rvn
cargo test --test cli_nominal_extended wide_integer
cargo test -p neoclr-codegen --test linking wide_integer_cli
cargo test --lib cil::wide_integer_tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy the retained project to a fresh directory and use `neoclr --project <copy>` for
full core. Native-sized integers, float/integer conversions, wide Constant-table
fields, imported generic owners and complete-library/default-format qualification
remain open. No website build is needed for this focused persistence slice.
