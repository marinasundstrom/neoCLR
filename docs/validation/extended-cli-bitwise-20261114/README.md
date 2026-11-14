# Extended CLI bitwise bodies — 2026-11-14

Standard CIL and/or/xor/not persists Int32 bitwise operations; matching Boolean
and/or/xor keeps Boolean result types. Runtime lowering validates operands and
stack effects. The C# declaration reader continues to preserve bytes without
verifying bodies. No table/signature extension, #Nex bit or Raven semantic change.
[.NET comparison and contract](../../design/extended-cli-v1.md#bitwise-bodies-2026-11-14).

Ten parameterized Raven Int32 cases cover masks, complement, zero, all-one bits
and sign bits. Twelve Boolean cases cover all three complete truth tables.
All 22 execute in interpreter and native arm64. Qualification exposed and fixed
native value-profile rejection of matching Boolean operands; existing native
lowering needed no change. Mixed types and Boolean complement still reject.

## Reproduce

Set DOTNET_ROOT=/Users/robert/.dotnet and prepend that directory to PATH.
Build Raven.Compiler.csproj with -f net10.0 -m:1 --disable-build-servers,
-p:UseRavenCoreReference=false -p:WarningLevel=0, and
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj,
outputting to target/cli-bitwise-20261114/compiler. Use the native core and source:

```
dotnet target/cli-bitwise-20261114/compiler/rvnc.dll neoclr \
  --extended-cli --library \
  --native-core-reference target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll \
  -o tests/fixtures/cli-bitwise/Bitwise.dll \
  samples/metadata-forwarding/Bitwise.rvn
cargo test --test cil --test cli_metadata --test cli_extended_bitwise --test cli_extended_arithmetic
cargo test -p neoclr-codegen --test linking raven_bitwise
python3 scripts/build-api-docs.py --check
```

Native builds use MacOSX26.2 SDK via SDKROOT. No website build was needed.

| Check | Result |
| --- | --- |
| Previous arithmetic writer with Int32 sample | [Expected NEOMETA003 for and](before.log) |
| Rebuilt compiler / direct compilation | [Build passed](build.log), compilation exited 0 without diagnostics |
| Decoder + existing arithmetic | 9 + 2 tests passed in [initial run](runtime.log) |
| Initial bitwise malformed-image test | Incorrectly assumed unique AND body; corrected to mutate both Int32 and Boolean bodies |
| Final bitwise + ordinary CLI reader | [4 + 11 tests passed](runtime-final.log), including 22 Raven cases |
| Initial native run | [Exposed Boolean admission gap](native-before-fix.log) after ten Int32 cases passed |
| Native after admission fix | [All 22 Raven cases passed](native.log) |
| Native mixed types / Boolean complement | [Rejected](native-rejection.log) |
| API snapshot | [Passed](api.log) |

The checked-in DLL is direct Raven output, not a handcrafted consumer. Tests mutate
copies for invalid input checks; the ordinary CLI fixture also exercises all four
new operations. [Source/artifact hashes and revisions](provenance.json).
Raven companion commit is recorded there; neoCLR changes are in this receipt's
commit. Unified main is used without a porting-branch merge.

Raven syntax, binding, inference, eager Boolean semantics, Runtime Contract settings,
ordinary .NET semantics and native default output are unchanged. Shifts, wider
integers, enum operators and general application output remain profile gaps.
Older readers reject new instructions; Rust Operation enum exhaustive matches
must admit its four new variants. Existing C# API signatures are unchanged.
