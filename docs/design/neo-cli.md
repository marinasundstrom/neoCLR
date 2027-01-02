# Neo CLI and migration from Preview 25

**Development implementation.** The development SDK includes the first project and assembly commands. Preview 25 uses Raven to build projects and `neoclr run` to launch managed assemblies. See the [current command guide](../jit-execution.md#build-run-and-publish) for commands you can use today.

## Standalone CLI and project layout

The CLI has its own version and can run outside the SDK directory. To build it from this checkout, run `cargo install --locked --path tools/neo-cli`. Select the SDK once with `neo sdk use /path/to/sdk`. A single invocation can override the selection with `neo --sdk /another/sdk test`. Resolution checks the explicit override, `NeoClrBundleRoot`, the saved selection and finally the SDK next to the executable after following symbolic links. Run `neo sdk info` to see the resolved SDK directory, the rule that selected it and the packaged Raven SDK version when available. The packaged VS Code language server reads the same environment and saved selection when it starts. Reload the window after changing the selection. The `--sdk` switch affects only that CLI invocation. Commands that compile Raven need a compatible SDK and .NET. Convention-based commands and self-update also use Python 3.9 or later.

`neo self update` installs the latest stable standalone CLI release. Use `neo self update --version 0.1.0` for an exact release once published. The command finds published GitHub releases tagged `neo-cli-vX.Y.Z`, checks the platform binary's SHA-256 digest and version and switches a per-user launcher. Put the printed bin directory first on PATH once. Both the launcher and the SDK selection live under `~/.neo`, overridable with `NEO_CLI_HOME`. For an offline installation, supply a trusted release directory containing the binary and `SHA256SUMS` using `--from-dir` together with `--version`. The release workflow builds macOS ARM64, Linux x64 and Windows x64 binaries when a maintainer pushes a matching CLI version tag. SDK and CLI releases have independent version numbers. Independent tool installation also has a precedent in the .NET tooling. [GitHub release metadata](https://docs.github.com/en/rest/releases/releases) · [.NET tool updates](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-tool-update)

### Check an installation

`neo sdk doctor` uses the same resolution order as `neo sdk info`. It runs the selected host with `--help`, lists .NET SDKs and starts the bundled compiler with `--version`. Each probe has a 15-second timeout. It checks the Raven build files, native metadata adapter, framework catalog, listed assemblies and runtime image. A failed check exits nonzero. The command does not compile a project or check native publishing prerequisites.

The manifest check compares SHA-256 values for the host, compiler driver, Raven neoCLR adapter and library catalog when listed. Flat Linux and Windows build kits store the catalog hash in `native-build-kit.json`. The bundled layout uses `manifest.json`, which takes precedence when both files exist. A mismatch is a warning because development bundles can replace these files. Release qualification still requires verifying the complete artifact against the published checksums.

### Create an application

From your project directory, run `neo init` and then `neo run`. The development CLI creates `raven.toml` and `src/Main.rvn`. The directory name becomes the assembly name. Use `--name Trip` to choose another name and `--version 1.0.0` to override the initial project version of `0.1.0`.

Run `neo init --interactive` to choose the project name and initial version, then whether to include a test. Accepting the defaults creates the same app as `neo init`. For scripts, `neo init --tests` includes the greeting and a discovered test without prompting. Run it with `neo test` using an SDK with Neo.Testing.

### First project conventions

| Path | Role |
| --- | --- |
| `src/` | Application sources. `neo build` and `neo run` work from this folder layout without a manifest. |
| `test/` | Raven methods marked with `[Test]`. Run `neo test`. |
| `benchmark/` | Raven methods marked with `[Benchmark]`. Run `neo benchmark`. |
| `docs/` | Project documentation. |
| `raven.toml` | Optional project identity, explicit build inputs, dependencies and project references, evaluated by Raven. |
| `bin/` | Project binaries and completed benchmark reports. |
| `obj/neo/` | Stable generated test projects and suite entries. Benchmark reports have separate run directories. |

A project usually builds a deployable assembly. Raven modules correspond to logical namespaces, and a single assembly can contain a module and multiple submodules. The source layout is independent of that choice.

When the `test/` or `benchmark/` folder contains a single XML suite project, the CLI evaluates it with `NeoSuiteEntryPoint` set to the generated entry-point source. Use a `Compile` item for that path when the suite needs custom source inputs. [Shipping suite example](../../samples/web/shipping/test/ShippingQuoteTests.rvnproj)

Use `--source-dir`, `--test-dir`, `--benchmark-dir` or `--artifacts-dir` to change the corresponding convention. Paths are relative to the selected project directory. Keep generated output outside source directories. With an explicit Raven project, Raven still owns its configured output, normally `bin/neoclr/`. To adopt this layout in a manifest that recursively discovers source files, set `[build].sources` to the application sources, as in the sample.

With the development compiler, `neo test` builds an application manifest as a library under `obj/neo/test-projects/` so tests can use its sources, settings and private dependencies. A separate library output preserves the runnable executable in `bin/`. A folder-only project or an explicit source-directory override uses a generated source library. Older SDKs retain the conventional source-library adapter. This lets a suite call production code even when the application declares a `Main`. For dependencies, compiler options or source inputs specific to an existing library, pass its actual library manifest with `--project`. For an already executable test or benchmark project with its own entry point, pass `--suite-project path/to/Suite.rvnproj`. Both kinds of suite use the framework's own runners and selection options. Conventional entry points call generated registrations and await the runner. Benchmarks default to a calibrated JIT run and print a JSON report path. Use `--interpreter` to measure the interpreter. Native measurement continues to use the framework's platform-specific preparation path.

Group existing Raven projects with `neo build --solution Collection.slnx`. This first implementation builds the Raven manifests listed by XML `Project Path` entries. Raven resolves their project references. Select one project with `--project` for app or suite runs. Solution configurations and solution-wide suite selection are future work.

The parcel-count sample is the reference for reviewing these conventions as the ecosystem grows. New package metadata, feeds and a possible `neo.toml` remain open design questions. The first release uses existing `raven.toml` dependency metadata. [Reference project](../../samples/cli/parcel-count/README.md)

### Where the conventions live

The folder layout gives `neo` enough information to run common commands with no arguments. A Raven project can choose its own source layout. A TOML manifest lists those inputs under `[build].sources`; an XML project can express them with MSBuild `Compile` items. Raven loads both formats through its project system. An ordinary project build uses the selected SDK’s Raven compiler.

| To change | Start here |
| --- | --- |
| The files a new app starts with | [CLI scaffolding](../../tools/neo-cli/src/init.py) |
| Project selection and delegation to Raven or the runtime | [CLI command dispatch](../../tools/neo-cli/src/lib.rs) |
| Folder discovery, generated suite entry points, report placement and solution output collection | [CLI project commands](../../tools/neo-cli/src/project.py) |
| How TOML or XML declares sources and references | Raven’s `Workspaces/ProjectSystem` and its shared `RavenProjectSystemService` |

For a folder-only project or a convention-based suite, the CLI can generate a small MSBuild project and invoke Raven on it. Authored suite projects can include the generated entry point directly. The testing and benchmarking frameworks supply registration and execution. If Raven gains a project API for describing suites directly, the generated project adapter is the piece to revisit. The [project checks](../../tools/neo-cli/test_projects.py) exercise the user-visible conventions independently of that implementation.

### Project and solution output layout

In standalone CLI 0.3.0, a project build produces `bin/neoclr/<assembly>.dll` by default. A benchmark prints its report path under `bin/benchmarks/<run>/results.json`. Use `--output` to choose a stable file for CI. CLI 0.2.1 puts generated projects and benchmark reports under `artifacts/`. An explicit suite `--artifacts-dir` preserves that layout.

A solution build collects each assembly, its dependency manifest when present and its private DLLs under `artifacts/bin/<assembly>/neoclr/` beside the solution. For example, run `neo artifacts/bin/Quote/neoclr/Quote.dll` after building Parcels.slnx. Use `--artifacts-dir <directory>` on the solution build to change the collection root. Members need distinct assembly names. Raven still builds each project in its own output directory, so project references work the same when built independently. The collected files are a second copy. This arrangement follows the output-kind and project grouping used by [.NET](https://learn.microsoft.com/en-us/dotnet/core/sdk/artifacts-output).

## Command ownership

The `neo` SDK command will own project builds and runs, native publishing, debugging, assembly inspection and other developer tools. Raven continues to evaluate and compile projects. The `neoclr` host will load a compiled application, resolve its dependencies, select an execution engine, forward arguments and return the application’s exit status. A runtime-only install should be able to do that without the project compiler or publisher.

The development SDK supports project build, project run, direct assembly launch and native publishing of a compiled assembly. Existing subcommands on `neoclr` remain available during migration.

## Working with a Raven project

From the directory containing `raven.toml`, use:

```sh
neo build
neo run
```

`neo build` calls the Raven compiler bundled with the SDK. `neo run` asks Raven to build the project and run its actual output with the matching runtime. Both accept `--project path/to/Trip.rvnproj`. Without it, `raven.toml` takes precedence in the current directory. If it is absent, a single `.rvnproj` is selected; an ambiguous directory requires an explicit path. A manifest error is reported to the caller. Both work from a fresh checkout. This follows the project-oriented workflow of `dotnet build` and `dotnet run`.

## Running a compiled application

From a directory containing the built `Trip.dll`, either command launches it:

```sh
neo Trip.dll
neoclr Trip.dll
```

The first spelling delegates to the selected runtime host. The second calls that host directly, including on a machine without the Raven compiler. Both use the same default JIT policy, installed framework and application dependency lookup. A relocated application carries its private DLLs and `Trip.deps.json` just as it does in Preview 25.

## Migrating from Preview 25

| Task | Preview 25 | Development SDK |
| --- | --- | --- |
| Build from the project directory | `rvnc neoclr --project Trip.rvnproj` | `neo build` |
| Build and run from the project directory | `rvnc neoclr --project Trip.rvnproj`, then `neoclr run bin/neoclr/Trip.dll` | `neo run` |
| Launch from the copied output directory | `neoclr run Trip.dll` | `neo Trip.dll` or `neoclr Trip.dll` |
| Publish for Apple silicon from the output directory | `neoclr publish -r osx-arm64 Trip.dll` | `neo publish -r osx-arm64 Trip.dll` |

Existing macOS publishing scripts can continue using `neoclr publish` with the same options. Project scripts could move to `neo build` and `neo run` as their minimum SDK advances. Deployment scripts that already point at a DLL could switch directly to `neoclr Trip.dll`. Before retiring an old spelling, the migration guide should cover application arguments after `--`, interpreter selection and native build kit discovery.

Moving the remaining developer subcommands under `neo` is planned. The compatibility period and any eventual unification of Raven and neoCLR under the Neo name remain open.

## Exploring a Neo target framework

Today the Echo project declares `net10.0` and imports `NeoCLR.ClassLibrary.props`. The import selects Raven’s neoCLR target, metadata format, runtime contracts and framework references. A Neo target framework moniker (TFM) could give the application’s versioned API contract a name of its own. The SDK release, execution engine and publish RID would remain separate choices. [Echo project](../../samples/cli-arguments/Echo.rvnproj) · [SDK props generation](../../scripts/build-native-class-library.py)

The first experiment would teach Raven’s existing project path to map one provisional moniker to the same SDK inputs. Build Trip and its referenced library, check their framework references and dependency manifest, then run the relocated output. Include an unknown moniker and an incompatible library target to test diagnostics. The spelling, compatibility between versions, and recognition by .NET SDK and NuGet tooling all need investigation. Accepting a name in Raven establishes only Raven’s support for it. [.NET target frameworks](https://learn.microsoft.com/en-us/dotnet/standard/frameworks) · [NuGet target frameworks](https://learn.microsoft.com/en-us/nuget/reference/target-frameworks)

## Exploring a small project builder

A later experiment could replace MSBuild project evaluation for a bounded set of Raven projects. Start with Trip and ParcelTools. A Neo builder would read source items and project or DLL references, order the builds and pass resolved inputs to the existing compiler. Raven would continue to emit assemblies and stage private dependencies. The same target framework and `neo build` command could serve either build path.

Compare clean builds, a rebuild after editing ParcelTools, and a relocated launch. Check dependency ordering, diagnostics and the contents of `Trip.deps.json`. Existing projects may depend on imported targets or custom tasks. A migration would need to identify those projects and retain the MSBuild path for them until their requirements are covered. Project-file syntax and the scope of MSBuild replacement remain open.

## Editor and compatibility checks

The [single-project sample](../../samples/cli/parcel-count/README.md) includes an XML editor project with the application's sources and both framework references. The [solution sample](../../samples/cli/parcel-solution/README.md) has two XML projects and a single application-to-library reference. VS Code tasks invoke the selected CLI. The [Structuring a project guide](../../website/content/raven/structuring-a-project.md) describes the layout and editor workflow.

Use a development SDK containing the discovery frameworks and the matching Raven extension. The first check builds fresh copies, exercises folder overrides and a failing test, and verifies that rebuilding the consuming project picks up a library edit. The second runs the packaged extension in an isolated VS Code profile on macOS or Linux.

```sh
cargo build --locked --manifest-path tools/neo-cli/Cargo.toml --target-dir target/standalone
python3 tools/neo-cli/test_projects.py target/standalone/debug/neo "$NeoClrBundleRoot"
bash scripts/check-project-layout-editor.sh "$NeoClrBundleRoot" target/standalone/debug/neo
```

To check SDK selection in Shipping, run `bash scripts/check-shipping-editor.sh "$selected_sdk" "$other_sdk"`. Put a framework-enabled development SDK in the first argument and an installation with the development CLI but without Neo.Benchmarking in the second. The check saves the selection in a temporary configuration, puts the second installation first on PATH and opens Shipping in an isolated VS Code profile. Resolving the benchmark attributes then verifies which SDK the editor used.

On macOS ARM64, the existing Echo project passed argument forwarding and exit-status checks. The Humanizer application and all 27 JSON converter tests passed on the interpreter with a two-billion-instruction budget. The existing scheduler project produced a three-round JIT report for `await.completed`. The suite commands use that budget by default and accept `--instructions` to override it.

VS Code 1.151.1 with the SDK-matched Raven extension `0.1.18-neoclr.60f83073ba09.8364fcb6b` ran the sample Test and Build solution tasks. The seven editor probes reported zero errors. Local references navigated to Raven source. The application-to-library reference opened a readable native metadata declaration for `Carton.Capacity()`.
