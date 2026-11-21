# Narrow integer persistence — 2026-11-21

I1/U1/I2/U2 signatures and conv.i1/u1/i2/u2/i4 now use standard CLI encoding and
existing neoCLR conversion operations. Precise narrow storage loads into I4; signed
values sign-extend and unsigned values zero-extend. No new extension or runtime
representation is introduced. Conversion admission here requires I4 inputs.

## Validation

- 203/203 C# metadata groups pass. The final focused fixture additionally checks
  direct argument-boundary truncation. Fifteen inputs per type cover signed limits,
  zero, high bits and overflow truncation for all four narrow types. Ordinary and
  extended images execute under .NET and return 42 for explicit conversion followed
  by typed call/result, direct typed argument loads and narrow local-store/reload.
- 23 CIL decoder and 13 CLI loader tests pass. The final 22 extended nominal tests
  pass, including exact typed host argument/result values, the C# matrix, Raven
  arithmetic/narrowing, and rejection of floating/String inputs to the currently
  I4-only conversion profile. A helper that assumed a core AssemblyRef was corrected
  for the all-scalar Raven image; it still supplies an explicit test core.
- One native macOS ARM64 test runs both final C# and Raven fixtures, each returning
  42. The C# fixture contains 180 boundary comparisons; the Raven sample checks four
  high-bit conversions plus arithmetic followed by narrowing. No primitive provider
  instance method or source-built full-core execution is claimed.
- Raven emits the sample without diagnostics. The earlier audit ScalarProbe.rvn now
  also emits extended CLI. Initial out-of-range constant casts in the test sample
  correctly failed Raven's existing constant-overflow diagnostics; runtime-parameter
  helpers exercise the intended conversion instructions without changing that rule.
- API reference/source fingerprint check passes. XML/manual API docs, roadmap, sample
  guide, website feature content and both integration docs updated. No website build.

Full System.Runtime still stops at native System.SByte declaration admission, whose
writer guard is unchanged. The saved full-core failure from cli-properties-20261121
is reused instead of rerunning an unchanged failing declaration gate. Required primitive
storage/owner-reference bindings, local core ancestry, wider scalars and generic/body
coverage remain. This slice adds no narrow fields, checked conversions or broader
finally-region composition. The ordinary decoder recognizes the conversion instructions;
ordinary image signature admission is not expanded to all primitive forms.

## Reproduction and provenance

Base neoCLR 06dc0e867; Raven main 93ea234bb. Reuse the previously built compiler
(source unchanged by the subsequent documentation-only commits), replacing its metadata
DLL with this slice's build. The source-built 2026-11-14 System.Runtime is the compiler
reference. Runtime tests use the explicit synthetic core, including for the all-scalar
Raven image with no assembly references. This is not direct native/extended linking.
The compiler metadata DLL includes conv.i4, added after Raven exposed that prerequisite;
final XML comments do not alter emission. C# full-suite evidence precedes the extra
argument-boundary cases; final focused authoring, interpreter and native checks include them.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/narrow-authoring
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenNarrowIntegers.dll samples/metadata-forwarding/NarrowIntegers.rvn
cargo test --test cil --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_narrow_integers_execute_natively
python3 scripts/build-api-docs.py --check
```

Use the repository .NET and Xcode SDK/toolchain environment. Source comparisons and
primary references are in ../../design/extended-cli-v1.md#narrow-integer-signatures-and-conversions-2026-11-21.
