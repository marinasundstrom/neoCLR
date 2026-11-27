# Imported init-only setter admission — 2026-11-27

The Rust reader now consumes standard IsExternalInit required return modifiers on
direct imported setters, for nongeneric TypeRef and generic TypeSpec owners. It
compares the marker with the selected provider's property setter after substituting
owner arguments. Marked imports require dependency declarations; unmarked imports
are rechecked with the complete catalog, preventing an earlier incomplete pass from
accepting an omitted modifier. No new CLI opcode, extension bit, native import field,
or runtime initialization barrier is introduced.

The C# snapshot reader now admits the same modifier for nongeneric imported members;
constructed imports already admitted it. Standalone C# inspection validates encoding
and retains the raw signature, but does not bind a provider. Runtime load-set validation
establishes provider agreement. Existing ordinary .NET encoding and source-language
init-only semantics are preserved.

## Validation

- C# --extended-imported-init: exact snapshot round-trips and .NET execution (42)
  for both plain and generic imports. Required-marker presence is checked in each
  MemberRef. Optional/wrong markers, non-void results and static accessors reject
  in the C# reader for both owner forms (eight malformed images).
- Rust imported_init_setters test: both positive entry points return 42; all eight
  malformed images reject. Missing and extra modifiers against different provider
  contracts reject, including reversed dependency order.
- Native imported_init_setters test: both positive entry points return 42.
- Complete cli_nominal_extended suite: 212 tests passed after the shared import
  validation change. Focused tests were repeated after adding malformed controls.
- Raven provider's constructor, generic init setter and getter execute through a
  correctly authored consumer harness against full core. The source/project and
  harness generator are retained. Both engines return 42.
- The unchanged Raven source consumer from the preceding audit now correctly rejects
  in both engines with `imported init modifier mismatch`: its MemberRef omits the
  provider's modifier. This is an intentional rejection of an incorrectly encoded
  import, not a change to Raven's source construction semantics. Fully Raven-emitted
  cross-assembly init calls remain unqualified pending compiler/API integration.
- API fingerprint check passes; website scope text is updated, without a site build.

## Compiler integration follow-up

Raven Int32Emitter.Import chooses the symbol-only CreateMethodReference path for this
instance accessor. NativeMethodSymbol.MethodKind already retains InitOnly, but that
call does not transmit it, and CreateMethodReference has no init-only parameter.
The definition-based ImportReference API already preserves the property association.
Future integration must carry the modifier through the symbol-only contract, including
its interning/conflict checks, rather than weaken the provider or reopen semantic
snapshots as a fallback. No compiler source or Runtime Contract changes in this slice.

## Reproduction and limits

Generate fixtures with `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
-- --extended-imported-init target/cli-imported-init-20261127`.
Build the saved Raven projects at their original audit target paths. Generate the
positive harness with the same test driver and
`--extended-imported-init-raven target/cli-imported-init-audit-20261127/bin/neoclr/ImportedInitLibrary.dll
target/cli-imported-init-20261127/RavenInitHarness.dll`.
Runtime commands use the Raven provider and full core as --module, full core as
--object-root, and target/cli-full-core-qualification-20261126/Seed.neoil as --system.
Interpreter uses --execution interpreter --show-result. Native uses --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
CARGO_INCREMENTAL=0 and the repository Xcode SDK were used for Rust builds.

Qualification covers directly declared setters, not inherited-member-reference owner
aliases or general required custom modifiers. Full-library/default-format/handoff
gates and the recorded compiler emission discrepancy remain open.
