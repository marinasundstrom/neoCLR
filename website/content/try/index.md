# Install neoCLR

Preview 23 runs on **macOS on Apple silicon**. It includes the on-demand JIT, interpreter, native publishing tools, shared framework and Raven compiler. Windows x64 users can download Preview 20. [Preview 23 release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.23).

## 1. Install prerequisites

Install the [.NET 11 SDK and .NET 10 SDK](https://dotnet.microsoft.com/download),
[Python 3](https://www.python.org/downloads/) and [VS Code](https://code.visualstudio.com/).
The Raven compiler and language server require .NET. The neoCLR runtime runs independently.

<a id="install"></a>

## 2. Download and extract

- [Download Preview 23 for macOS ARM64](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.23/neoclr-preview23-osx-arm64.tar.gz)
- [Download Preview 20 for Windows x64](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.20/neoclr-preview20-win-x64.tar.gz)

On macOS, open the extracted `neoclr-native-build-kit` directory. Install `bundle/editor/raven-vscode.vsix` using **Extensions → ⋯ → Install from VSIX…** in VS Code. In the Windows archive, the extension is under `editor/`.

If imported documentation stays stale on macOS, set
`"raven.metadataPolling": true` in VS Code workspace settings.
It adds a periodic scan of local references and documentation.

<a id="run"></a>

## 3. Run a sample

From the extracted macOS kit, compile and run the argument sample.

```sh
export NeoClrBundleRoot="$PWD/bundle"
bundle/sdk/bin/rvnc neoclr --project samples/cli-arguments/Echo.rvnproj
bundle/bin/neoclr run samples/cli-arguments/bin/neoclr/Echo.dll -- "two words" café
```

The program prints `two words` and `café` on separate lines. Add `--interpreter` after `run` to use the interpreter.

To explore the collections sample in VS Code, open `bundle/samples/collections` on macOS or `samples/collections` on Windows. Open `application-order-collections.rvn` and select **Terminal → Run Task → neoCLR: Build and Run (JIT)**. Then [change an order lookup](../raven/#try) and run it again.

[Learn Raven →](../raven/) · [Explore the APIs →](../docs/)

<a id="project"></a>
<a id="explore"></a>

For more CLI examples, follow [Build once, then run or publish](/features/native-compilation/#build-once-then-run-or-publish). It covers JIT and interpreter launches, application arguments and AOT publishing.

## Your project

Start with a copy of a bundled sample folder, under `bundle/samples/` on macOS or `samples/` on Windows. Its `.rvnproj`
file selects the native libraries and its VS Code settings select the bundled compiler.
Keep compiler, runtime, library and extension versions together when updating.

Hover over a type or member to see its signature and available API documentation.
Libraries can supply XML or Markdown documentation beside their assemblies.
Source debugging on neoCLR is not available; use the run task and printed output.

<a id="limits"></a>

## Help and verification

If a build fails, check the first diagnostic and confirm both .NET SDKs are installed
with `dotnet --list-sdks`. If editor symbols are missing, open the sample folder
containing the `.rvnproj` file and reload VS Code after installing the extension.

To check the complete installation, run this optional command from the extracted
bundle root folder (`neoclr-native-build-kit/bundle` on macOS):

```sh
python3 tools/verify-native-bundle.py --report ../acceptance.json
```

On Windows, use `python` in place of `python3`. It compiles and runs the bundled
collections, Tasks, JSON and HTTP examples.

[Release notes and downloads](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.23)
include the exact supported toolchain and limitations.

<a id="development"></a>

<a id="preview-15-capabilities"></a>
<a id="preview-16-capabilities"></a>

## Published bundle capabilities

Both packages passed HTTP and JSON checks. Neo.Web is experimental.
JSON is enabled by default and XML is opt-in. See the [Neo.Web guide](/features/neo-web/).
Runtime-owned suspension and resumption are the default for Raven async code.

The optional PostgreSQL provider is included in the macOS bundle. The Windows
bundle contains the runtime and extension libraries without that provider. Start with the
[PostgreSQL sample](/cases/postgresql/) for local database queries.

For native publishing, follow the
[project build instructions](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.23/docs/native-poc-bundle.md)
with the matching compiler, runtime, libraries and host tools. AOT remains bounded;
JIT package acceptance does not imply every application can be published natively.

[Preview 23 release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.23) ·
[Changelog](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.23/CHANGELOG.md) ·
[Release manifest](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.23/release-manifest.json)
