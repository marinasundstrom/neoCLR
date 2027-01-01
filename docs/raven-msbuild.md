# Minimal MSBuild support for neoCLR

Available in Preview 7, 2026-09-14. A Raven `.rvnproj` can now build an application through
standalone MSBuild props/targets. It does not import `Microsoft.NET.Sdk`, declare a
.NET target framework, or require a new Raven compiler build. It uses the installed
experimental .14 compiler and the matching runtime bundle.

## Development workspace manifests

The development CLI discovers `raven.toml` first. Use `neo run --project App.rvnproj` to select an XML project. The [TOML guide](../website/content/raven/toml-projects.md) explains the shared SDK resolver and includes a complete application. Run `python3 scripts/verify-shipping-manifest.py /path/to/staged-sdk` to check discovery, explicit selection and fallback.

The native-enabled Raven project driver can load a TOML manifest directly or
evaluate its MSBuild XML equivalent. Both use the same native SDK resolver for
core metadata, contract configuration, framework references and runtime helper
sources. Select the bundle containing `lib/bundle.json` with `NeoClrBundleRoot`.
TOML dependencies and XML `PackageReference` items name modules in that
framework set and pin its exact release version. New class-library catalogs
record that version in `packageVersion`. For a Preview 25 SDK use the matching
`NeoClrReleaseManifest`; Raven verifies its framework catalog digest.
No package feed is required.

Raven's Shipping workspace fixture opened equivalent manifests, built a
program that constructs a Neo.Web HTTP status result, and printed 201 on the
Preview 25 macOS ARM64 interpreter. Both formats rejected an unavailable version.
This validation used the development Raven compiler with the released SDK
artifacts. It covers the small fixture; the full database-backed Shipping
application has its own integration tests.

## Raven main development profile (2026-09-30)

Raven main now provides `CompilationOptions.NeoCLR` and the project selector
`<RavenTargetPlatform>NeoCLR</RavenTargetPlatform>` for the experimental CLI bridge.
This is a compiler development API, not a change to the published bundles below.
It configures explicit `NeoCLR.CoreProbe` metadata/emission cores, `System.Void`
unit, iteration/propagation/introspection contracts, grapheme characters, heap
async state with cancellation, and no captured async exceptions. Array covariance
and source nullable values default off. Reference assemblies must still be supplied.

Core/unit contradictions diagnose before loading/output; project overrides inherit
unspecified profile fields. No native loader/backend or complete capability matrix
is supplied. Self and record mappings are excluded. In particular, the current
`build/NeoCLR.Raven.props` includes the separate Self experiment and cannot be
replaced wholesale by this preset. Runtime props and installed bundles remain unchanged. Legacy assembly-name
settings still work. Caller migration awaits a supported runtime/feature baseline.

The author has moved shared compiler/.NET/neoCLR development onto Raven main and
retained feature branches for Self and intersections; this supersedes the older
integration-separation direction for this compiler work.

Raven implementation: `9a58e1356` on shared main. Validation passed 109 focused
configuration/project/compatibility tests on .NET 11 and compiler builds for
.NET 10/11. At that checkpoint no reference was present at the repository's demo path. A
subsequent smoke check found and hash-verified the installed Function-types bundle:
a temporary consumer compiled, imported, verified and ran, printing 42, 7, True.
The proposed props migration and smoke gate were withdrawn after confirming native
Function support remains deferred. This is exploratory evidence, not neoCLR-main qualification;
see [bridge behavior and replacement](raven-cli-bridge.md).

## Current local setup

For the installed 26 September SDK, configured VS Code launcher and HTTP/JSON
client/server tasks, follow [the local SDK snapshot](local-sdk-snapshot.md).
The versioned setup below is retained as an earlier checkpoint.

## Earlier installed local example

A fresh local bundle is available at
`$HOME/.neoclr/experiments/msbuild-20260914`. Open its MSBuild project in VS Code:

```sh
code $HOME/.neoclr/experiments/msbuild-20260914/msbuild-demo
```

Use **Tasks: Run Build Task** to compile it. The matching `.14` SDK and language server
are already selected. Or build from a terminal:

```sh
dotnet msbuild $HOME/.neoclr/experiments/msbuild-20260914/msbuild-demo/Demo.rvnproj \
  -p:RavenSdkRoot=$HOME/.raven/sdk/0.1.12-neoclr.14
```

The packaged assets passed 15 build scenarios and 68 language-server checks on this
standalone project. The demo was also built and executed separately with its expected
Result/Optional/Void output. All 758 manifest files were verified. See the
[local validation record](experiments/raven-target/msbuild-toolchain-20260914.json).
This is a local installation; published previews and prior demo directories are unchanged.

## Build a bundled project

New bundles contain `build/NeoCLR.Raven.props`, `build/NeoCLR.Raven.targets` and
`msbuild-demo/Demo.rvnproj`. From the bundle directory:

```sh
dotnet msbuild msbuild-demo/Demo.rvnproj \
  -p:RavenSdkRoot=/absolute/path/to/raven-sdk \
  -p:Configuration=Debug
```

