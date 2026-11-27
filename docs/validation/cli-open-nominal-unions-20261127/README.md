# Scoped nominal union alternatives (2026-11-27)

**Follow-up:** The import rejection was traced to neoCLR metadata facade admission and
[fixed separately](../cli-authored-union-imports-20261127/README.md). The runner here
retains pre-fix expectations as historical evidence; use the follow-up runner now.

The baseline Native Raven `Payload<T> | int` consumer returned 42 in both engines;
ExtendedCli rejected writing because it required closed nominal constituents.
This slice removes that persistence gap without changing existing type semantics.

Ordinary CLI GENERICINST arguments retain VAR/MVAR under the existing union TypeSpec
tag. The C# reader/writer admits scoped nominal alternatives; actual declaration and
use-site scope validation remains mandatory. No new carrier, tag, opcode or runtime
representation is introduced. This reuses CLI generic scope conventions inside the
neoCLR structural extension; ordinary .NET has no structural union signature tag.
The existing Object/ValueType hierarchy is preserved.

Host tests cover class and struct constructions, method/type scopes, union locals,
cast operands, exact snapshots, unscoped authoring rejection and malformed MVAR1 with
only MVAR0 declared. Open structural method bounds remain rejected; intersections
retain their closed-reference restriction. Bare parameter union alternatives remain
outside this profile. No new Self/nullability behavior is introduced.

The Raven sample forwards through both method-generic and declaring-type-generic
methods before pattern extraction. The runner checks Native/ExtendedCli in interpreter
and JIT, plus a .NET source control. An importing generic-function consumer is retained
as a compiler integration probe: both formats must report the existing unsupported
authored-function-signature failure, rather than count it as execution coverage.

Run `python3 docs/validation/cli-open-nominal-unions-20261127/run.py` after building the
metadata test tool. It synchronizes the metadata DLL beside Raven; Runtime Contract
configuration is copied from the prior qualified function-union project. Commands,
results and binary hashes are recorded. Core/host binaries are reused; runtime code
has not changed in this slice. `baseline.json` and `baseline-execution.json` preserve
the original failure and Native execution evidence.

Compiler source, Runtime Contracts and output defaults are unchanged. The reader/writer
owns this persistence fix; generic import admission remains compiler integration work.
Full-library/default-format/handoff gates and broader structural qualification remain open.

## Recorded outcomes

`results.json` records 13 expected outcomes: 11 successful compilation/test/execution
steps and two expected generic-import rejections. All four neoCLR executions and the
.NET execution return 42. `HostFinal.log` also includes the final open-reference-bound
rejection check. The focused `--extended-function-unions` and
`--extended-constructed-structural-constraints` regressions pass; API fingerprint
validation passes. No Rust source changes or rebuild were required.
