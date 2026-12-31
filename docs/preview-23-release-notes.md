# neoCLR Preview 23

This macOS ARM64 kit brings the on-demand JIT, the interpreter and native publishing into one installation. Raven compiles the program. The neoCLR CLI finds the shared framework beside the installed runtime.

## Try it

Extract the archive, open a terminal in the extracted `neoclr-native-build-kit` directory and run the argument sample.

```sh
export NeoClrBundleRoot="$PWD/bundle"
bundle/sdk/bin/rvnc neoclr --project samples/cli-arguments/Echo.rvnproj
app=samples/cli-arguments/bin/neoclr/Echo.dll
bundle/bin/neoclr run "$app" -- "two words" café
```

The program prints each argument on its own line. Use the same assembly to run the interpreter or publish an executable for this Mac.

```sh
bundle/bin/neoclr run --interpreter "$app" -- "two words" café
bundle/bin/neoclr publish -r osx-arm64 "$app"
samples/cli-arguments/bin/neoclr/publish/osx-arm64/Echo "two words" café
```

## Execution and compatibility

The default JIT compiles application methods as they are reached. Framework methods use the source host by default. Native framework promotion and direct scalar lowering remain opt-in. The AOT publisher supports the qualified native console profile. See the included README.txt for host requirements and the additional native profiles.

This release targets macOS ARM64. Its Raven SDK requires .NET, and native publishing uses the macOS command-line toolchain. The VS Code extension included in the bundle is carried forward from Preview 22.

## Known test failures

The shared source suite reports ten failing tests covering metadata, instruction and control-flow contracts. All ten also failed on main before the JIT integration. The macOS kit passed the Shipping, JIT, interpreter and AOT qualification checks. [Affected tests, reproduction command and follow-up](https://github.com/marinasundstrom/neoCLR/issues/85).
