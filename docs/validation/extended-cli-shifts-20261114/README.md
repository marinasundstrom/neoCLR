# Extended CLI signed shifts — 2026-11-14

Int32 left and signed-right shifts now persist as standard CIL shl/shr. Both
scalar and typed readers lower to existing runtime instructions; no runtime
shift behavior, table, signature tag or #Nex bit changes.
[.NET comparison and limits](../../design/extended-cli-v1.md#signed-int32-shifts-2026-11-14).

The same parameterized Raven source is compiled twice: extended CLI with the new
writer, and default native NEOX with the previous bitwise compiler bundle. Both
use the existing host-primitive bootstrap (no explicit core reference), keeping
this Int32-only test self-contained. Core-dependent consumers remain outside this
comparison. Fourteen cases cover normal shifts, negative sign extension, discarded high bits and counts
31, 32, 33, -1 and Int32.MinValue. Both images produce the same expected values in
both interpreter and native arm64: 28 executions per engine.

The final comparison harness uses each format's proper decoder and declared import
identity. NEOX has a generated physical module name; extended CLI carries the
assembly identity. Neither fixture is rewritten or normalized to hide that
persistence difference. Early native-core fixtures also retained their full core
dependency; final fixtures use the same primitive bootstrap for both formats.
Invalid-input tests reject Boolean values/counts, underflow, division and the still-unsupported unsigned-right-shift opcode.

## Reproduction

Set DOTNET_ROOT=/Users/robert/.dotnet and prepend that directory to PATH.
Build Raven.Compiler.csproj with -f net10.0 -m:1 --disable-build-servers,
-p:UseRavenCoreReference=false -p:WarningLevel=0, and
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj,
outputting to target/cli-shifts-20261114/compiler.

```
dotnet target/cli-shifts-20261114/compiler/rvnc.dll neoclr \
  --extended-cli --library \
  -o tests/fixtures/cli-shifts/Shifts.dll samples/metadata-forwarding/Shifts.rvn
dotnet target/cli-bitwise-20261114/compiler/rvnc.dll neoclr \
  --library \
  -o tests/fixtures/cli-shifts/native/Shifts.dll samples/metadata-forwarding/Shifts.rvn
cargo test --test cil --test cli_metadata --test cli_extended_shifts
cargo test -p neoclr-codegen --test linking raven_shifts
python3 scripts/build-api-docs.py --check
```

Generate into fresh paths; the direct compiler refuses existing output files.

Native validation uses XcodeDefault's toolchain on PATH and MacOSX26.2 SDK via
SDKROOT. No website build was needed.

| Check | Result |
| --- | --- |
| Previous writer, same Raven source with --extended-cli | [Expected NEOMETA003](before.log) |
| Rebuilt compiler | [Build passed](build.log); both direct source compilations exited 0 without diagnostics |
| Decoder | Ten tests passed in [initial run](runtime-before.log) |
| Initial comparison harness | Used the PE decoder/identity for core-dependent NEOX; [interpreter](runtime-before.log) and [native](native-before.log) exposed the harness error |
| Corrected reader tests | [2 extended + 12 ordinary CLI tests passed](runtime.log), including 28 Raven interpreter cases |
| Native arm64 | [28 Raven cases passed](native.log) |
| API snapshot | [Passed](api.log) |

Source/artifact hashes and Raven companion revision are in [provenance](provenance.json).
neoCLR changes are the commit containing this receipt. Work uses unified main,
without porting-branch integration. Raven binding, lowering, Runtime Contract
settings, default native output and the .NET target remain unchanged. C# API
signatures remain unchanged; public Rust Operation adds ShiftLeft/ShiftRight.
Unsigned shifts, wider values/counts and general bodies remain profile gaps.
