# Extended CLI comparisons — 2026-11-14

Standard ceq/clt/cgt now persists Int32 equality/signed ordering and Boolean
equality. The typed loader keeps neoCLR Boolean results; ordinary scalar CLI
loading produces Int32 0/1 via an internal branch selection. No public conversion
rule, table, signature extension or #Nex bit changes.
[.NET comparison and limits](../../design/extended-cli-v1.md#bounded-comparisons-2026-11-14).

Fourteen parameterized Raven cases cover equality, signed boundaries, strict
ordering, all Boolean equality combinations and a Boolean local. Native NEOX from
the previous compiler and extended CLI from the new writer agree in both engines:
28 Raven executions per engine. Six ordinary scalar CLI cases additionally retain
another value beneath the comparison and add the 0/1 result to it. These execute
in both engines, verifying the internal adaptation and its branch targets.

Mixed types, Boolean ordering, stack underflow and unsigned/unordered opcodes reject.
Typed nominal/extended loading still does not normalize arbitrary CLI Int32 uses
of Boolean comparison results. Boolean literals, logical negation, <=/>=/!=,
wider/floating/reference comparisons and input branches remain profile gaps.
The implementation does not change Raven binding/lowering or runtime value types.

## Reproduction

Use DOTNET_ROOT=/Users/robert/.dotnet and prepend that directory to PATH. Build
Raven.Compiler.csproj with -f net10.0 -m:1 --disable-build-servers,
-p:UseRavenCoreReference=false -p:WarningLevel=0 and
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj,
outputting to target/cli-comparisons-20261114/compiler.

```
dotnet target/cli-comparisons-20261114/compiler/rvnc.dll neoclr \
  --extended-cli --library -o tests/fixtures/cli-comparisons/Comparisons.dll \
  samples/metadata-forwarding/Comparisons.rvn
dotnet target/cli-division-20261114/compiler/rvnc.dll neoclr \
  --library -o tests/fixtures/cli-comparisons/native/Comparisons.dll \
  samples/metadata-forwarding/Comparisons.rvn
cargo test --test cil --test cli_metadata --test cli_extended_comparisons
cargo test -p neoclr-codegen --test linking raven_comparisons
python3 scripts/build-api-docs.py --check
```

Both artifacts use the existing host-primitive bootstrap, without an explicit core
reference. Generate into fresh paths; rvnc refuses existing output. Native checks
use XcodeDefault's toolchain on PATH and MacOSX26.2 SDK via SDKROOT. No website build
was needed. No porting-branch integration or core-dependent consumer qualification.

| Check | Result |
| --- | --- |
| Previous extended writer, same source | [Expected NEOMETA003 for equal](before.log) |
| Rebuilt compiler | [Build passed](build.log); direct compilations exited 0 without diagnostics |
| Decoder, ordinary CLI and comparison tests | [28 tests passed](runtime.log), including 34 comparison executions |
| Native arm64 | [34 executions passed](native.log) |
| Raven probe baseline | [Passed](probe-before.log) |
| Updated Raven probe | [Passed](probe.log): Boolean negation rejects atomically; native negation emits |
| Targeted Raven whitespace formatting | [Completed](format.log), with workspace-load warning |
| API snapshot | [Passed](api.log) |

Build NeoClrMetadataProbe.csproj with the same metadata-project override. Run
--extended-cli with core
target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll,
tests/fixtures/cli-authoritative/tuple-library.dll,
samples/metadata-forwarding/Forward.rvn, and a fresh output directory.

[Revisions and source/artifact hashes](provenance.json). neoCLR implementation is
the commit containing this receipt. Runtime Contract settings, native default
output and ordinary .NET behavior remain unchanged. Existing C# signatures remain
intact; Rust Operation gains Equal/Less/Greater for exhaustive host matches.
Declaration reading preserves original bytes without instruction verification.
