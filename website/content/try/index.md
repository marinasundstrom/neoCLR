# Install neoCLR

Preview 22 is available for **macOS on Apple silicon**. Windows x64 users can download **Preview 20** below. Each archive includes its matching neoCLR runtime, libraries, Raven SDK, VS Code extension and samples.

The default execution engine is the JIT. You can also select the interpreter explicitly.
The Preview 22 macOS bundle includes Raven SDK and extension `0.1.22-neoclr.20261228.1`.
[Preview 22 release notes](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.22/docs/preview-22-release-notes.md).

## 1. Install prerequisites

Install the [.NET 11 SDK and .NET 10 SDK](https://dotnet.microsoft.com/download),
[Python 3](https://www.python.org/downloads/) and [VS Code](https://code.visualstudio.com/).
The Raven compiler and language server require .NET. The neoCLR runtime runs independently.

<a id="install"></a>

## 2. Download and extract

- [Download Preview 22 for macOS ARM64](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.22/neoclr-preview22-osx-arm64.tar.gz)
- [Download Preview 20 for Windows x64](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.20/neoclr-preview20-win-x64.tar.gz)

Extract the archive and keep its folders together.

In VS Code, open **Extensions → ⋯ → Install from VSIX…** and select
`editor/raven-vscode.vsix` from the extracted folder.

If imported documentation stays stale on macOS, set
`"raven.metadataPolling": true` in VS Code workspace settings.
It adds a periodic scan of local references and documentation.

<a id="run"></a>

## 3. Run a sample

In VS Code, choose **File → Open Folder** and open `samples/collections` inside
the extracted folder. Open `application-order-collections.rvn`, then choose
**Terminal → Run Task → neoCLR: Build and Run (JIT)**. Save edits before running again.

The task compiles your Raven code and runs it on neoCLR. Next,
[change an order lookup](../raven/#try) and see which branch of `match`
runs. You can also try the `tasks` and `json` sample folders.

**neoCLR: Build and Run (JIT)** is also the default build task. Preview 22 provides interpreter and JIT execution on macOS ARM64. For the standalone native build kit, use the matching [Preview 20 toolchain](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.20).

[Learn Raven →](../raven/) · [Explore the APIs →](../docs/)

<a id="project"></a>
<a id="explore"></a>

For the current development CLI, follow [Build once, then run or publish](/features/native-compilation/#build-once-then-run-or-publish). It covers JIT and interpreter launches, application arguments and AOT publishing.

## Your project

Start with a copy of a bundled sample folder, kept under `samples/`. Its `.rvnproj`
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
bundle root folder:

```sh
python3 tools/verify-native-bundle.py --report ../acceptance.json
```

On Windows, use `python` in place of `python3`. It compiles and runs the bundled
collections, Tasks, JSON and HTTP examples.

[Release notes and downloads](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.22)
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
[project build instructions](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.22/docs/native-poc-bundle.md)
with the matching compiler, runtime, libraries and host tools. AOT remains bounded;
JIT package acceptance does not imply every application can be published natively.

[Preview 22 release notes](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.22) ·
[Changelog](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.22/CHANGELOG.md) ·
[Qualification results](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.22/docs/validation/preview22-macos/README.md)
