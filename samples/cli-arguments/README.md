# Application arguments

`Echo` prints each argument on its own line. In the development SDK, put its `bin` directory on your path. From this sample directory, the SDK reads `raven.toml`:

```sh
neo build
neo run -- "two words" "" café --interpreter
neo bin/neoclr/Echo.dll -- "two words" "" café --interpreter
```

Project execution builds through Raven and uses the JIT by default. To run the same project with the interpreter, use `neo run --interpreter -- "two words" "" café --interpreter`.

With Preview 25, use Raven and the runtime host directly:

```sh
rvnc neoclr --project Echo.rvnproj
neoclr run bin/neoclr/Echo.dll -- "two words" "" café --interpreter
neoclr run --interpreter bin/neoclr/Echo.dll -- "two words" "" café --interpreter
```

Both commands print four lines. The second is empty, and the last contains the literal text `--interpreter`. The app uses the installed framework catalog and needs no private dependencies.

On macOS ARM64, publish the same assembly with the matching native build kit and run the executable directly.

```sh
neo publish -r osx-arm64 bin/neoclr/Echo.dll
bin/neoclr/publish/osx-arm64/Echo "two words" "" café --interpreter
```

With the Preview 25 macOS kit, use `neoclr publish` with the same arguments. Existing scripts can keep using that spelling in the development SDK.

See [JIT execution and native publishing](../../docs/jit-execution.md) for kit discovery, target requirements and the Windows command.
