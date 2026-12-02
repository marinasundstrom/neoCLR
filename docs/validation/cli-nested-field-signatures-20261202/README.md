# Nested nominal field signature admission (2026-12-02)

The baseline local Raven `Holder<T>.Item: Envelope.Payload<T>` consumer returns 42 in
Native/ExtendedCli and both engines. Its importing consumer fails with `unsupported
native field contract`. The host test independently reproduces that facade rejection:
field admission retained a top-level-only nominal restriction after the function and
method paths supported nested types.

`CreateFieldReference` now accepts nested nominal signatures. Existing declaring scopes,
owner argument substitution, field identity/ordinal, scope/ownership and readonly checks
remain. Standard CLI TypeRef scopes, GENERICINST and MemberRef encode the same storage;
no new extension, opcode, layout, carrier or runtime semantics are added. This follows
.NET nested-type metadata conventions and preserves Raven's existing behavior.

The host regression covers top-level and nested constructed structs, interning, exact
snapshots, retained declaring-chain identity and foreign/unscoped signatures. The Raven
local/importing consumers read a constructed nested struct from a public field and then
read its value. This does not claim support for Raven's separate nested generic class
declaration gap. Compiler source, Runtime Contracts and format defaults are unchanged.

Run `python3 docs/validation/cli-nested-field-signatures-20261202/run.py` after building
the metadata test tool. The runner synchronizes the bridge beside Raven and records
commands, results and executable/dependency hashes. Runtime/core artifacts are reused;
no Rust rebuild is required. Full-library/default-format/handoff gates remain open.

All 17 runner outcomes pass, including eight local/importing neoCLR executions across
both formats and engines returning 42, plus the local .NET control returning 42. The
final host declaring-chain assertion, authored-reference regression and API fingerprint
validation pass. No Rust caches were regenerated.
