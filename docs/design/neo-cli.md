# Proposal for the Neo CLI

**Status: proposal.** Preview 25 uses Raven to build projects and `neoclr run` to launch managed assemblies. See the [current command guide](../jit-execution.md#build-run-and-publish) for commands you can use today.

## Working with a Raven project

From the directory containing `Trip.rvnproj`, the proposed commands are:

```sh
neo build
neo run
```

`neo build` would ask Raven to compile the project against the neoCLR SDK. `neo run` would ask Raven to build the project as needed and launch its output. Either command could be the first command in a fresh checkout. This follows the project-oriented workflow of `dotnet build` and `dotnet run`.

## Running a compiled application

From a directory containing the built `Trip.dll`, either proposed command would launch it:

```sh
neo Trip.dll
neoclr Trip.dll
```

The first spelling would let developers stay with the Neo CLI. The second would call the standalone runtime host directly, including on a machine without the Raven compiler. Both would use the same host, default JIT policy, installed framework and application dependency lookup. A relocated application would carry its private DLLs and `Trip.deps.json` just as it does in Preview 25.

## Migrating from Preview 25

| Task | Preview 25 | Proposed command |
| --- | --- | --- |
| Build from the project directory | `rvnc neoclr --project Trip.rvnproj` | `neo build` |
| Build and run from the project directory | `rvnc neoclr --project Trip.rvnproj`, then `neoclr run bin/neoclr/Trip.dll` | `neo run` |
| Launch from the copied output directory | `neoclr run Trip.dll` | `neo Trip.dll` or `neoclr Trip.dll` |

A staged rollout would introduce the new commands alongside the Preview 25 spellings. Project scripts could move to `neo build` and `neo run` as their minimum SDK advances. Deployment scripts that already point at a DLL could switch directly to `neoclr Trip.dll`. Before retiring an old spelling, the migration guide should cover application arguments after `--`, interpreter selection and the equivalent of `neoclr publish -r` for AOT.

The proposal places developer subcommands under `neo` and keeps `neoclr` independently callable. Flag syntax, the compatibility period and any eventual unification of Raven and neoCLR under the Neo name remain open.
