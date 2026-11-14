# Raven extended-CLI forwarding validation — 2026-11-14

Companion Raven main commit: `1258c2462`. neoCLR changes are in the commit
containing this receipt. No porting-branch integration was performed.
[Artifact and source hashes](provenance.json) identify the exact inputs and outputs.
The compiler artifacts were built during this slice, before the final diagnostic
wording refinement for unsupported logical-module manifests; the final probe was
rebuilt with that refinement. Supported output behavior is unchanged.

## Qualified behavior

Actual Raven direct-driver outputs from the [sample sources](../../../samples/metadata-forwarding/README.md)
forward nested structural tuples and both Int32/Boolean union alternatives into
namespaced dependency functions. Ordinary Param rows preserve `value`. Runtime
hosts construct inputs and inspect outputs: tuple result 84; each union result 42.
All three execute in the interpreter and native arm64 engine. This qualifies
forwarding libraries, not general executable Raven applications.

The explicit `--extended-cli` / `NeoClrEmitOptions.OutputFormat` selection changes
persistence only. Native output remains the default. Compiler checks confirm both
legacy backend transport selections choose extended PE when explicitly requested,
and unsupported bodies or logical-module manifests fail without output. The
native arithmetic control still emits successfully. `.rvnproj` output selection,
logical-module manifests, general bodies/tuple construction, and richer parameter
metadata remain gaps. No language/type-system redesign is included.

## Focused checks

All checks below passed. The .NET commands use the matching SDK via
`DOTNET_ROOT=/Users/robert/.dotnet` and that directory first on `PATH`. Native
checks use the XcodeDefault toolchain and MacOSX26.2 SDK.

| Check | Result / evidence |
| --- | --- |
| Metadata test driver `--extended-parameters tests/fixtures/cli-authoritative` | Sparse names, ownership and malformed rows: [pass](extended-param-api.log) |
| Metadata driver `--extended-typespecs /tmp/raven-cli-metadata-regression` | Existing tuple, union, intersection and TypeSpec groups: [pass](raven-cli-metadata-regression.log) |
| `cargo test --test cli_parameters --test cli_nominal --test cli_metadata` | 17 tests: [pass](extended-param-runtime.log) |
| `cargo test --test raven_extended_cli --test cli_parameters --test cli_extended --test cli_union --test cli_intersection --test cli_typespec` | 18 tests (includes the same two Param tests): [pass](raven-cli-runtime.log) |
| `cargo test -p neoclr-codegen --test linking raven_extended_cli_forwarders` | One test, three execution cases: [pass](raven-cli-native.log) |
| Raven `NeoClrProfileTests` filter | 21 profile tests: [pass](raven-cli-target-check.log) |
| Raven metadata probe `--extended-cli <core> <tuple-library> <Forward.rvn> <output>` | Explicit output/defaults/atomic rejection: [pass](raven-forward-probe-final.log) |
| `python3 scripts/build-api-docs.py --check` | [pass](raven-cli-api-snapshot.log) |

Final rerun after regenerating the Param fixture and formatting the reader:
`cargo test --test cli_parameters --test raven_extended_cli`, three tests
[passed](raven-cli-final-runtime.log).

Compiler build: [log](raven-cli-build.log), using `Raven.Compiler.csproj -f net10.0`,
`UseRavenCoreReference=false`, and `NeoClrMetadataProject` pointing to this checkout.
The direct-driver commands in the sample README exited zero and produced the
checked-in DLLs (no diagnostic output). The probe also rebuilds against that
metadata project. Public host API changes are documented in the manual metadata
reference and Raven's compiler documentation; guest API fingerprints are unchanged.
