# Intersection namespace-function imports (2026-12-02)

The local Raven generic Echo<T> with intersection parameter/result returns 42 in
both output formats and engines. Its importing consumer fails `unsupported authored
function signature`. The host regression independently reproduces that facade gap:
CreateFunctionReference retained union-only admission after method references were
aligned. It now recursively admits validated compositions, preserving explicit
storage admission, generic scope and dependency checks.

The host regression checks interning, a generic intersection call, invalid method
scope, Native writing and exact extended snapshots. Existing intersection rejection
coverage still excludes unadmitted storage, scalar bounds and unresolved classes.
Raven local/importing consumers pass an object implementing both interfaces through
Echo<int>. No new runtime representation or instructions are introduced; existing
namespace-function manifests, MemberRef/MethodSpec and TypeSpecs carry the contract.

Raven's .NET target rejects runtime intersections (RAV0363), as documented in its
intersection-type contract. This is a target-specific negative control, not a .NET
execution claim. Compiler source, Runtime Contracts and format defaults remain.

Run `python3 docs/validation/cli-intersection-function-imports-20261202/run.py`
after building the metadata tool. The runner synchronizes the bridge beside Raven
and records exact commands and artifact hashes; existing runtime binaries are reused.
Full-library/default-format/handoff gates remain open.

All 16 runner outcomes match expectations: eight local/importing neoCLR executions
across both formats and engines return 42; .NET rejects the source with RAV0363.
The authored-reference regression and API documentation check also pass. No Rust
caches were regenerated.
