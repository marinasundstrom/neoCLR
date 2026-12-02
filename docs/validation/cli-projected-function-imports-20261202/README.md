# Projected namespace-function import audit (2026-12-02)

This path already works; no production implementation change was needed. Raven's
Int32Emitter.Import selects ImportReference for native functions with special
constraints. It preserves the func requirement and ReturnType<T> signature, avoiding
the separate authored-function path that does not represent that constraint contract.

The new host regression imports Echo<T> from both Native and ExtendedCli snapshots,
reduces its parameter/result to Int32 for () -> int, rejects an Int32 type argument,
and round-trips the consumer's extended image exactly. The Raven sample exercises
the same call locally and across assemblies in both engines/formats. .NET rejects
the neoCLR-specific func constraint and return projection; no .NET runtime projection
support is claimed. Ordinary CLI generic calls and extended projection TypeSpecs
remain unchanged. This distinction prevents weakening constraints to bypass an
apparent signature-admission failure.

Run `python3 docs/validation/cli-projected-function-imports-20261202/run.py` after
building the metadata test tool. The runner synchronizes the bridge beside Raven
and records commands and executable hashes. The added host regression was also run
separately after compilation with `--extended-function-returns <output-directory>`.
Compiler source, metadata implementation, Runtime Contracts, runtime semantics and
format defaults remain unchanged. Full-library/default-format/handoff gates remain open.

All 16 runner outcomes match expectations: eight local/importing neoCLR executions
across both formats and engines return 42; .NET rejects the func constraint and
projection. The final host regression and API documentation check pass. No Rust
caches were regenerated.
