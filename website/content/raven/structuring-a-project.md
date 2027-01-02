# Structuring a project

The standalone Neo CLI finds application code, tests and benchmarks by folder convention. Start with a runnable app and add tests and benchmarks as you need them.

<a id="cli-and-sdk-versions"></a>

## Create your first app

With the [standalone CLI](neo-cli.md) installed and an SDK selected, run these commands from a new project directory:

```sh
neo init
neo run
```

Neo CLI 0.2.1 creates `raven.toml` and `src/Main.rvn`. The app prints `Hello, Neo!`. Use `neo init --interactive` to choose the project name and initial version, then whether to include a starter test, or `neo init --tests` to include it directly. With an SDK that includes Neo.Testing, run the test with `neo test`.

## Organize application and test code

Start with `src/` and add a folder when you need it. The parcel-count sample shows the complete layout. [Browse the reference project](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli/parcel-count)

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

## Run the application and its suites

Select a development SDK containing Neo.Testing and Neo.Benchmarking with `neo sdk use /path/to/sdk`. From the parcel-count sample directory, run:

```sh
neo run
neo test
neo benchmark --category packing
```

The app prints `3` for twenty-five items, the test suite reports three passes, and the benchmark prints a timing summary and the path to its JSON report. See [Test a Raven application](testing.md) or [Benchmark a Raven application](benchmarking.md) to write and run your own cases.

## Choose a manifest and output location

A folder-only project can build and run without a manifest. Add `raven.toml` when you want a named application, dependencies or project references. Here the source list keeps the suite methods out of the application.

```toml
{{PARCEL_COUNT_MANIFEST}}
```

Standalone CLI 0.2.1 writes suite workers and reports under `artifacts/`. In the development CLI, generated workers go under `obj/neo/`, completed reports under `bin/benchmarks/`, and solution builds collect assemblies under `artifacts/bin/` beside the solution. Raven writes the named application to `bin/neoclr/`. Keep domain notes such as the packing rules under `docs/`.

| If the project uses… | Run… |
| --- | --- |
| `tests/` for tests | `neo test --test-dir tests` |
| `benchmarks/` for benchmarks | `neo benchmark --benchmark-dir benchmarks` |
| `lib/` for conventional production sources | `neo test --source-dir lib` |
| A shared output location | `neo benchmark --artifacts-dir ../results` |
| An existing suite with its own entry point | `neo test --suite-project path/to/Tests.rvnproj` |

For a library with its own manifest and dependencies, select that library using `neo test --project path/to/raven.toml`. Raven evaluates the project references. [Referencing a library](project-references.md) · [Manifest field guide](toml-projects.md)

Shipping uses the same conventions in a larger application. Its test and benchmark folders each contain a project that includes shared source files. The CLI supplies the suite entry point. Run `neo test` for the handler and HTTP checks, or `neo benchmark --category render` for the country-menu parser. [Shipping project layout](https://github.com/marinasundstrom/neoCLR/blob/main/samples/web/shipping/docs/project-layout.md)

## Open the project in VS Code

With the development SDK’s matching extension, open a folder containing `raven.toml` to get project-aware hover and Go to Definition before building. The manifest supplies the application’s sources and references. Preview 26’s editor still needs an XML `.rvnproj` for project-aware navigation. In either case, suites can have their own projects when they use additional libraries.

Install the Raven extension that matches your development SDK. Its language server runs on .NET 11. With the standalone CLI on PATH, select the SDK with `neo sdk use /path/to/sdk` and open the project folder with `code .`. Run `neo sdk info` to see which installation was selected and why. If you switch SDKs with the project open, reload the VS Code window. The parcel-count sample includes an editor project that gives the language server the application, test and benchmark sources and their framework references. From a call to `Cartons.Required`, use hover to inspect its signature or Go to Definition to open the implementation in `src/`. Choose **Tasks: Run Test Task** to run `neo test`.

The sibling-project sample has a one-way reference from the Quote application to the Packing library. Open their common parent so VS Code sees `Parcels.slnx`. Choose **Tasks: Run Build Task** to build both projects before inspecting the library call. The native Raven language server can open a read-only metadata declaration for a referenced library. To edit the library implementation, open `Packing/src/Packing.rvn`. [Browse the sibling-project sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/cli/parcel-solution)