The host requires the .NET SDK to run MSBuild and Raven; the guest program targets
neoCLR. No `TargetFramework` property is needed in this project.

Run the verified output separately:

```sh
./bin/neoclr run msbuild-demo/bin/neoclr/Debug/App.neoil \
  --system msbuild-demo/bin/neoclr/Debug/System.neoil
```

`configure.py --sdk /absolute/path/to/raven-sdk` also configures the MSBuild demo's
VS Code settings and a default **neoCLR: Build with MSBuild** task. Open `msbuild-demo`
and use **Tasks: Run Build Task**. Building does not execute the program.
The existing `demo` directory and Python runner remain available independently.

## Project file

The bundled project is deliberately small:

```xml
<Project DefaultTargets="Build">
  <PropertyGroup>
    <NeoCLRRoot>$(MSBuildThisFileDirectory)..</NeoCLRRoot>
  </PropertyGroup>
  <Import Project="$(NeoCLRRoot)/build/NeoCLR.Raven.props" />
  <ItemGroup>
    <Compile Include="Main.rvn" />
  </ItemGroup>
  <Import Project="$(NeoCLRRoot)/build/NeoCLR.Raven.targets" />
</Project>
```

For a project elsewhere, set `NeoCLRRoot` in the project to the installed bundle.
Include source files explicitly; regular MSBuild Compile globs are also available.
The props file supplies the core reference and Raven's iteration, propagation and
array contracts. Raven's normal project evaluator reads those same imports for
compilation and editor services. Design-time Build skips compilation entirely.

`RavenSdkRoot` selects the compiler host; `Configuration` selects Debug or Release
and is forwarded to Raven's project evaluation. Set other target/semantic properties
in the project or its imports. This slice does not forward arbitrary command-line
MSBuild global properties into Raven's separate evaluation process.

## A referenced library

Open `project-reference-demo/App` for the two-project example. The library sets
`OutputType` to `Library`; the application includes:

```xml
<ProjectReference Include="../Library/Library.rvnproj" />
```

MSBuild builds the library first and supplies its normal `TargetPath` DLL to Raven's
existing project-reference resolver. The importer receives that same DLL explicitly
alongside the consumer. Source-based language-server project references work before
the first build. No new Raven compiler policy or runtime opcode is required.

The application and library must use the exact same core reference bytes. The build
checks their SHA-256 hashes before compiling the dependency. This is intentionally
stricter than assembly identity compatibility: independently regenerated reference
packs may be rejected even if they are equivalent. Use the same versioned bundle.

A library build emits a DLL; executable runtime admission happens when importing its
consumer. Generic bodies and other importer limitations remain unchanged. One direct
library reference is supported. Libraries cannot reference further projects, and
cycles, executable dependencies, package references and extra assembly references
are rejected. This small graph is the tested starting point, not full solution support.

## Outputs and limits

Build performs validation, Raven compilation, import, runtime verification and copying
of verified output. Each attempt keeps its PE and imported artifacts under
`obj/neoclr/<Configuration>/<attempt-id>`. The successful runnable files are
`bin/neoclr/<Configuration>/App.neoil`, its `.map.json`, and `System.neoil`. The
compiled application/library DLL is copied to its declared `TargetPath` in that directory.
At the start of a normal build, these prior output files are invalidated.
Compiler/importer/verification failures stop the build before replacement output is
published. The initial targets always rebuild; they do not implement incremental
builds, Clean, Rebuild, Restore, Publish or Run targets. Old intermediate attempts
remain available for inspection and can be removed when no build is using them.

The current importer still determines the supported Raven/CLI subset; using MSBuild
does not expand runtime or library support. Concurrent builds of the same
project/configuration are not supported in this first implementation.

The design follows ordinary [MSBuild project imports and build phases](https://learn.microsoft.com/en-us/visualstudio/msbuild/build-process-overview).
Compared with the .NET project SDK, this preserves familiar project evaluation and
diagnostics while supplying only neoCLR's small build pipeline. The tradeoff is that
standard SDK conveniences are not automatically available. See the
[recorded scope and alternatives](raven-target-profiles.md#msbuild-project-support--future-milestone-2026-09-14).

## Validate

Use the installed toolchain without either source checkout:

```sh
python3 tools/verify_msbuild.py --bundle "$PWD" --sdk /absolute/path/to/raven-sdk
```

For development, the verifier also accepts `--assets /path/to/neoCLR/build`.
It checks SDK-free evaluation, design-time behavior, Debug/Release compilation,
Result/Optional/Void, generic arrays, paths containing spaces, changed source, diagnostics,
unsupported inputs, stale-output invalidation and recovery, including dependency
changes/failures, Release configuration and mismatched reference packs. Successful artifacts are
executed separately to check behavior. This is not a full MSBuild or .NET SDK release gate.

### Self target selection

Shared props select `RavenTargetPlatform=NeoCLR` and configure the native Self
marker. Self is unsupported on .NET; RAVT003 rejects accidental marker opt-in on
that target. Native structural Function types remain feature-branch work.
Runtime-library descriptor slices intentionally clear all three typeof properties
when building the contract types themselves; this disables the preset mapping.
