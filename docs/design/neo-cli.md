# Neo CLI and migration from Preview 25

**Development implementation.** The development SDK includes the first project and assembly commands. Preview 25 uses Raven to build projects and `neoclr run` to launch managed assemblies. See the [current command guide](../jit-execution.md#build-run-and-publish) for commands you can use today.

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

The first spelling delegates to the adjacent runtime host. The second calls that host directly, including on a machine without the Raven compiler. Both use the same default JIT policy, installed framework and application dependency lookup. A relocated application carries its private DLLs and `Trip.deps.json` just as it does in Preview 25.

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
