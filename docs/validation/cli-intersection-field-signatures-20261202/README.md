# Intersection field persistence (2026-12-02)

The baseline Raven field `First & Second` runs in Native output in both engines,
but ExtendedCli rejects its stored-field signature. The extended writer, C# reader,
runtime metadata reader and authored field-reference facade now admit intersection
storage through the existing composition representation. No new runtime layout or
instructions are needed: ordinary field IL refers to signatures using extension 0x52.

The host regression authors and snapshots an intersection field, imports its owner
and composition, and checks field-reference interning and exact MemberRef snapshots.
Explicit composition storage admission remains required; scalar intersection bounds
remain rejected. Existing extendable-reference validation is unchanged.

Raven's documented runtime intersection types are neoCLR-only. Ordinary CLI offers
nominal interfaces and generic constraints, without this first-class type category.
The .NET source control is therefore an expected rejection, not an execution claim.
Compiler source, Runtime Contracts, format defaults and runtime semantics are unchanged.

Run `python3 docs/validation/cli-intersection-field-signatures-20261202/run.py`
after building the metadata tool, runtime and code generator. The runner synchronizes
the bridge beside Raven and records exact commands and artifact hashes. Local and
cross-assembly consumers exercise stored intersection access. Full-library,
default-format and handoff gates remain open.

The Raven importing probe exposed a second metadata-facade gap: its explicit
CreateInterfaceReference contracts were not recognized as extendable bounds by
composition authoring. Validation now recognizes authored interfaces, matching the
existing nominal-kind contract; unresolved classes still reject. Raven already
supplies this classification in Int32Emitter.ImportExternalType, so compiler source
is unchanged. The host regression covers both authored interfaces and unresolved
class rejection.

The importing constructor also exposed union-only signature admission in
CreateMethodReference. Authored method/constructor signatures now admit validated
intersections too; the host test writes a constructor call accepting the field's
intersection shape. This uses existing MemberRef/newobj contracts, not new IL.

The checked-in Raven fixture is covered by
`cargo test --test cli_nominal_extended intersection_fields_preserve_reference_conformance`,
which checks the decoded field kind, verifies the program and executes it.

All 16 runner outcomes match expectations: eight local/importing neoCLR executions
across both formats and engines return 42; .NET rejects the source with RAV0363.
The focused Rust test, authored-reference regression, composition host checks and API
documentation validation pass.
