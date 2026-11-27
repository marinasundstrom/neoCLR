# Authored jagged-array field imports (2026-11-27)

The metadata facade retained a single-vector restriction for authored field references,
after function/method references already admitted recursive vectors. A focused host
baseline rejects `Holder<T>.Values: T[][]` with `unsupported native field contract`.
The existing generic field substitution already recursively traverses arrays.

`CreateFieldReference` now recursively admits vector elements. Its owner-parameter
scope checks, foreign-owner rejection, slot/name conflicts, readonly and storage rules
remain unchanged. This uses ordinary CLI SZARRAY and field MemberRef signatures;
no new metadata extension, runtime layout, opcode or array behavior is introduced.
This follows .NET's recursive array-signature convention while preserving neoCLR's
existing Array<T> view. Compiler source, Runtime Contracts and defaults are unchanged.

Host tests cover interning, constructed generic field loads, Native writing, exact
ExtendedCli snapshots, foreign nested nominal types, owner parameters without a generic
owner and method parameters in field signatures. The Raven local/importing consumer
constructs `Holder<int>` and indexes the jagged array read from its public field.
The public field is intentional: the sample tests field imports rather than a getter.

Run `python3 docs/validation/cli-jagged-field-imports-20261127/run.py` after building the
metadata test tool. It synchronizes the bridge beside Raven and records commands,
results and binary hashes. Core/runtime artifacts are reused; no Rust rebuild is needed.
Full-library/default-format/handoff gates remain open.

All 17 runner outcomes pass: eight local/importing neoCLR executions across both formats
and engines return 42, and the local .NET control returns 42. The authored-reference
regression and API fingerprint validation also pass. No Rust caches were regenerated.
