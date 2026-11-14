# CLI branch fixtures

`Branches.dll` is extended CLI output from the Raven sample
`samples/metadata-forwarding/Branches.rvn`; `native/Branches.dll` is its native
baseline. Both retain their generated identities and execute unchanged in both
engines through the shared harness in `tests/support/cli_branches.rs`.

`flow.dll` and `flow-report.json` come from the C# metadata test mode
`--extended-branches`. Rust tests replace its body bytes to exercise short branches,
joins, local assignment, malformed operands and unreachable instructions.
`authored-branches.dll` is the C# writer's long-branch diamond and round-trip fixture.
Its distinct filename avoids collision with Raven's output on case-insensitive disks.

See `docs/validation/cli-branches-20261114/` for reproduction, checks and hashes.
