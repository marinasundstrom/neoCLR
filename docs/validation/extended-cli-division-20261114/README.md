# Extended CLI signed division/remainder — 2026-11-14

Standard div/rem now persists existing Int32 division/remainder. No new table,
signature extension or #Nex bit; both readers reuse existing runtime instructions.
[.NET comparison and compatibility](../../design/extended-cli-v1.md#signed-int32-division-and-remainder-2026-11-14).

The same parameterized Raven source is compiled to extended CLI with the new
writer and native NEOX with the previous shifts compiler. Both use Raven's existing
host-primitive bootstrap (no explicit core reference). Fifteen cases cover quotient
truncation, all operand-sign combinations, dividend-signed remainder, minimum/1,
zero divisors and minimum/-1. Both formats produce identical results/faults in the
interpreter and native arm64: 30 executions per engine. Native checks assert ABI
status 1 for DivideByZero and 2 for ArithmeticOverflow, not merely process failure.

The existing neoCLR minimum-value remainder by -1 overflow fault remains intact.
This is not a promise of matching that edge on every CLR. Runtime semantics and
Raven syntax/binding/lowering are unchanged. Core-dependent consumers, unsigned,
wider/floating operands and comparison/control-flow output remain unqualified.

## Reproduce

Set DOTNET_ROOT=/Users/robert/.dotnet and prepend that directory to PATH.
Build Raven.Compiler.csproj with -f net10.0 -m:1 --disable-build-servers,
-p:UseRavenCoreReference=false -p:WarningLevel=0 and
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj,
outputting to target/cli-division-20261114/compiler.

```
dotnet target/cli-division-20261114/compiler/rvnc.dll neoclr \
  --extended-cli --library -o tests/fixtures/cli-division/Division.dll \
  samples/metadata-forwarding/Division.rvn
dotnet target/cli-shifts-20261114/compiler/rvnc.dll neoclr \
  --library -o tests/fixtures/cli-division/native/Division.dll \
  samples/metadata-forwarding/Division.rvn
cargo test --test cil --test cli_metadata --test cli_extended_division \
  --test cli_extended_arithmetic --test cli_extended_bitwise --test cli_extended_shifts
cargo test -p neoclr-codegen --test linking raven_division
python3 scripts/build-api-docs.py --check
```

Generate to fresh paths: rvnc refuses existing output files. Native validation
uses XcodeDefault's toolchain on PATH and MacOSX26.2 SDK via SDKROOT. No website
build was needed.

| Check | Result |
| --- | --- |
| Previous writer with same source | [Expected NEOMETA003 for divide](before.log) |
| Rebuilt compiler | [Build passed](build.log); both direct compilations exited 0 without diagnostics |
| Reader/decoder and affected regression tests | [34 tests passed](runtime.log), including 30 new Raven interpreter cases |
| Native arm64 | [30 Raven executions passed](native.log), including eight fault executions |
| Raven ExtendedCliChecks baseline | [Passed](probe-before.log) |
| Updated ExtendedCliChecks | [Passed](probe.log): comparison rejects atomically while native comparison emits |
| Targeted Raven whitespace formatting | [Completed](format.log), with workspace-load warning |
| API documentation snapshot | [Passed](api.log) |

Build NeoClrMetadataProbe.csproj with the same metadata-project override, then run
--extended-cli with the core at
target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll,
tests/fixtures/cli-authoritative/tuple-library.dll,
samples/metadata-forwarding/Forward.rvn, and a fresh output directory.
Old unsupported-op tests now use unsigned division rather than newly admitted div.
Malformed cases still reject wrong operand types, underflow and unsigned opcodes.
The ordinary scalar CLI reader also verifies signed results and zero-divisor faults.

[Source/artifact hashes and revisions](provenance.json). neoCLR changes are in the
commit containing this receipt. Unified main is used, without porting-branch work.
Runtime Contract settings, native defaults and ordinary .NET behavior are unchanged.
C# API signatures retain their shape; Rust Operation adds Divide/Remainder, requiring
exhaustive host-match updates. C# declaration reading remains byte-preserving,
without instruction execution or verification.
