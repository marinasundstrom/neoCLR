# Install the standalone Neo CLI

The standalone `neo` command lets you build, run and publish Raven applications with an SDK you select. Install the CLI once and switch SDKs as projects need them. If you already use the command bundled with Preview 26, you can continue using it to build and run apps.

## Install the command

Download the CLI 0.2.1 binary for your machine. The installer and updater use Python 3.9 or later (`python3` on macOS and Linux, `python` on Windows).

| Platform | Download |
| --- | --- |
| macOS ARM64 | [neo-cli-osx-arm64](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.2.1/neo-cli-osx-arm64) |
| Linux x64 | [neo-cli-linux-x64](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.2.1/neo-cli-linux-x64) |
| Windows x64 | [neo-cli-win-x64.exe](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.2.1/neo-cli-win-x64.exe) |

Open a terminal in the download directory. On **macOS**, run the following commands. On **Linux**, use `neo-cli-linux-x64` in the first two commands.

```sh
chmod +x ./neo-cli-osx-arm64
./neo-cli-osx-arm64 self update --version 0.2.1
export PATH="$HOME/.neo/bin:$PATH"
neo --version
```

On **Windows**, use PowerShell:

```powershell
.\neo-cli-win-x64.exe self update --version 0.2.1
$env:Path = "$HOME\.neo\bin;$env:Path"
neo --version
```

You should see `neo 0.2.1`. Keep the printed bin directory first on PATH in future terminals, ahead of any SDK's `bin` directory. Add it to your shell profile or Windows user PATH.

<a id="select-an-sdk-and-run-echo"></a>

## Select an SDK

[Download and extract a neoCLR SDK](../try/index.md#install). From the extracted directory, select it once. On macOS, the SDK root is the inner `bundle` directory:

```sh
neo sdk use "$PWD/bundle"
```

On Linux, use `neo sdk use "$PWD"`. In Windows PowerShell, use `neo sdk use $PWD.Path`. The command prints the selected SDK's full path.

If you previously set `NeoClrBundleRoot`, clear it to use the saved selection. Run `unset NeoClrBundleRoot` in a POSIX shell or `Remove-Item Env:NeoClrBundleRoot -ErrorAction SilentlyContinue` in PowerShell.

Run `neo sdk info` to see the selected SDK directory and the selection rule. After the commands above, expect `Selected by: neo sdk use`. For one command, you can select another SDK with `neo --sdk /path/to/sdk run`.

<a id="create-an-application"></a>

From here, [run the bundled Echo sample](../try/#run) or [create your own app with `neo init`](structuring-a-project.md#create-your-first-app).

## Update the CLI

```sh
neo self update
neo --version
```

The updater installs the latest stable standalone CLI for your platform and preserves your SDK selection. To upgrade the compiler, runtime or framework libraries, extract the newer SDK and select it with `neo sdk use`.
