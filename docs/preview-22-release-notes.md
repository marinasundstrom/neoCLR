# neoCLR Preview 22

December 28, 2026 · macOS ARM64

[Download the macOS ARM64 SDK bundle](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.22/neoclr-preview22-osx-arm64.tar.gz) · [SHA-256 checksums](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.22/SHA256SUMS)

Extract the bundle and install `editor/raven-vscode.vsix` in VS Code. Set `NeoClrBundleRoot` to the extracted `neoclr-native-poc` directory to build the included macro samples. The runtime defaults to the JIT. The compiler and language server run on .NET and require the [.NET SDKs listed in the install guide](https://marinasundstrom.github.io/neoCLR/try/).

## Changes since Preview 21

- **Author queries and literals in Raven.** `query!` expands an in-memory query into deferred collection operations. `json!` and `xml!` construct nodes and accept value splices. The PostgreSQL `sql!` prototype checks supported SELECT syntax and binds interpolation holes as parameters. See `samples/query-macro`, `samples/json-macro`, `samples/xml-macro` and `samples/postgresql-people` in the bundle.
- **Measure elapsed time.** Use `System.Diagnostics.Stopwatch` for monotonic timing or `stopwatch!` to print the elapsed duration of a block.
- **Handle XML construction failures.** Element creation with content returns the sealed `XmlConstructionError` family. `XmlNamespace.Create(uri)` and `GetName(localName)` let handwritten XML reuse the same namespace.
- **Use terminal control flow.** `Panic(string)` now returns `!`. Rebuild native callers against the matched core. The Raven editor also lets you enable propagation hints independently.

Preview 22 ships the macOS ARM64 interpreter, JIT, standard and Neo libraries, matching Raven SDK and VS Code extension. Windows x64 users can continue with [Preview 20](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.20). The standalone AOT kit is outside this package. Integer range refinements remain on the [experiment branch](https://github.com/marinasundstrom/neoCLR/tree/experiment/int32-range-refinements).

[Qualification](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.22/docs/validation/preview22-macos/README.md)
