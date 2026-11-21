# Unconstrained generic boxing — 2026-11-21

The extended writer and Rust loader now admit scoped VAR/MVAR operands for
box/unbox.any without requiring ValueType constraints. Existing scope substitution
checks still validate owner/method parameter indices. Existing engine specialization
determines concrete value boxing versus reference identity/cast semantics.

Validation:
- dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
  --extended-unconstrained-boxes target/cli-unconstrained-20261121/authored:
  metadata snapshot roundtrip, actual CLR primitive controls and wrong-box rejection,
  plus reference identity and null through a closed unconstrained generic method.
- Raven neoclr --extended-cli --library --core-reference
  api-docs/reference/NeoCLR.CoreProbe.dll --reference
  tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll --object-library RavenObjectRoot2
  compiles samples/metadata-forwarding/unconstrained-boxing/Consumer.rvn.
- cargo test --test cli_nominal_extended unconstrained_generic_boxes:
  two tests, eleven entry outcomes. Authored Main, Boolean, Floating, Scalar and Enum
  return 42; Mismatch faults. Raven Main, Reference, Null, OwnerValue and OwnerReference
  each return 42.
- cargo test -p neoclr-codegen --test linking unconstrained_generic_boxes:
  the same eleven outcomes in native execution on macOS arm64.
- python3 scripts/build-api-docs.py --check: matching fingerprints pass.

Reference checks mutate a Payload through the returned alias and observe the
original's field. Method and declaring-type parameters are tested. Existing exact
value checks remain: a wrong scalar box faults terminally in neoCLR and throws
InvalidCastException in the CLR control. No catchable exception semantics added.

The updated metadata DLL was copied beside Raven's driver. No Raven source or
Runtime Contract changes. Full source-core emission at
target/cli-unconstrained-20261121/full-core/full-core.rvnproj advances past
TaskOutcome<T>.ToString to System.IO.MemoryStream.System.IO.SyncInputStream.Read
(explicit-interface method persistence). Full-core execution and the default-format
switch remain open. Structural instantiations, direct concrete reference operand
persistence and split bootstrap enum foundation ownership are not qualified here.
Public guest signatures/native rendered API snapshot are unchanged.
