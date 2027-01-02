# Parcel count

This is the reference project for the first Neo CLI folder conventions. The application, tests and benchmark all call the same carton-counting code. [Packing rules](docs/packing.md)

Run these commands from this directory after selecting a development SDK with Neo.Testing and Neo.Benchmarking.

```sh
neo run
neo test
neo benchmark --category packing
```

The app prints `3`. The test summary reports three passes. The benchmark prints its timing summary and the path to its JSON report. Use `--interpreter` on any run to select that engine.

| Path | Purpose |
| --- | --- |
| `src/` | The application entry point and the public carton calculation |
| `test/` | Three discovered tests with descriptive names |
| `benchmark/` | One discovered benchmark with a correctness check |
| `docs/` | The domain rule shared by all three |
| `raven.toml` | Names the application and limits its compiler inputs to `src/` |
| `obj/neo/` | Generated suite projects and workers in the development CLI |
| `bin/benchmarks/` | Completed benchmark reports, grouped by run (CLI 0.2.1 uses `artifacts/`) |

Only the application defines a `Main`. The CLI generates the suite entry points. Raven puts the named application's output in `bin/neoclr/`. To try the folder-only convention, copy the four source and documentation folders into an empty directory and run the same commands there.

Open this directory in VS Code with the SDK-matched Raven extension. The portable `editor/ParcelCount.rvnproj` supplies the source and framework references for editor navigation. The workspace tasks invoke `neo` on PATH. Use **Tasks: Run Test Task** for the three tests. [Structuring a project](../../../website/content/raven/structuring-a-project.md) · [One application referencing a sibling library](../parcel-solution/README.md)
