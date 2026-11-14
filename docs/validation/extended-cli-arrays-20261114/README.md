# Extended CLI vector-array validation — 2026-11-14

This receipt qualifies standard SZARRAY persistence in the bounded extended profile.
No array-view or Object/ValueType hierarchy change is included. Raven unified main
compiler code is unchanged at `1258c2462`; companion documentation is `ce3f93499`.
The neoCLR implementation is the commit containing this receipt. Porting-branch
integration remains deferred. [Exact source and artifact hashes](provenance.json).

## Implemented and observed

- C# writer/reader preserve Int32 vectors, jagged vectors and arrays of named tuples.
  TypeSpec blobs use ordinary `1D 08` / recursive SZARRAY encoding. Repeated tokens
  share rows, and inline/token signatures retain identity. Unsupported ARRAY rank
  encoding, Void elements and truncated nesting fail.
- Interpreter checks execute vector and jagged supplier calls plus an actual
  Raven-produced vector forwarder. Mutation through the returned value changes the
  original array (result 42). Array TypeSpec handles preserve introspection identity,
  including the array-of-tuple signature.
- Native arm64 reference-arena execution passes the same three mutation cases.
  The host supplies arrays; this does not qualify array-construction/access CIL in
  the bounded writer or native execution of array-of-tuple payloads.
- Raven `int[]` source compiles with the existing direct `--extended-cli` option.
  [Jagged source](UnsupportedJagged.rvn) fails with NEOMETA001 and produces no output.
  This observed compiler callable-import gap is distinct from metadata/runtime
  jagged-array support. The tuple factory's existing element limits are unchanged.

## Reproduction and checks

Use the matching SDK (`DOTNET_ROOT=/Users/robert/.dotnet`, that directory first on
PATH). Native tests use XcodeDefault toolchain and MacOSX26.2 SDK. The compiler is
built from `Raven.Compiler.csproj -f net10.0 -p:UseRavenCoreReference=false` with
`NeoClrMetadataProject` pointing at this checkout's metadata project. See
[build log](cli-array-compiler.log).

| Command | Result |
| --- | --- |
| Metadata test driver `--extended-arrays tests/fixtures/cli-arrays` | [Passed](cli-array-api.log) |
| Metadata driver `--extended-typespecs /tmp/cli-array-regression` | Existing structural groups [passed](cli-array-regression.log) |
| Direct `rvnc neoclr --extended-cli --library` using the core/supplier/sample below | Exit 0, [no diagnostics](cli-array-raven.log) |
| Same command using UnsupportedJagged.rvn | Expected exit 1, [NEOMETA001](cli-array-jagged-gap.log), no output file |
| `cargo test --test cli_arrays --test cli_typespec --test raven_extended_cli` | Seven tests [passed](cli-array-runtime.log) |
| `cargo test -p neoclr-codegen --test linking extended_cli_array_forwarders` | One test, three execution cases [passed](cli-array-native.log) |
| `python3 scripts/build-api-docs.py --check` | [Passed](cli-array-api-snapshot.log) |

[Sample and exact argument pattern](../../../samples/metadata-forwarding/README.md#vector-arrays):
core `target/structural-value-20261114/staging-final/bundle/lib/System.Runtime.dll`,
supplier `tests/fixtures/cli-arrays/array-library.dll`, source
`samples/metadata-forwarding/ForwardArray.rvn`, output `ArrayConsumer.dll` in the
fixture directory. Compiler artifacts are in `target/cli-array-20261114/compiler`.
The negative probe used `target/cli-array-20261114/UnsupportedJagged.dll` as output.

Existing native defaults and .NET target evidence are reused: no Raven compiler
code, Runtime Contract setting or default output mapping changes in this slice.
General multidimensional shapes, custom modifiers and ordinary CLI array admission
remain gaps. Public host support is documented in the manual metadata reference;
no guest API signature or generated reference snapshot changes are required.
