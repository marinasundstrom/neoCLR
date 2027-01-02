# Install neoCLR

Use the Preview 26 SDK to compile Raven applications. What you install depends on whether you develop the application or run it.

| Task | What you need |
| --- | --- |
| Compile Raven source with Preview 26 | The neoCLR SDK and the [.NET 10 SDK](https://dotnet.microsoft.com/download/dotnet/10.0) for the bundled Raven compiler. |
| Edit Raven in VS Code | The matching Raven extension and the [.NET 11 runtime](https://dotnet.microsoft.com/download/dotnet/11.0) for its language server. |
| Run a compiled neoCLR assembly | The matching neoCLR runtime and the application's files. No .NET installation is required. |
| Run a published native executable | The target OS and architecture. The executable includes its runtime support and needs no separate neoCLR or .NET installation. |

Raven also builds its compiler for .NET 11. Bootstrapping Raven and moving its development tools onto neoCLR are ongoing efforts.

<a id="install"></a>

## Download your SDK

| Platform | Download | Extracted directory |
| --- | --- | --- |
| macOS on Apple silicon | [macOS ARM64 SDK](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.26/neoclr-preview26-osx-arm64.tar.gz) | `neoclr-native-build-kit` |
| GNU/Linux x64 (glibc) | [Linux x64 SDK](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.26/neoclr-preview26-linux-x64.tar.gz) | `neoclr-linux-x64` |
| Windows x64 | [Windows x64 SDK](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.26/neoclr-preview26-win-x64.tar.gz) | `neoclr-win-x64` |

Extract the archive into a new directory. You can verify your download against the [SHA-256 checksums](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.26/SHA256SUMS).

<a id="project"></a>
<a id="development"></a>

## Set up your shell

Preview 26 includes the `neo` command used below. To select an SDK with `neo sdk use` and update the CLI independently with `neo self update`, follow [Install the standalone Neo CLI](../raven/neo-cli.md).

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

## Run Echo with Preview 26

From the extracted directory, open the bundled Echo project and pass two arguments to it:

```sh
cd samples/cli-arguments
neo run -- "two words" café
```

Echo prints one argument per line:

```text
two words
café
```

Run `neo run --interpreter -- "two words" café` to check the same program with the interpreter. To build once and run the compiled application again:

```sh
neo build
neo bin/neoclr/Echo.dll -- encore
```

To distribute Echo as a native executable, follow [Build once, then run or publish](/features/native-compilation/#build-once-then-run-or-publish). To start your own project, follow [Use a library in a Raven application](../raven/project-references.md).

<a id="explore"></a>
<a id="limits"></a>
<a id="preview-15-capabilities"></a>
<a id="preview-16-capabilities"></a>

## Try a web application

[Run and publish Shipping](/features/native-compilation/#run-and-publish-shipping) to serve a parcel quote on the JIT, then compile the same app into a native HTTP server. The PostgreSQL provider comes with all three SDKs.

[Learn Raven →](../raven/) · [Preview 26 release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.26)
