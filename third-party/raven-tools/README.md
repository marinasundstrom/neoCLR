# Experimental Raven toolchain attribution

These notices accompany the Raven compiler bridge, SDK and language server and the
VS Code extension JavaScript shipped with neoCLR. They supplement Raven's own MIT
license and upstream THIRD-PARTY-NOTICES.txt; they do not replace those files.

Preview 22 uses Raven revision `3a8af4092455eb76aa8f3e615487885b5fc2be58`.
The SDK notice inventory covers its NuGet package dependencies. The npm
inventory follows the production esbuild input graph for the packaged extension.
Framework-provided .NET assemblies are external prerequisites, not bundled here.

`manifest.json` records declared licenses, package versions, preserved text hashes
and their sources. Texts come from the restored package where supplied; otherwise
from the upstream repository commit recorded in its NuGet specification. Mono.Cecil
uses its upstream 0.11.6 tag because its package omits the repository commit.

Ship this directory with the runtime bundle and as a companion attribution archive
when distributing the separate SDK/VSIX. Their existing package layouts omit some of
these notices. Retain neoCLR's root notices and third-party tree for the Rust runtime.
A changed dependency graph must be reviewed and this inventory updated before release.

Raven's own MIT license and upstream notices are preserved under
[`upstream/raven`](upstream/raven/source.json), with exact source revision and text
hashes. Native bundle notice refresh includes these files alongside the dependency
notices. Separate SDK/VSIX assets still require their companion attribution archive.
