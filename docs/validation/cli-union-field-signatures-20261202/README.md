# Structural union field persistence (2026-12-02)

The baseline Raven `Holder.Item: int | string` runs in Native output in both engines,
but ExtendedCli rejects its field signature. Stored-field admission now includes
unions in the extended writer, C# reader and runtime reader. Authored field references
recursively admit union alternatives using existing scope and explicit storage
admission validation. Unadmitted and out-of-scope union contracts still fail.

Ordinary CLI field instructions and Field/MemberRef signatures carry the existing
union extension (0x51). Ordinary CLI uses nominal representations for such carriers;
neoCLR retains structural identity without a new opcode, runtime layout or semantics.
The host regression covers a nominal value/scalar union field, interning, snapshots,
Native writing and invalid scope/admission. The Raven sample checks a scalar/string
field locally and through a separately compiled provider. Replacing the field with
a string preserves the earlier int value, whose pattern match returns 42.

Reproduce with `python3 docs/validation/cli-union-field-signatures-20261202/run.py`
after building the metadata tool, runtime and code generator. The runner synchronizes
the bridge beside Raven and records exact commands and executable hashes. Compiler
source, Runtime Contracts and format defaults remain unchanged. Generic field
composition substitution and intersections are not qualified by this slice;
full-library/default-format/handoff gates remain open.

The checked-in Raven fixture also runs under the focused Rust regression:
`cargo test --test cli_nominal_extended union_fields_preserve_saved_values_when_replaced`.
It checks decoded union storage, runtime verification and the preserved value.

All 17 runner outcomes pass: eight local/importing neoCLR executions across both
formats and engines and the .NET control return 42. The focused Rust test, authored
reference regression, value-union regression and API documentation check pass.
