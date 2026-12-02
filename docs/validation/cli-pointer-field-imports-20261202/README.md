# Pointer field imports (2026-12-02)

The local Raven value-type pointer field runs in both formats and engines. Its
importing consumer fails `unsupported native field contract`. The host regression
independently reproduces the authored-field whitelist omission. CreateFieldReference
now admits already validated pointer signatures, matching method/function contracts.

PointerTo still restricts target kinds and nesting; recursive ValidateOwner still
checks scope and ownership. The host regression checks interning, generic owner
substitution, rejection of String substitution and out-of-scope targets, Void and
nested pointer identity, Native writing and exact extended snapshots. Standard CLI
PTR/MemberRef encoding matches .NET; there is no new runtime representation or
allocation/dereference behavior. Compiler source, Runtime Contracts and format
defaults are unchanged.

The Raven sample compares a default-initialized pointer field locally and through
a separately compiled value type. The runner explicitly enables unsafe mode for
both neoCLR and .NET, matching prior pointer samples. Reproduce with
`python3 docs/validation/cli-pointer-field-imports-20261202/run.py` after building
the metadata tool. The runner synchronizes the bridge beside Raven and records
commands and artifact hashes; existing runtime binaries are reused.
Full-library/default-format/handoff gates remain open.

All 17 runner outcomes pass: eight local/importing neoCLR executions across both
formats and engines and the .NET control return 42. The pointer-signature regression
and API documentation check pass. No Rust caches were regenerated.
