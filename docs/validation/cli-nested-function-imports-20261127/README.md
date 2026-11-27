# Nested nominal function imports (2026-11-27)

The baseline local Raven nested generic struct consumer returns 42 in Native/ExtendedCli
and both engines. The importing generic free-function call fails with `unsupported
authored function signature`. A host baseline reproduces the same failure in
`CreateFunctionReference`: its whitelist accepts only top-level nominal references,
although authored methods and the existing nested nominal representation support them.

The facade now admits nested nominal references recursively. Dependency/core/digest,
output ownership, method-parameter scope and interning/conflict checks remain unchanged.
Existing TypeRef resolution scopes retain the declaring chain; GENERICINST and MethodSpec
retain arguments and generic calls. These are ordinary CLI nested-type conventions,
not new neoCLR metadata extensions, carriers, instructions or runtime semantics.
Compiler source, Runtime Contracts and output defaults are unchanged.

Host tests cover nested generic reference/value types, exact declaring-chain snapshots,
interning, specialization, Native writing, ExtendedCli round-trips and foreign/unscoped
rejection. Raven execution covers nested structs: the nested generic class source probe
fails compiler declaration admission before metadata writing (retained separately).
This does not qualify that compiler source form or reinterpret its existing restriction.

Run `python3 docs/validation/cli-nested-function-imports-20261127/run.py` after building
the metadata test tool. The runner synchronizes the bridge beside Raven and records
commands, results and binary hashes. Runtime/core artifacts are reused; no Rust rebuild
is needed. Full-library/default-format/handoff gates remain open.

All 17 runner outcomes pass, including eight local/importing executions across both
neoCLR formats and engines returning 42, plus the local .NET execution returning 42.
Host contracts and API fingerprint validation pass; no Rust caches were regenerated.
