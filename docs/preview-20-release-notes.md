# neoCLR Preview 20

December 20, 2026 · `0.1.0-preview.20` · macOS ARM64 and Windows x64

[Download for macOS ARM64](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.20/neoclr-preview20-osx-arm64.tar.gz) · [Download for Windows x64](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.20/neoclr-preview20-win-x64.tar.gz) · [Installation](https://marinasundstrom.github.io/neoCLR/try/)

Both bundles include the runtime, libraries, samples, Raven SDK
`0.1.20-neoclr.20261220.1` and VS Code extension `0.1.20-neoclr.20261220.3`.
Install the bundled `editor/raven-vscode.vsix`. JIT is the default.
Interpreter execution remains available. The separate macOS build kit
supports selected native publishing scenarios.

## What's new

- **Neo.Web** now ships on both platforms. Define typed HTTP results,
  map returned objects through dependency injection and describe grouped,
  versioned endpoints with fluent metadata. JSON is enabled by default.
  XML input and output are opt-in. See the [web sample](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.20/samples/web).
- **Collections** expose read and mutable materializers. Replace `ToList()`
  with `ToSequence()` or `ToMutableList()`. Use `Inspect` to observe items
  during enumeration and `Index` for index and item pairs.
- **Memory APIs** use `Span<T>` and `ReadOnlySpan<T>` in place of
  `Slice<T>` and `ReadOnlySlice<T>`. Keep `.Slice()` calls. Use
  `System.Ptr<T>` for typed native addresses. IntPtr and UIntPtr remain available.

## Known issues and scope

- If macOS misses documentation or reference updates, set
  `"raven.metadataPolling": true` in VS Code workspace settings. It restarts
  the language server and adds periodic disk activity.
- Neo.Web and [System.Data.Xml](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.20/api-docs/xml.md)
  are experimental. Typed pointer imports have interpreter qualification only.
  PostgreSQL is included on macOS only. Native publishing and concurrent GC
  remain experimental.
- The extension production dependency audit reported zero findings. Seven
  moderate findings remain in build tooling. Companion notice archives
  list updated extension dependencies. Keep them with standalone tool downloads.
- Validation focused on packaged software. The full source suite and
  performance matrix were not rerun for this release. The tag includes
  later packaging and documentation changes. The release manifest identifies
  the exact binary inputs.

[Changelog](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.20/CHANGELOG.md) · [Qualification](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.20/docs/validation/preview20-candidates-20261220/README.md) · [SHA-256 checksums](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.20/SHA256SUMS)
