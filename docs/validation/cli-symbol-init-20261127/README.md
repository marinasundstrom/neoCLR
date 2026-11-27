# Symbol-authored init-only references — 2026-11-27

CreateMethodReference now accepts a trailing optional isInitOnly flag, default false.
It records the existing IsInitOnlySetter fact without loading a dependency. Both the
ordinary and extended writers already use that fact for the standard required
IsExternalInit return modifier; this slice qualifies extended output directly on .NET
and neoCLR. There is no new encoding, native import field or initialization barrier.

The signature must be an ordinary nongeneric instance method returning no-result
Void, with at least one parameter and no byref parameters. Constructors, static
methods, dependent signatures, unit-valued returns and generic methods reject.
Equivalent references intern; conflicting flags for otherwise equal signatures reject
in either order. Source calls omitting the flag keep false. The experimental host
method signature changes: binary consumers must rebuild against the matching library.

## Evidence

- --authored-init-references authors nongeneric and generic imported owners using
  only semantic facts and CreateMethodReference. It checks repeated-reference identity,
  both conflict orders and invalid signatures, MemberRef modifier bytes, exact C#
  snapshot round-trips, and stock .NET execution (42 for each entry point).
- Focused symbol_authored_init interpreter and native tests each pass; both entry
  points return 42 against the generated provider.
- --authored-init-raven creates a symbol-authored harness over the existing Raven
  Settings<T> provider. The provider's constructor, init setter and getter execute
  unchanged in both engines, returning 42. The harness obtains identity/name facts
  from the snapshot; none of its callable references use definition-based import.
- Raven driver rebuild succeeds for net10.0 with NeoClrMetadataProject and
  UseRavenCoreReference=false (559 existing warnings, zero errors). The unchanged
  Raven consumer project recompiles successfully against this API. It still needs
  emitter propagation of the new flag and is not claimed as a faithful import.
- API source/reference fingerprint check passes. Host API changes are documented in
  the manual metadata reference; no guest API selection or snapshot changes.

## Reproduce

Run the C# test project with --authored-init-references target/cli-symbol-init-20261127.
The command also regenerates the preceding imported-init fixtures in that output
folder; only Provider.dll and SymbolConsumer.dll are this slice's runtime fixtures.
Run cargo test --test cli_nominal_extended symbol_authored_init and
cargo test -p neoclr-codegen --test linking symbol_authored_init.

Compile the saved Raven projects at their original target paths. Generate the harness
with the C# test project and --authored-init-raven
 target/cli-imported-init-audit-20261127/bin/neoclr/ImportedInitLibrary.dll
 target/cli-symbol-init-20261127/SymbolRavenInitHarness.dll.
Run that harness with the Raven provider and full core as --module, core as
--object-root, and target/cli-full-core-qualification-20261126/Seed.neoil as --system.
Use --execution interpreter --show-result, or --execution jit --jit-compiler
 target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
Rust builds use CARGO_INCREMENTAL=0 and the repository Xcode SDK.

## Remaining integration

Raven Int32Emitter.Import must pass the semantic MethodKind.InitOnly fact as isInitOnly
on its symbol-only CreateMethodReference call. That compiler change remains for the
agreed integration work. Do not reopen reader definitions as a fallback or erase the
modifier. Source-level restrictions remain Raven's responsibility; runtime provider
validation rejects missing/extra modifiers as in the preceding slice. Inherited-owner
aliases and general custom modifiers are not qualified here. Full-library/default-format
qualification and final handoff remain open.
