# Floating-to-integer conversion persistence — 2026-11-21

CLI F-stack operands now reach the interpreter's existing unchecked integer conversion
contract. Native scalar/value lowering preserves the same behavior: truncation toward
zero, saturation at destination bounds, NaN to zero. Integer-source behavior is unchanged.
No metadata extension or Raven source-language change.

Validation:
- 96 authored cases cover Single and Double to all ten integer destination opcodes,
  including narrow signed/unsigned, 32/64-bit and native width, fractional inputs,
  NaN, signed zero and infinities. Main checks the actual result of every conversion.
- 72 cases compare directly with the installed .NET 10 runtime. Small-integer overflow
  and NaN use neoCLR's existing policy rather than claiming .NET 10 equivalence there.
- The complete authored fixture and Raven parameter-based explicit casts return 42 in
  both engines. The Raven sample also exercises out-of-range byte saturation.
- Separate scalar-profile tests execute Single->Int32 and Double->UInt64->Int32 through
  the existing native-imports-enabled scalar profile; no foreign function is required.
- 107 nominal interpreter tests, 203 C# contract groups, two native profile tests
  (four entry executions) and API snapshot validation pass.
- Raven unified main source baseline remains 8b49fc998. No source compiler changes,
  Runtime Contract settings, type-system changes or target-specific casts.

References:
- [CLI conv.i4](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.conv_i4)
- [.NET 9 saturation](https://learn.microsoft.com/en-us/dotnet/core/compatibility/jit/9.0/fp-to-integer)
- [.NET 11 small-integer saturation](https://learn.microsoft.com/en-us/dotnet/core/compatibility/jit/11/fp-to-small-integer)

The interpreter's existing policy matches the documented modern .NET saturation rules.
The change does not redefine checked conversion faults. Native math service bindings
remain a separate gap. Reuse the prior full-core evidence in cli-internal-calls-20261121:
call.generic is still rejected by the unchanged writer. Full-library emission and
switching the default format remain incomplete; repeating that build adds no coverage.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-floating-conversions fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenFloatingConversions.dll samples/metadata-forwarding/floating-conversions/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_floating_integer
cargo test -p neoclr-codegen --test native_imports scalar_floating_integer
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```
