# neoCLR Preview 21

December 28, 2026 · `0.1.0-preview.21` · macOS ARM64

[Download the macOS ARM64 bundle](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.21/neoclr-preview21-osx-arm64.tar.gz) · [Installation](https://marinasundstrom.github.io/neoCLR/try/) · [Checksums](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.21/SHA256SUMS)

The bundle includes the runtime, class libraries, Raven SDK and VS Code extension. Use the SDK and editor from the same archive. The packaged JIT uses paced collection. Windows users can continue with [Preview 20](https://github.com/marinasundstrom/neoCLR/releases/tag/v0.1.0-preview.20).

## Highlights

- **Neo.Web** serves static files with ETag and Last-Modified validation, negotiates JSON and opt-in XML, generates OpenAPI documents from endpoint descriptors, and can select a request culture from Accept-Language. The [Field Notes sample](https://github.com/marinasundstrom/neoCLR/tree/v0.1.0-preview.21/samples/web/html) serves file-backed Markdown as HTML and uses a Raven macro for its post list.
- **Raven and the core library** use associated types to express relationships across interfaces. `Parsable` gives a generic reader access to the implementing type’s `ParseError`. `Result` and `Optional` bind the propagation protocol’s `Output` and `Residual` by name.
- **Collections and formatting** include immutable and frozen collections and a UTF-8 writer for composable, culture-aware formatters. Use `ToArrayList()` when materializing a mutable list, and `ToHashMap()` or `ToHashSet()` when you need a concrete hash collection.

## Updating

Rebuild native libraries and applications with the matching compiler and core. Source using older propagation and parsing contracts may need to change. Field Notes compiles its macro with the .NET-hosted Raven compiler and executes the generated page code on neoCLR.

## Scope

The macOS ARM64 archive is qualified on the interpreter and JIT. The standalone AOT build kit is withheld. Its console qualification failed when the native compiler encountered the SocketClose runtime binding. Use the interpreter or JIT with this release. Windows Preview 21 qualification is deferred. If reference documentation in VS Code becomes stale on macOS, enable `raven.metadataPolling` in the workspace.

Cold JIT startup on macOS ARM64 can take several minutes. During qualification, the JSON sample exceeded the bundle verifier’s three-minute timeout. The bundled JIT verifier can also flag a generic `JsonSerializer.Deserialize` retention warning after the HTTP sample returns its expected responses. See the qualification record for the checks used on this release.

[Package qualification](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.21/docs/validation/preview21-macos/README.md) · [Changelog](https://github.com/marinasundstrom/neoCLR/blob/v0.1.0-preview.21/CHANGELOG.md)
