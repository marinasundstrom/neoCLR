# Explicit extended CLI logical modules — 2026-11-14

Raven companion commit `088685587` updates the probe and documentation; compiler
implementation is unchanged. neoCLR changes are in the commit containing this
receipt. [Inputs/artifact hashes](provenance.json). Work uses unified main and leaves
the porting branch untouched.

## Mapping and scope

Required #Nex bit 0x10 introduces a bounded list of #Strings indexes for explicit
logical modules. Ordinary Module/TypeDef/MethodDef/MemberRef layouts stay unchanged;
there is still one physical CLI Module row. Names and empty declarations reuse the
existing DefineModule/GetModules API and native runtime manifest. No parent logical
names, synthetic types or new identity/visibility semantics are introduced. The
[design comparison and layout](../../design/extended-cli-v1.md#explicit-logical-module-manifests-2026-11-14)
explain the distinction from .NET physical modules and why a required extension is
used. Older readers reject the new bit. Earlier images without it retain namespace
projection behavior.

## Evidence

The actual Raven [source](../../../samples/metadata-forwarding/ForwardModule.rvn)
contains `Example.App.Forward` and an empty `Example.Empty`. Its driver-produced
TupleConsumer.dll imports the existing nested-tuple supplier. The interpreter and
native arm64 host both return 84. Runtime decoding retains both logical names and
does not synthesize `Example`. C# checks additionally preserve an explicit global
module, canonical module identity, empty-module membership, snapshot bytes and the
IsProjection distinction. Invalid/missing/oversized manifests, duplicate names,
invalid string indexes, absent owner names and unknown feature bits are rejected.

| Check | Result |
| --- | --- |
| Prior Raven extended-output probe using previous copied artifacts | [Passed](cli-modules-raven-before.log), including its then-expected module rejection |
| Metadata test driver `--extended-modules tests/fixtures/cli-modules` | [Passed](cli-modules-api.log) |
| Metadata driver `--extended-typespecs /tmp/cli-modules-regression` | Existing structural declaration groups [passed](cli-modules-regression.log) |
| Direct rvnc `--extended-cli --library` with ForwardModule.rvn | Exit 0, [no diagnostics](cli-modules-raven.log) |
| Updated Raven `--extended-cli` probe | [Passed](cli-modules-probe.log); now checks explicit-module preservation, retaining other profile/default checks |
| `cargo test --test cli_extended_modules --test cli_extended --test cli_arrays` | 11 tests [passed](cli-modules-runtime.log) |
| `cargo test -p neoclr-codegen --test linking raven_explicit_module` | One native test [passed](cli-modules-native.log), result 84 |
| Raven touched-file formatting | [Passed](cli-modules-format.log) |
| `python3 scripts/build-api-docs.py --check` | [Passed](cli-modules-api-snapshot.log) |

## Reproduction

Use the matching SDK via `DOTNET_ROOT=/Users/robert/.dotnet` and its directory first
on PATH. [Compiler build](cli-modules-compiler.log) selects `Raven.Compiler.csproj
-f net10.0 -m:1 --disable-build-servers -p:UseRavenCoreReference=false` and
`NeoClrMetadataProject` pointing at this checkout. [Probe build](cli-modules-probe-build.log)
uses the same metadata reference. The compiler output is in
`target/cli-modules-20261114/compiler`.

The direct driver selects the native core at
`target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll`,
`--reference tests/fixtures/cli-authoritative/tuple-library.dll`,
`-o tests/fixtures/cli-modules/TupleConsumer.dll`, and
`samples/metadata-forwarding/ForwardModule.rvn`. The probe uses the earlier global
Forward.rvn and cli-typespec tuple supplier as before. Native checks use the
XcodeDefault toolchain and MacOSX26.2 SDK.

No Raven syntax, binder, Runtime Contract, default output or .NET target changes.
No array/value/object hierarchy changes. General bodies, constants, populated
classes, project-format selection and full source-library output remain outside
this slice. This qualifies forwarding libraries, not general applications.
