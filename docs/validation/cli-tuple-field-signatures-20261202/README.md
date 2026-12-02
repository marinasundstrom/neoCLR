# Closed tuple field persistence (2026-12-02)

The baseline Raven class field `(int, int)` runs in Native output in both engines,
but ExtendedCli rejects its stored-field signature. Authored field references also
reject the already supported closed tuple shape. This slice removes those admission
gaps in the metadata facade, extended reader/writer and runtime metadata reader.

Fields use ordinary CLI Field/MemberRef signatures and field instructions, with the
existing structural tuple signature extension (0x50). Unlike .NET's nominal
ValueTuple representation, neoCLR retains its existing structural tuple identity.
No new opcode, runtime layout, copy behavior or Raven semantics is introduced.
Existing tuple validation, explicit assembly admission and field ownership remain.
Open tuple elements remain unsupported; see the scoped-tuples-20261127 audit.

The authored-reference regression checks explicit admission, interning and exact
extended snapshots for a named tuple field. The focused Rust test decodes, verifies
and runs the checked-in Raven fixture. The sample reads a tuple field, replaces it,
and returns 42 from the earlier copy, both locally and through a separately compiled
provider. All 17 runner outcomes pass: eight executions across Native/ExtendedCli
and interpreter/JIT, plus the .NET control, return 42. The tuple-import regression
and API documentation check also pass.

Reproduce with `python3 docs/validation/cli-tuple-field-signatures-20261202/run.py`
after building the metadata tool, runtime and code generator. The runner synchronizes
the metadata bridge beside Raven and records artifact hashes and exact commands.
Run `cargo test --test cli_nominal_extended tuple_fields_preserve_value_copies_when_replaced`
for the fixture regression; `--tuple-imports <output-directory>` on the metadata test
tool covers existing tuple validation/import operations. Baseline logs are historical.

Raven compiler source, Runtime Contracts and format defaults are unchanged. This
bounded result does not close full-library, default-format or handoff gates.
