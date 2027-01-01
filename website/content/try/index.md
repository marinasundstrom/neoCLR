# Install neoCLR

Use the Preview 25 SDK to compile a Raven application and run it with the JIT or interpreter. Install the [.NET 10 SDK](https://dotnet.microsoft.com/download/dotnet/10.0) for the Raven compiler. Compiled applications run on neoCLR.

<a id="install"></a>

## Download your SDK

| Platform | Download | Extracted directory |
| --- | --- | --- |
| macOS on Apple silicon | [macOS ARM64 SDK](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.25/neoclr-preview25-osx-arm64.tar.gz) | `neoclr-native-build-kit` |
| GNU/Linux x64 (glibc) | [Linux x64 SDK](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.25/neoclr-preview25-linux-x64.tar.gz) | `neoclr-linux-x64` |
| Windows x64 | [Windows x64 SDK](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.25/neoclr-preview25-win-x64.tar.gz) | `neoclr-win-x64` |

Extract the archive into a new directory. You can verify your download against the [SHA-256 checksums](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.25/SHA256SUMS).

<a id="project"></a>
<a id="development"></a>

## Set up your shell

Open a terminal in the extracted directory listed above. On macOS, run:

```sh
export NeoClrBundleRoot="$PWD/bundle"
export PATH="$NeoClrBundleRoot/bin:$NeoClrBundleRoot/sdk/bin:$PATH"
```

On Linux, run:

```sh
export NeoClrBundleRoot="$PWD"
export PATH="$NeoClrBundleRoot/bin:$NeoClrBundleRoot/sdk/bin:$PATH"
```

On Windows, use PowerShell:

```powershell
$env:NeoClrBundleRoot = $PWD.Path
$env:Path = "$env:NeoClrBundleRoot/bin;$env:NeoClrBundleRoot/sdk/bin;$env:Path"
```

<a id="run"></a>
<a id="run-your-first-program"></a>

## Run Echo with Preview 25

From the same directory, compile the bundled Echo project, then pass two arguments after `--`:

```sh
rvnc neoclr --project samples/cli-arguments/Echo.rvnproj --no-build-references
neoclr run samples/cli-arguments/bin/neoclr/Echo.dll -- "two words" café
```

The JIT runs the application and prints:

```text
two words
café
```

To start your own project, follow [Use a library in a Raven application](../raven/project-references.md).

Add `--interpreter` immediately after `run` to run the same assembly with the interpreter. The macOS kit also supports [publishing a native console executable](/features/native-compilation/#build-once-then-run-or-publish).

## Start a development SDK project

Put the SDK's `bin` directory on your path. Follow [Create a project with raven.toml](/raven/#shipping-project) to run Shipping and see `201`. The `neo` command finds the compiler and libraries in its own SDK.

## Run Echo with the development SDK

If you have the development SDK’s `bin` directory on your path, open the bundled `samples/cli-arguments` directory. Run the project and pass two arguments to Echo:

```sh
neo run -- "two words" café
```

Echo prints `two words` and `café` on separate lines. To build once and run the compiled application again with a different argument:

```sh
neo build
neo bin/neoclr/Echo.dll -- encore
```

This time Echo prints `encore`. For an app with dependencies, see [Create a Raven app and reference libraries](../raven/project-references.md).

<a id="explore"></a>
<a id="limits"></a>
<a id="preview-15-capabilities"></a>
<a id="preview-16-capabilities"></a>

## Try a web application

All three SDKs include the PostgreSQL provider. The [Shipping sample](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.25/samples/web/shipping#run-with-docker-compose) pins the Preview 24 Linux x64 SDK in its Docker Compose example. Request a quote for a 2.5 kg parcel to Sweden to see **SEK 120.00**.

[Learn Raven →](../raven/) · [Preview 25 release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.25)
