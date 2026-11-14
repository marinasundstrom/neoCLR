# Raven floating comparison branches

`Branches.dll` is extended CLI output of `samples/metadata-forwarding/FloatingBranches.rvn`.
`native/Branches.dll` is the native baseline compiled by the preceding compiler.
Both images retain their original identities and execute unchanged in both engines.

`bodies.json` records actual method code offsets/lengths from the C# test mode
`--comparison-branch-report`. Rust decodes these bytes to assert direct comparison
branches; C# also verifies byte-exact declaration snapshot round-tripping.

Reproduction, revisions, hashes and results: `docs/validation/cli-floating-branches-20261114/`.
