# Run Echo on Windows x64

The Windows development SDK includes the MSVC x64 runtime and Cranelift backend, plus the same managed Raven compiler, framework libraries and Echo project as Preview 23. Install the .NET 10 SDK to compile the project.

Extract the development archive and run these commands in PowerShell.

```powershell
tar -xzf neoclr-win-x64.tar.gz
$env:NeoClrBundleRoot = (Resolve-Path .\neoclr-win-x64).Path
$env:Path = "$env:NeoClrBundleRoot\bin;$env:NeoClrBundleRoot\sdk\bin;$env:Path"
Copy-Item -Recurse "$env:NeoClrBundleRoot\samples\cli-arguments" .\echo
rvnc neoclr --project .\echo\Echo.rvnproj --no-build-references
neoclr run .\echo\bin\neoclr\Echo.dll -- "two words" "café"
```

Echo prints each argument on its own line. The default JIT uses the Windows x64 ABI and discovers the framework relative to `neoclr.exe`. The development archive targets this execution policy. The closed-image HTTP host and AOT publishing use separate native kits.

## Reproduce the qualification

From an x64 MSVC developer shell, build both executables and package them with the extracted Preview 23 kit.

```powershell
cargo build --locked --release -p neoclr -p neoclr-codegen --bins
python scripts/package-jit-sdk.py --rid win-x64 --kit C:\kits\neoclr-native-build-kit --bin target\release --output neoclr-win-x64.tar.gz
python scripts/verify-windows-jit-sdk.py neoclr-win-x64.tar.gz
```

The `sdk_echo` job option in the Windows JIT workflow sends the archive to a fresh Windows runner. The verifier compiles Echo from a directory containing spaces, moves the assembly away from its build outputs, checks six arguments byte-for-byte, and repeats the run with native-entry tracing enabled.

On 2026-12-31 the release build and clean-install test passed on separate Windows Server 2022 x64 runners. Raven compiled the stock Preview 23 project. Echo exited successfully with empty stderr and preserved the empty argument, UTF-8 text and option-like arguments. The traced run confirmed execution of a native continuation. [Qualification run and development SDK artifact](https://github.com/marinasundstrom/neoCLR/actions/runs/53010966931).
