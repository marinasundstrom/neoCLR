# Run Echo on GNU/Linux x64

The development SDK pairs Linux builds of `neoclr` and `neoclr-codegen` with the managed Raven compiler and framework assemblies from Preview 23. Raven uses the installed .NET 10 SDK to compile the project. At execution time neoCLR resolves the framework from the installed `lib/bundle.json` and Cranelift targets the x86-64 System V ABI.

## Build the SDK

On Debian Bookworm x64 with a Rust toolchain and C build tools, build both executables from the same checkout.

```sh
cargo build --locked --release -p neoclr -p neoclr-codegen --bins
python3 scripts/package-jit-sdk.py --rid linux-x64 \
  --kit /path/to/extracted/neoclr-native-build-kit \
  --bin target/release --output neoclr-linux-x64.tar.gz
```

The kit input is the extracted macOS ARM64 Preview 23 kit. The packaging script takes its platform-independent compiler, framework, sample and license files. Both executables in the Linux archive come from the Linux build.

## Compile and run

In a fresh x86-64 GNU/Linux environment with the .NET 10 SDK installed:

```sh
tar -xzf neoclr-linux-x64.tar.gz
export NeoClrBundleRoot="$PWD/neoclr-linux-x64"
export PATH="$NeoClrBundleRoot/bin:$NeoClrBundleRoot/sdk/bin:$PATH"
cp -R "$NeoClrBundleRoot/samples/cli-arguments" ./echo
rvnc neoclr --project "$PWD/echo/Echo.rvnproj" --no-build-references
neoclr run echo/bin/neoclr/Echo.dll -- 'two words' 'café'
```

Echo prints each argument on its own line. Run `sh scripts/verify-linux-jit-sdk.sh /path/to/neoclr-linux-x64.tar.gz` for the six-argument check and a separate native-entry trace.

This slice covers the default JIT for console applications on glibc x64. Linux AOT publishing, the closed-image host, musl and the Shipping web workload need separate qualification.

## Qualification on 2026-12-31

The build used Rust 1.101.0 on Debian Bookworm x64 with the locked dependencies and the Cargo dev profile with debug symbols disabled. A fresh Ubuntu 24.04.5 x64 container (glibc 2.39, .NET SDK 10.0.405) received only the SDK archive and verification script. Networking was disabled. Both containers used Docker Desktop’s amd64 emulation on an ARM64 Mac.

Raven compiled the unmodified Preview 23 project. The test copied the resulting assembly away from the build outputs, removed the project directory and invoked the installed CLI. Standard output matched all six arguments byte-for-byte, standard error was empty and the process exited successfully. A second invocation produced the same output and reported `MANAGED_ENTRY first native continuation returned`. The installed-launcher regression also passed on Linux x64 and macOS ARM64. This check establishes execution behavior. Native x64 hardware and optimized-build performance remain unmeasured.
