# Structuring a project

The development Neo CLI finds application code, tests and benchmarks by folder convention. Start with `src/` and add a folder when you need it. The parcel-count sample shows the complete layout. [Browse the reference project](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli/parcel-count)

```text
parcel-count/
  src/
    Main.rvn
    ParcelCount.rvn
  test/
    CartonTests.rvn
  benchmark/
    CartonBenchmarks.rvn
  docs/
    packing.md
  raven.toml
```

## Create your first app

In a new project directory, run:

```sh
neo init
neo run
```

The development CLI creates `raven.toml` and `src/Main.rvn`. The app prints `Hello, Neo!`. Use `neo init --interactive` to choose the project name and initial version, then whether to include a starter test, or `neo init --tests` to include it directly. Run the test with `neo test`.

A project usually builds one assembly, the unit you deploy. A Raven module is a logical unit of code corresponding to a namespace. Source files can contribute to a module or to several submodules in the same assembly. The folder conventions guide discovery without imposing a module hierarchy.

## Run the application and its suites

Select a development SDK containing Neo.Testing and Neo.Benchmarking with `neo sdk use /path/to/sdk`. From the project directory, run:

```sh
neo run
neo test
neo benchmark --category packing
```

The app prints `3` because an order of 25 items needs three twelve-item cartons. The tests exercise the same calculation at its boundaries. A method marked with `[Test]` in `test/` is enough for discovery.

```raven
{{PARCEL_COUNT_TEST}}
```

Put methods marked with `[Benchmark]` in `benchmark/`. The CLI generates each suite's `Main`, registers the discovered methods, and invokes the appropriate framework runner. `neo test` reports three passes for this sample. `neo benchmark` prints an engine-specific summary and the path to its JSON report. Use `--interpreter` on either command to select the interpreter.

## Choose a manifest and output location

A folder-only project can build and run without a manifest. Add `raven.toml` when you want a named application, dependencies or project references. Here the source list keeps the suite methods out of the application.

```toml
{{PARCEL_COUNT_MANIFEST}}
```

Generated suite projects, workers and reports go in a new directory under `artifacts/` for each run. Raven writes the named application to `bin/neoclr/`. Keep domain notes such as the packing rules under `docs/`.

| If the project uses… | Run… |
| --- | --- |
| `tests/` for tests | `neo test --test-dir tests` |
| `benchmarks/` for benchmarks | `neo benchmark --benchmark-dir benchmarks` |
| `lib/` for conventional production sources | `neo test --source-dir lib` |
| A shared output location | `neo benchmark --artifacts-dir ../results` |
| An existing suite with its own entry point | `neo test --suite-project path/to/Tests.rvnproj` |

For a library with its own manifest and dependencies, select that library using `neo test --project path/to/raven.toml`. Raven evaluates the project references. [Referencing a library](project-references.md) · [Manifest field guide](toml-projects.md)

Shipping uses the same conventions in a larger application. Its test and benchmark folders each contain a project that includes shared source files. The CLI supplies the suite entry point. Run `neo test` for the handler and HTTP checks, or `neo benchmark --category render` for the country-menu parser. [Shipping project layout](https://github.com/marinasundstrom/neoCLR/blob/main/samples/web/shipping/docs/project-layout.md)

## CLI and SDK versions

The standalone CLI has its own version. Once a CLI release is published, `neo self update` installs the binary for your machine and prints the user bin directory to put on PATH. The selected SDK supplies the runtime, compiler and framework assemblies. These initial folder conventions will be reviewed as solution and package tooling develops.

## Open the project in VS Code

**Current editor requirement.** For project-aware hover, diagnostics and Go to Definition, the SDK-matched Raven extension needs an XML `.rvnproj` that includes the files you edit and their references. Opening a folder containing only `raven.toml` or the conventional directories gives you syntax highlighting, but cross-file symbols may be unresolved. The CLI can build and run those layouts directly. Keep the editor project alongside the CLI manifest for this iteration.

Install the Raven extension that matches your development SDK. Its language server runs on .NET 11. With the development CLI on PATH, select the SDK with `neo sdk use /path/to/sdk` and open the project folder with `code .`. Run `neo sdk info` to see which installation was selected and why. If you switch SDKs with the project open, reload the VS Code window. The parcel-count sample includes an editor project that gives the language server the application, test and benchmark sources and their framework references. From a call to `Cartons.Required`, use hover to inspect its signature or Go to Definition to open the implementation in `src/`. Choose **Tasks: Run Test Task** to run `neo test`.

The sibling-project sample has a one-way reference from the Quote application to the Packing library. Open their common parent so VS Code sees `Parcels.slnx`. Choose **Tasks: Run Build Task** to build both projects before inspecting the library call. The native Raven language server can open a read-only metadata declaration for a referenced library. To edit the library implementation, open `Packing/src/Packing.rvn`. [Browse the sibling-project sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli/parcel-solution)
