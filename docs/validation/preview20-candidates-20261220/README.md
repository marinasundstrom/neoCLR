# Preview 20 candidate evidence — 2026-12-20

Both archives contain Raven SDK and editor `0.1.20-neoclr.20261220.1`
from Raven main `afe025c10eb9a03becb9aa4e0bddf3c9c970c601`.
The SDK and VSIX language servers matched on each platform.
Public release is on hold. Preview 19 remains the download target.

## Packaged checks

- macOS ARM64 at `e8ae3db10` used 20 libraries from `e5c534df1`,
  including Neo.Web and PostgreSQL. Extracted interpreter and default JIT
  sample checks passed, including live HTTP/JSON. WebDemo listed identical
  endpoints on both engines. See [fluent builder checks](../web-chain-20261220/README.md).
- Windows x64 at `856827ac3` reused [staged inputs](https://github.com/marinasundstrom/neoCLR/actions/runs/50569238515)
  from `515a8b740` with 19 libraries including Neo.Web. The
  [qualification run](https://github.com/marinasundstrom/neoCLR/actions/runs/50571115331)
  passed default JIT samples including live HTTP/JSON, file watching and
  configuration reload. Local verification covered 3,161 archive files.
  All 208 bundled SDK tool files matched the standalone ZIP byte for byte.

## Initial Windows failure

Windows VS Code installed the VSIX and ran the broad sample with exact
output. The configured build task then returned 0 instead of 1 after the
test edited Probe.rvn to call `EditorApi.Missing()`. The test stopped
before checking preservation of the prior artifact. Later editor, GC
and runtime/SDK checks were skipped in that run. A direct macOS packaged CLI
control accepted VersionOne and rejected Missing with RAV0117 and exit 1.

## Windows rechecks

All rechecks used the Windows archive listed below. After pinning the
editor tab and verifying the saved source, the [first recheck](https://github.com/marinasundstrom/neoCLR/actions/runs/50602601798)
passed 28 editor checks, including invalid build exit 1 and preservation
of the previous assembly. Inlay hints and both configuration runs passed.
The original editor failure's cause remains unconfirmed.

The Windows console backend rejected an unsupported file-output flag.
After removing it for that profile, the [second recheck](https://github.com/marinasundstrom/neoCLR/actions/runs/50604189860)
passed the editor again and exposed a separate dependency on SocketClose
in async cleanup. The same failure reproduced on macOS. Qualify cleanup
with the HTTP profile because disposable dispatch retains networking code.
The state-machine controls retain the console profile. Both cleanup and
the explicit state-machine control passed locally under AOT, interpreter
and JIT. Ten focused build and async validator tests passed.

The [focused runtime run](https://github.com/marinasundstrom/neoCLR/actions/runs/50606366249)
at `f84e86588` verified the archive SHA-256 before extraction and passed
GC, eight async cases, JSON and 44 HTTP header cases across the applicable
modes. Async, JSON and headers each ran under AOT, interpreter and JIT.
This run reused earlier editor, sample, watcher and reload evidence.
Actions was restored to disabled.

## Standalone editor rebuilds and open checks

These standalone VSIX builds use Raven main `b66f62904` with updated
npm dependencies. The original runtime archives retain their initial
`.1` editors. Rebuild and requalify the full packages before promotion.

The original minified JavaScript was reproduced byte for byte with esbuild.
Its input report showed both semver and brace-expansion contributing code.
The updated lockfile passed a clean install, TypeScript checking, production
bundling and VSIX packaging. The production audit reported zero findings.
The full audit reported seven moderate packaging dependency findings.
Neither result establishes exploitability.

Compared to each matching original VSIX, the only changed entries are
the manifest, package.json and extension.js. All 96 paths match and
all language server bytes are unchanged. Both files were packaged on
macOS with their respective SDK language servers.

The focused macOS VS Code 1.148.0 build test passed with both editors.
It saved a call to a missing member, verified the source on disk, observed
exit 1, checked the prior assembly hash and restored the valid probe.
The full macOS test timed out waiting for a Markdown edit to update hover.
An independent VS Code workspace without Raven observed zero file events
for Markdown create, change and delete operations. A separate recursive
Node watcher also received no events. Retest on a functioning watcher host.

The Windows workflow exercised the original editor. Requalify the new
Windows VSIX before promotion. SHA-256 values for the separate rebuilds follow.

```text
2cc2c9595ebc2bd91e6295b59e2622cfae70f4df698207382ae72bfd0c0ede09  raven-0.1.20-neoclr.20261220.2-osx-arm64.vsix
1658abfe169a214c03fc992202090eae25a93dfc0544a1ce3a9f081234096651  raven-0.1.20-neoclr.20261220.2-win-x64.vsix
```

## Deployment

[Pages](https://github.com/marinasundstrom/neoCLR/actions/runs/50566753925)
deployed `e5c534df1`. The homepage, Neo.Web feature and guide, and
EndpointBuilder reference returned HTTP 200. GitHub Actions was restored
to disabled after the authorized workflows.

## Local candidate SHA-256 values

```text
06e57147d893dae80228c19d2c975ada87eb967e3b1523030dbf3dfc8113ab0f  neoclr-native-build-kit-osx-arm64.tar.gz
310813b3d27d414cb9f3134f1bc36a190b4627e3b1331996d88de2053a7004ce  neoclr-preview20-osx-arm64.tar.gz
ec5977c6a53971feaa8d545d6da7cadd1da7e8cb028e43f94f7a2cfd19b9aaf7  neoclr-preview20-win-x64.tar.gz
fc01a1ff8ac68a671fac783906934f7593e19e9fb3ecfe07359e66bb7fca9e47  raven-0.1.20-neoclr.20261220.1-osx-arm64.vsix
2d4301b91249ce02ffc1fd8b92f809881c02a408142853a06012152bc266f221  raven-0.1.20-neoclr.20261220.1-win-x64.vsix
40ca05e61c638f5d8a0d1ef991619fab2281dc233ff50205e181927519cdb338  raven-sdk-0.1.20-neoclr.20261220.1-osx-arm64.tar.gz
bbeea2f9af50b2307b662aae4f533f5db1ed432b911134e0778c83d3690293c8  raven-sdk-0.1.20-neoclr.20261220.1-win-x64.zip
```
