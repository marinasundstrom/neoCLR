# Generic union field substitution (2026-12-02)

The baseline Raven consumer fails Native emission before persistence: loading
`Holder<int>.Item` leaves `Payload<!0> | int` on the metadata verifier stack, while
the local expects `Payload<int> | int`. Both constructed field reference classes
omit composition traversal even though constructed methods already implement it.

The fix substitutes each composition constituent recursively in local and imported
constructed fields. The host regression checks class/struct local field owners,
imported generic field substitution and loading, plus exact snapshots. Existing
scope, explicit composition admission and ownership checks remain.

After the facade fix, Native runtime verification exposed a second gap: the
compound-field surface check used a closed type context, although the general field
check already uses the declaring owner arity. It now uses that same owner arity;
invalid parameter indices still fail. No runtime representation, compiler source,
Runtime Contract or output-default changes are made. Generic owner substitution follows the same principle as .NET constructed field types;
the structural union signature remains a neoCLR extension.

The Raven sample stores a generic struct in a union field, saves it, replaces the
field with an int, and extracts 42 from the saved struct. Both a local consumer and
a separately compiled importing consumer are exercised. Run
`python3 docs/validation/cli-generic-union-fields-20261202/run.py` after building
the metadata test tool. The runner synchronizes the bridge beside Raven and records
commands, logs and artifact hashes. Rebuild the runtime and code generator before running.

This qualifies nominal generic arguments inside union fields, not new bare generic
union alternatives, intersection-field admission or changed runtime semantics.
Full-library/default-format/handoff gates remain open.

The Rust regression `generic_union_fields_validate_against_their_declaring_scope`
checks a generic field declaration and rejects a union constituent using !1 on a
one-parameter owner. Run `cargo test --test structural_compositions` for the related
compound-storage and rejection contracts.

All 17 runner outcomes pass, including eight local/importing neoCLR executions
across both formats and engines, plus the .NET control, returning 42. All 74
structural-composition tests pass, as do the authored-reference regression and API
documentation check.
