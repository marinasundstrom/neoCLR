# Preview 20 candidate evidence — 2026-12-20

## Released packages

[Release notes](../../preview-20-release-notes.md) describe known issues.
The published [release manifest](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.20/release-manifest.json)
supersedes the local candidate manifest. The seven qualified archives
below are unchanged. Companion notices update the editor inventory
for semver and brace-expansion. Both license texts are byte-identical
to the bundled copies.
Both archives retain Raven SDK `0.1.20-neoclr.20261220.1` from
`afe025c10eb9a03becb9aa4e0bddf3c9c970c601` and now include editor
`0.1.20-neoclr.20261220.3` from Raven main
`b8e64c8f78c7341d16506468454ac76e7e58949c`.

- neoCLR `8258b06f5` refreshed the editor using the original SDK for
  each platform. Local checks verified 3,166 macOS and 3,161 Windows
  catalog entries. Only the VSIX and provenance changed in each file
  catalog. The two extensions contain identical JavaScript. All bundled
  language server files match their corresponding SDK. Production npm
  audits reported zero findings. Seven moderate packaging findings remain.
- Both extracted extensions passed 28 VS Code checks, inlay hints and
  two rounds of ten configuration invalidation and recovery cycles.
  On macOS, directory events were missing even outside Raven. Enabling
  `raven.metadataPolling` in the generated acceptance workspace made
  Markdown hover refresh, XML fallback after deletion, library replacement
  and project diagnostics work. Polling is off by default and adds periodic
  local I/O. See the [extension guide](https://github.com/marinasundstrom/raven/blob/b8e64c8f78c7341d16506468454ac76e7e58949c/src/Raven.VSCode/README.md#refreshing-references-and-documentation).
- macOS passed extracted interpreter and default JIT verification including
  live HTTP/JSON. The separate build kit at `82027aef0` contains the same
  updated VSIX. Its HTTP test originally tried to rebuild the missing file
  watcher provider. Packaging its static library and header restored
  standalone console and HTTP builds without Cargo. The verifier also
  rejected modified provider and header inputs.
- [Windows qualification](https://github.com/marinasundstrom/neoCLR/actions/runs/50608535585)
  used ordinary file events. The refreshed archive passed samples, file
  watching, configuration reload, editor tests, GC, 24 async, three JSON
  and 132 HTTP header cases. GitHub Actions was restored to disabled.

### Qualified archive SHA-256 values

```text
19812228ed07f5ae2914ed49c1b95910f83c52e11b4afe97a28e0a9062e472f9  neoclr-native-build-kit-osx-arm64.tar.gz
371afdba31b5f0f95d3db4630887785cdf1198a981d204c08ef200811ae2c9a2  neoclr-preview20-osx-arm64.tar.gz
83dc00904a48a9ab4d24559ab0f16021a9a3e1b33ebb601a2c89a8e47494008f  neoclr-preview20-win-x64.tar.gz
ddd6c0a6484fbf59394d699eecb6080396f0456ac7a0baf135a2019f25671edd  raven-0.1.20-neoclr.20261220.3-osx-arm64.vsix
dedb6354e699150db14efe2a157c60f2584a4bf65951fcb79ef824a1c22c4489  raven-0.1.20-neoclr.20261220.3-win-x64.vsix
40ca05e61c638f5d8a0d1ef991619fab2281dc233ff50205e181927519cdb338  raven-sdk-0.1.20-neoclr.20261220.1-osx-arm64.tar.gz
bbeea2f9af50b2307b662aae4f533f5db1ed432b911134e0778c83d3690293c8  raven-sdk-0.1.20-neoclr.20261220.1-win-x64.zip
```

## Original candidate history

The following checks and earlier hashes describe the original archives
with the `.1` editor and the intermediate standalone `.2` builds.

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

These rechecks used the original Windows archive listed below. After pinning the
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

## Intermediate standalone editor rebuilds

These standalone VSIX builds use Raven main `b66f62904` with updated
npm dependencies. The original runtime archives retain their initial
`.1` editors. The updated archives above supersede these builds.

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
Node watcher also received no events.

The initial Windows workflow exercised the original editor. SHA-256 values for the separate rebuilds follow.

```text
2cc2c9595ebc2bd91e6295b59e2622cfae70f4df698207382ae72bfd0c0ede09  raven-0.1.20-neoclr.20261220.2-osx-arm64.vsix
1658abfe169a214c03fc992202090eae25a93dfc0544a1ce3a9f081234096651  raven-0.1.20-neoclr.20261220.2-win-x64.vsix
```

## Deployment

[Pages](https://github.com/marinasundstrom/neoCLR/actions/runs/50566753925)
deployed `e5c534df1`. The homepage, Neo.Web feature and guide, and
EndpointBuilder reference returned HTTP 200. GitHub Actions was restored
to disabled after the authorized workflows.

## Original candidate SHA-256 values

```text
06e57147d893dae80228c19d2c975ada87eb967e3b1523030dbf3dfc8113ab0f  neoclr-native-build-kit-osx-arm64.tar.gz
310813b3d27d414cb9f3134f1bc36a190b4627e3b1331996d88de2053a7004ce  neoclr-preview20-osx-arm64.tar.gz
ec5977c6a53971feaa8d545d6da7cadd1da7e8cb028e43f94f7a2cfd19b9aaf7  neoclr-preview20-win-x64.tar.gz
fc01a1ff8ac68a671fac783906934f7593e19e9fb3ecfe07359e66bb7fca9e47  raven-0.1.20-neoclr.20261220.1-osx-arm64.vsix
2d4301b91249ce02ffc1fd8b92f809881c02a408142853a06012152bc266f221  raven-0.1.20-neoclr.20261220.1-win-x64.vsix
40ca05e61c638f5d8a0d1ef991619fab2281dc233ff50205e181927519cdb338  raven-sdk-0.1.20-neoclr.20261220.1-osx-arm64.tar.gz
bbeea2f9af50b2307b662aae4f533f5db1ed432b911134e0778c83d3690293c8  raven-sdk-0.1.20-neoclr.20261220.1-win-x64.zip
```
