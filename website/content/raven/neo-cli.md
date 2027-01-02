# Install the standalone Neo CLI

The standalone `neo` command lets you build, run and publish Raven applications with an SDK you select. Install the CLI once and switch SDKs as projects need them. If you already use the command bundled with Preview 26, you can continue using it to build and run apps.

## Install the command

Download the CLI 0.2.0 binary for your machine. The installer and updater use Python 3.9 or later (`python3` on macOS and Linux, `python` on Windows).

| Platform | Download |
| --- | --- |
| macOS ARM64 | [neo-cli-osx-arm64](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.2.0/neo-cli-osx-arm64) |
| Linux x64 | [neo-cli-linux-x64](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.2.0/neo-cli-linux-x64) |
| Windows x64 | [neo-cli-win-x64.exe](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.2.0/neo-cli-win-x64.exe) |

Open a terminal in the download directory. On **macOS**, run the following commands. On **Linux**, use `neo-cli-linux-x64` in the first two commands.

```sh
chmod +x ./neo-cli-osx-arm64
./neo-cli-osx-arm64 self update --version 0.2.0
export PATH="$HOME/.neo/bin:$PATH"
neo --version
```

On **Windows**, use PowerShell:

```powershell
.\neo-cli-win-x64.exe self update --version 0.2.0
$env:Path = "$HOME\.neo\bin;$env:Path"
neo --version
```

You should see `neo 0.2.0`. Keep the printed bin directory first on PATH in future terminals, ahead of any SDK's `bin` directory. Add it to your shell profile or Windows user PATH.

## Select an SDK and run Echo

[Download and extract a neoCLR SDK](../try/index.md#install). From the extracted directory, select it once. On macOS, the SDK root is the inner `bundle` directory:

```sh
neo sdk use "$PWD/bundle"
```

On Linux, use `neo sdk use "$PWD"`. In Windows PowerShell, use `neo sdk use $PWD.Path`. The command prints the selected SDK's full path.

If you previously set `NeoClrBundleRoot`, clear it to use the saved selection. Run `unset NeoClrBundleRoot` in a POSIX shell or `Remove-Item Env:NeoClrBundleRoot -ErrorAction SilentlyContinue` in PowerShell.

From the same extracted directory, run the bundled sample:

```sh
cd samples/cli-arguments
neo run -- "two words" café
```

Echo prints `two words` and `café` on separate lines. For a one-off SDK choice, use `neo --sdk /path/to/sdk run`. Run `neo sdk info` to see which SDK the CLI found and why it selected that directory.

## Create an application

From a new project directory, create and run an app:

```sh
neo init
neo run
```

The app prints `Hello, Neo!`. Use `neo init --interactive` to choose a project name, version and whether to include a starter test. [See the project layout](structuring-a-project.md).

## Update the CLI

```sh
neo self update
neo --version
```

The updater installs the latest stable standalone CLI for your platform and preserves your SDK selection. To upgrade the compiler, runtime or framework libraries, extract the newer SDK and select it with `neo sdk use`.
