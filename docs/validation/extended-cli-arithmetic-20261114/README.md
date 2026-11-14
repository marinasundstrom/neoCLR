# Extended CLI Int32 arithmetic — 2026-11-14

Raven companion commit: `dbc693bd9`.

This slice maps existing Int32 graph operations to standard CIL add/sub/mul/neg,
without a new #Nex bit or type-system change. Ordinary scalar and extended typed
readers lower to existing wrapping runtime operations. Public Rust Operation gains
four variants; downstream exhaustive matches need updating. Existing C# APIs keep
their signatures. The declaration reader preserves bytes without validating the
instruction stack. [Contract and .NET comparison](../../design/extended-cli-v1.md#ordinary-int32-arithmetic-2026-11-14).

The actual Raven sample takes arguments, preventing constant folding. Addition,
subtraction, multiplication and negation each return 42 for ordinary inputs.
Boundary cases return MIN for MAX+1, MAX for MIN-1, -2 for MAX*2, and MIN for
negating MIN. All eight cases execute in interpreter and native arm64.
Tests reject wrong operand types, underflow, checked addition and division;
ordinary scalar CLI reading also executes all four operations and wrapping addition.

## Reproduction

Use DOTNET_ROOT=/Users/robert/.dotnet and that directory first on PATH.
Build Raven.Compiler.csproj with net10.0, -m:1, --disable-build-servers,
-p:UseRavenCoreReference=false, -p:WarningLevel=0 and
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj.
Output: target/cli-arithmetic-20261114/compiler.

```
dotnet target/cli-arithmetic-20261114/compiler/rvnc.dll neoclr \
  --extended-cli --library \
  --native-core-reference target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll \
  -o tests/fixtures/cli-arithmetic/Arithmetic.dll \
  samples/metadata-forwarding/Arithmetic.rvn
cargo test --test cil --test cli_metadata --test cli_extended_arithmetic
cargo test -p neoclr-codegen --test linking raven_int32_arithmetic
python3 scripts/build-api-docs.py --check
```

Native validation selects XcodeDefault's toolchain and MacOSX26.2 SDK using PATH
and SDKROOT. No website build is needed for this focused persistence change.

| Check | Result |
| --- | --- |
| Previous locals compiler with identical source | NEOMETA003 for add, [negative control](before.log) |
| Rebuilt direct Raven compiler | [Build passed](build.log); direct compilation exited 0 without diagnostics |
| Decoder, ordinary scalar reader, Raven extended interpreter | 20 tests [passed](runtime.log), including eight Raven execution cases |
| Native arm64 | Eight cases [passed](native.log) |
| Raven ExtendedCliChecks before change | [Passed](probe-before.log) |
| Updated ExtendedCliChecks | [Passed](probe.log): tuple forwarding, native defaults, atomic division rejection |
| Targeted Raven whitespace formatting | [Completed](format.log); workspace-load warning, no unrelated edits |
| API documentation snapshot | [Passed](api.log) |

Build NeoClrMetadataProbe.csproj with the same metadata project selection and run
with --extended-cli, the native core path above,
tests/fixtures/cli-authoritative/tuple-library.dll,
samples/metadata-forwarding/Forward.rvn, and an output directory.
Raven's negative body changed from addition to division because addition is now
supported; native division still emits successfully.

No Raven binding, inference, Runtime Contract settings, .NET default behavior or
native output selection changes. Division, checked arithmetic, other operand
types, branches and general application bodies remain unqualified. Work is on
unified main, without porting-branch integration. Source and artifact revisions are
recorded in [provenance](provenance.json); neoCLR implementation is the commit
containing this receipt.
