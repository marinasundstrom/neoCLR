# Assembly-owned internal types — 2026-11-27

## Cause and mapping

SignalsDemo, System.Runtime and Neo.Signals independently emit the internal
Raven.Generated.UnitCallback helper. The previous CLI loader retained its source
name as the shared runtime lookup key, causing duplicate-type rejection. The native
writer already gives ordinary nominal types assembly-qualified execution names.

CLI loading now gives top-level internal types and their nested descendants an
execution prefix derived from SHA-256 of the exact serialized assembly identity.
The source metadata name, namespace, physical TypeDef token, method origins and
assembly identity remain unchanged. C# snapshots and the persisted CLI image are
unchanged. Metadata origins retain introspection names; runtime TypeDef identities
remain distinct. No compiler special case for Raven.Generated is added.

Public declarations and explicitly bound intrinsic roots keep existing execution
keys. Reserved-name and duplicate-declaration checks use source names, so internal
aliases cannot admit a forged primitive or duplicate public/internal declaration.
Module-owner checks also use source namespaces. Internal executable key names are
private implementation details, not a new source naming convention.

This matches assembly-owned CLI identity for the admitted internal case. Public
same-name types across assemblies and additional friend-assembly import support
remain gaps in the prototype's shared-name execution model; this is not a claim
of complete assembly-qualified type lookup. A general identity-based lookup model
would be broader; this slice reuses the existing native-name/origin separation.

## Evidence

- C# --extended-internal-owners authors two assemblies with Example.Helper and
  nested Helper.Nested. Source names and byte-exact snapshots survive reading.
  A mutated duplicate source name with different visibility rejects.
- Rust internal_owners test verifies distinct loaded identities, unchanged
  introspection names, nested ownership, duplicate rejection and result 42.
- Native internal_owners fixture returns 42. The complete extended nominal
  metadata suite passes: 209 tests, no failures.
- Raven main builds the saved Library and Consumer projects against full core.
  Both emit UnitCallback. The consumer invokes its callback and the library's
  callback; interpreter and native both return 42.
- Complete unchanged SignalsDemo now passes its existing subscription/removal,
  nullable-argument and snapshot checks in the interpreter, returning 0. Native
  proceeds past the collision but stops while compiling SignalSource.Emit:
  `boxing requires a supported primitive or a local closed value record; found Void`.
  Native unit-to-Object boxing is the next gap; full Signals native qualification
  and full-library/default-format/handoff gates remain open.

Use rvnc.dll neoclr --project for the saved projects, library first. Run the consumer
with RavenCallbackProvider.dll and the full core listed in sha256.txt as --module,
the core as --object-root and target/cli-full-core-qualification-20261126/Seed.neoil
as --system. Native uses --execution jit --jit-compiler target/debug/neoclr-codegen
--jit-host target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
Signals uses the projects/artifacts recorded in the dependent-signature checkpoint.
No compiler source, Runtime Contract, CLI feature bit or instruction change.
