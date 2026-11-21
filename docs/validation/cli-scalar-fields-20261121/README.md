# Scalar field storage — 2026-11-21

Mutable instance fields now admit the scalar kinds already supported in extended
signatures: Boolean, SByte, Byte, Int16, UInt16, Int32, UInt32, Single, Double and String.
Standard conv.u4 is admitted for I4 input. No new #Nex bit or source semantics.

## Validation

- 203/203 C# metadata contract groups pass. Focused authoring compares ordinary and
  extended images on .NET across reference/value owners, noncanonical Boolean bits,
  signed/unsigned integer truncation, conv.u4, Single rounding, signed zero and infinity.
  Separate functions return stored String text; snapshot field kinds remain exact.
  Mutated Void and unsupported UInt64 field signatures reject.
- 13 CLI loader and 45 extended nominal tests pass (58 total), including field matrix,
  malformed signatures and returned text for both C# and Raven artifacts.
- Native macOS ARM64 runs both saved ScalarMain functions, returning 42. The C# matrix
  explicitly loads/discards String fields; native execution does not separately compare
  their text contents. Interpreter and .NET reflection compare returned text.
- Existing Raven floating-branch native regression passes in both persistence formats.
- API reference/source fingerprint check passes. No unrelated website build.
- Actual 263-source System.Runtime retry now reaches System.String declaration admission.
  Full-core compilation, complete union support and format-default readiness remain open.

## Findings and correction

Native validation initially rejected a Double stack value stored into Single. The CLI
adapter previously tracked the unified floating category but emitted native Single
producers unchanged. It now promotes Single loads/literals/results to Double, and
rounds Single consumers using existing ConvertFloat32/ConvertFloat64 instructions.
Native Single storage and contracts remain unchanged. This also covers Single local,
argument and result boundaries; the existing floating-branch native regression checks
both persistence formats separately (floating-regression.log).

Raven uint casts exposed missing conv.u4 persistence; I4 conversion now uses the normal
opcode and native conversion. Wider/floating conv.u4 inputs remain unsupported.
Raven's checked constant expressions rejected overflowing casts in the first sample;
the final sample uses constructor arguments, preserving existing language behavior.

An attempted String reference branch was rejected by existing authoring validation.
The fixture was corrected to test supported non-null text storage. Nullable String
flows remain an explicit gap. Readonly/static fields, wider/native integer signatures
and generic payloads are not admitted by this slice. The value constructor fixture
explicitly initializes all fields, honoring the existing authoring contract.

## Provenance and reproduction

Base neoCLR bf9d77c75 and Raven 6d88c03cf. Compiler source is unchanged from the
548420ba5 source build; subsequent Raven commits were documentation-only. The copied
compiler uses the current rebuilt metadata DLL. Final XML remarks and Rust comments
are documentation-only. Saved compiler and fixture hashes are in SHA256SUMS.
Runtime tests supply the existing synthetic core; Raven compilation uses the earlier
native core reference. These are not complete source-core qualification.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenScalarFields.dll samples/metadata-forwarding/ScalarFields.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_scalar_fields_execute_natively
cargo test -p neoclr-codegen --test linking raven_floating_branches_execute_natively_in_both_formats
python3 scripts/build-api-docs.py --check
dotnet matching-compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use repository .NET/Xcode SDK settings and fresh output directories.
[Encoding](../../design/extended-cli-v1.md#scalar-fields-and-floating-stack-adaptation--2026-11-21).
