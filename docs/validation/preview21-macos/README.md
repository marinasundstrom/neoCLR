# Preview 21 macOS ARM64 qualification

The runtime was built from `6b72d114d`. The [Raven SDK and editor](https://github.com/marinasundstrom/raven/commit/92be184023b7c9c7f60c3a2b9ea95473b563436c) share version `0.1.21-neoclr.20261228.1`. Packaging used neoCLR `315125bcd`. The [release manifest](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.21/release-manifest.json) identifies the inputs and the SHA-256 digest of each archive.

- The source archive passed the native distribution smoke checks. The extracted binary bundle passed the stock interpreter acceptance suite. On the default paced JIT, the samples returned their expected output, the server returned 200, 201, 400 and 404 for the four test requests, and the packaged client/server pair passed. JIT qualification allowed additional startup time and explicitly accepted the retention analyzer’s generic Deserialize warning for samples with reflection roots. The stock verifier reports that warning as a failure.
- Compiled Field Notes with the extracted SDK and ran the file-backed Markdown fixture on both engines. Requests covered escaped HTML, page changes, deletions, static GET and HEAD and conditional responses.
- The language server passed the Field Notes macro, hover and incremental edit checks. The VSIX contains 87 server files matching the SDK byte for byte.
- The separate AOT build kit failed its console check on SocketClose. Its HTTP qualification could not run, and the kit is excluded from this release.
- Verified notices for 27 NuGet dependencies and the eight npm packages in the production extension. The compiler includes the patched YamlDotNet 18.1.2 used by RavenDoc.

Windows x64 remains on Preview 20. No Windows Preview 21 asset was published.
