# Install neoCLR

Use the Preview 26 SDK to compile a Raven application and run it with the JIT or interpreter. Install the [.NET 10 SDK](https://dotnet.microsoft.com/download/dotnet/10.0) for the Raven compiler. Compiled applications run on neoCLR.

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

All three SDKs include the PostgreSQL provider. The [Shipping sample](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.26/samples/web/shipping#run-with-docker-compose) pins the Preview 24 Linux x64 SDK in its Docker Compose example. Request a quote for a 2.5 kg parcel to Sweden to see **SEK 120.00**.

[Learn Raven →](../raven/) · [Preview 26 release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.26)
