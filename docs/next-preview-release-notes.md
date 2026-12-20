# Preview 20 candidate notes

[Preview 19](preview-19-release-notes.md) remains the public release.
Preview 20 is in preparation for macOS ARM64 and Windows x64.
There is no publication date. See the [candidate inputs](tracking/toolchain-release.md)
and [Unreleased changelog](../CHANGELOG.md#unreleased).

## Migration highlights

- Build the native libraries and applications with the matching Raven SDK.
  Neo.Web uses conditional access between fallible endpoint metadata
  calls. See the [web demo](../samples/web) for multiline chaining,
  typed HTTP results, result mapping and formatters. JSON is the default.
  XML is opt-in and has [limited mapping support](../api-docs/xml.md).
- Replace Slice and ReadOnlySlice type names with Span and ReadOnlySpan.
  Keep calls to Slice. Use System.Ptr<T> for typed native addresses.
  Typed native imports are qualified on the interpreter only.
- Review [collection materialization](collection-contracts.md#materializing-through-interfaces)
  and choose the read or mutable interface explicitly.

These are development changes. See [validation requirements](next-preview-validation.md)
for the remaining release gates.
