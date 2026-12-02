# Return-type projection fields (2026-12-02)

The local Raven ReturnType<T> field executes in Native output in both engines,
but ExtendedCli rejects its stored-field signature. The writer, C# reader and runtime
metadata reader now admit the existing projection shape. Authored field references
admit it with existing scope checks; imported constructed field references substitute
the operand and reduce the result, matching local constructed fields.

The host regression checks local/imported owner substitution to Int32, function
constraints, invalid owner scope, Native writing and exact extended snapshots. The
existing malformed projection-operand test remains. Signature extension 0x55 and
ordinary field instructions carry the existing runtime type expression; ordinary
CLI/.NET has no matching return-type projection signature.

The Raven sample stores and reads 42 through Holder<() -> int>.Item, locally and
through a separately compiled provider. Reproduce with
`python3 docs/validation/cli-projected-field-imports-20261202/run.py` after building
the metadata tool, runtime and code generator. The runner synchronizes the bridge
beside Raven and records commands and artifact hashes. Compiler source, Runtime
Contracts, output defaults and runtime layout remain unchanged. Full-library,
default-format and handoff gates remain open.

The checked-in Raven fixture is covered by
`cargo test --test cli_nominal_extended projected_fields_reduce_after_function_owner_substitution`,
checking persisted projection shape, verification and execution after specialization.

All 16 runner outcomes match expectations: eight local/importing neoCLR executions
across both formats and engines return 42. The .NET control rejects the func
constraint with RAV0365 and ReturnType<T> with RAV0103. The focused Rust test,
authored-reference regression and API documentation check pass.
