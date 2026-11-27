# Generic function tuple imports (2026-11-27)

The baseline local Raven consumer returns 42 in Native/ExtendedCli and both engines.
Its generic cross-assembly call fails with `tuple import requires a nongeneric native
free function`; see baseline logs/results. A direct authored-reference regression also
reproduced `unsupported authored function signature` before the fix. Both errors arise
in neoCLR metadata APIs. A separate `(T, int)` probe fails the existing closed-tuple
API contract (`open-element-limit.log`); this slice does not change that contract.

`CreateFunctionReference` now recursively admits closed tuples, matching authored
method references. `ImportExperimentalTupleReference` no longer rejects ordinary
method generic parameters. The shared import machinery still validates scope, exact
identity, dependency/core compatibility and explicit tuple admission. Ordinary imports
remain unable to gain tuple admission through the reference cache.

No new structural tag, carrier, opcode or runtime representation is introduced. Standard
CLI generic specialization works with the existing structural tuple TypeSpec extension;
.NET uses its nominal ValueTuple representation for the equivalent source control.
Existing Raven semantics, compiler source, Runtime Contracts and format defaults remain.

The host regression writes/snapshots authored tuple calls and imports generic providers
from both Native and ExtendedCli images. The runner compiles local and importing Raven
consumers, executes both formats/engines and checks the local .NET control. Commands,
logs and binary hashes are retained. Qualified runtime/core artifacts are reused; no
Rust rebuild is needed. Run from the repository root after building the metadata tests:
`python3 docs/validation/cli-authored-tuple-imports-20261127/run.py`.

Open tuple elements, instance tuple imports and full-library/default-format/handoff
gates remain unqualified. These facade fixes do not establish complete platform readiness.

## Results

All 17 runner outcomes pass, including eight neoCLR executions returning 42 across
local/importing consumers, both formats and both engines. The local .NET control
returns 42. The final authored-reference test also checks preserved tuple names and
generic arity. `--tuple-imports` regressions pass, including explicit admission and
invalid shape/operation checks; API fingerprint validation passes. No Rust build
caches were regenerated.
