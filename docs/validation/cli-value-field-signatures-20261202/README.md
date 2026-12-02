# Nominal value field signature admission (2026-12-02)

Resumes the unfinished 2026-11-27 slice. The retained baseline compiled and executed
local `Holder<T>.Item: Payload<T>` storage in Native/ExtendedCli and both engines, but
Raven's importing consumer failed with `unsupported native field contract`. A host test
independently reproduced the same metadata facade rejection before the fix.

`CreateFieldReference` now admits nominal value types as field signatures, matching
existing runtime storage and constructed-field substitution. The top-level nominal
restriction is unchanged; this slice does not broaden nested field-type admission.
Ownership, owner generic scope, field identity/slot and readonly rules remain. This
uses standard CLI VALUETYPE/GENERICINST and MemberRef encoding, with no new type,
carrier, opcode or runtime semantics. Compiler source, Runtime Contracts and output
defaults are unchanged. Object/ValueType ancestry is preserved.

The host test covers constructed struct signatures, interning, substituted field loads,
Native writing, exact ExtendedCli snapshots and foreign/unscoped signature rejection.
It is registered in the default host test list as well as a focused command. Raven
local/importing consumers read the constructed struct from a public field and then
read its value. This qualifies ordinary structs, not every nominal value category.

Run `python3 docs/validation/cli-value-field-signatures-20261202/run.py` after building
the metadata test tool. The runner synchronizes the bridge beside Raven and records
commands, outcomes and hashes. Core/runtime binaries are reused from prior qualification;
no Rust rebuild is needed. Earlier baseline evidence is dated 2026-11-27; the fixed
validation belongs to 2026-12-02. Full-library/default-format/handoff gates remain open.

All 17 runner outcomes pass: eight local/importing neoCLR executions across both formats
and engines return 42, as does the local .NET control. The final focused host test,
authored-reference regression and API fingerprint validation pass. No Rust caches
were regenerated.
