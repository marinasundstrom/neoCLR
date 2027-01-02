# Install the standalone Neo CLI

The standalone `neo` command lets you build, run and publish Raven applications with an SDK you select. Install the CLI once and switch SDKs as projects need them. If you already use the command bundled with Preview 26, you can continue using it to build and run apps.

`neo build` produces a managed assembly, such as `Echo.dll`, containing neoIL and metadata. `neo run` starts the app with the JIT, which compiles methods to machine code as they are needed. To produce a native executable for a particular processor and operating system ahead of time, use `neo publish`.

## Install the command

Download the CLI 0.3.0 binary for your machine. The installer and updater use Python 3.9 or later (`python3` on macOS and Linux, `python` on Windows).

| Platform | Download |
| --- | --- |
| macOS ARM64 | [neo-cli-osx-arm64](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.3.0/neo-cli-osx-arm64) |
| Linux x64 | [neo-cli-linux-x64](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.3.0/neo-cli-linux-x64) |
| Windows x64 | [neo-cli-win-x64.exe](https://github.com/marinasundstrom/neoCLR/releases/download/neo-cli-v0.3.0/neo-cli-win-x64.exe) |

Open a terminal in the download directory. On **macOS**, run the following commands. On **Linux**, use `neo-cli-linux-x64` in the first two commands.

```sh
chmod +x ./neo-cli-osx-arm64
./neo-cli-osx-arm64 self update --version 0.3.0
export PATH="$HOME/.neo/bin:$PATH"
neo --version
```

On **Windows**, use PowerShell:

```powershell
.\neo-cli-win-x64.exe self update --version 0.3.0
$env:Path = "$HOME\.neo\bin;$env:Path"
neo --version
```

You should see `neo 0.3.0`. Keep the printed bin directory first on PATH in future terminals, ahead of any SDK's `bin` directory. Add it to your shell profile or Windows user PATH.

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

## Check your installation

With the development CLI, run `neo sdk doctor` after installing an SDK or switching versions. It shows which SDK was selected and checks that the host and compiler start, that Python and a .NET SDK are available, and that the class library files are present.

```sh
neo sdk doctor
neo --sdk /path/to/sdk sdk doctor
```

The second command checks another installation without changing your selection. A failed check returns a nonzero exit code. If a warning says a file differs from the release manifest and you did not replace it yourself, reinstall from the release archive.

## Update the CLI

```sh
neo self update
neo --version
```

The updater installs the latest stable standalone CLI for your platform and preserves your SDK selection. To upgrade the compiler, runtime or framework libraries, extract the newer SDK and select it with `neo sdk use`.
