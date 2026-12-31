# Application arguments

`Echo` prints each argument on its own line. Build with the Raven CLI and use the neoCLR CLI from the same development SDK.

```sh
rvnc neoclr --project Echo.rvnproj
neoclr run bin/neoclr/Echo.dll -- "two words" "" café --interpreter
neoclr run --interpreter bin/neoclr/Echo.dll -- "two words" "" café --interpreter
```

Both commands print four lines. The second is empty, and the last contains the literal text `--interpreter`. The app uses the installed framework catalog and needs no private dependencies.

On macOS ARM64, publish the same assembly with the matching native build kit and run the executable directly.

```sh
neoclr publish -r osx-arm64 bin/neoclr/Echo.dll
bin/neoclr/publish/osx-arm64/Echo "two words" "" café --interpreter
```

See [JIT execution and native publishing](../../docs/jit-execution.md) for kit discovery, target requirements and the Windows command.
