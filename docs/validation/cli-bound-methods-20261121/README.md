# Extended CLI method binding — 2026-11-21

Development slice on neoCLR and Raven main. The writer/reader now use ordinary
`ldftn` and `ldvirtftn` method tokens to construct existing structural Function values.
The Function TypeSpec extension is unchanged. Static and closed generic functions,
constructed-owner instance methods, interface implementations and class overrides
are covered. Reference receivers remain implicit; no exception handling is added.

## Validation

- Metadata console `--extended-bound-methods`: exact C# snapshot roundtrip and
  actual CLR controls for generic, instance, interface and virtual callbacks;
  CLR null ldvirtftn faults before invocation. Generated fixture/report are in
  `tests/fixtures/cli-bound-methods`.
- Raven sample `samples/metadata-forwarding/bound-methods/Consumer.rvn` compiled
  with matching metadata source and unified main. Its five entry points return 42.
  The virtual receiver is statically BaseReader, dynamically DerivedReader; the
  base implementation returns 7, so the test distinguishes virtual dispatch.
- `cargo test --test cli_nominal_extended cli_bound_methods`: authored four and
  Raven five entry points return 42 in the interpreter.
- `cargo test -p neoclr-codegen --test linking cli_bound_methods`: the same nine
  entry points return 42 in native macOS arm64 execution.
- `cargo test --test cli_nominal_extended cli_virtual_binding`: null binding without
  invocation reports NullReference; branch entry into ldvirtftn/newobj and a direct
  virtual ldftn mutation reject before execution.
- `cargo test -p neoclr-codegen --test linking cli_virtual_binding`: the null-only
  interface consumer reports NullReference, including without reachable concrete
  interface implementations.
- Raven focused baseline: 23 tests. After the capability-gated planner change:
  25 tests (PortableVirtualFunctionBindingTests, NativeStructuralFunctionTests,
  DelegateDeclarationCodeGenTests), including ordinary CLR override execution.
- API snapshot fingerprints pass; host API behavior is documented manually in
  `api-docs/experimental-metadata.md`. No guest signature or rendered snapshot changes.

The reader normalizes only adjacent checked callable constructions and prevents
branches into their interiors. Method pointers cannot escape. Direct virtual ldftn
(base binding), arbitrary calli and value receivers remain outside this profile.
Native class bindings reuse closed-world dispatch thunks; cross-slot callback equality
is not qualified by this slice. Null instance binding now consistently uses the
NullReference terminal fault category instead of generic RuntimeError.

Raven Runtime Contract configuration and ordinary language semantics are unchanged.
Its shared planner gates virtual method groups on class-slot capability and retains
ordinary .NET fallback for explicit base references. Full-core/default-format
qualification remains open; this slice does not imply the entire core can execute.

Final full-core retry with the rebuilt net10 driver:
`rvnc neoclr --project target/cli-binding-20261121/full-core-final/full-core.rvnproj`
reaches `System.String.GetUtf8ByteCount (method attributes)` outside the extended
method profile. An earlier retry also exposed the array `reference.test` gap for
`System.Object[]`; neither is claimed fixed here. The driver was rebuilt with
`NeoClrMetadataProject` and `UseRavenCoreReference=false` after restoring matching
project assets (a no-restore build initially lacked the RavenDoc metadata reference).

Final decoder regression (one test) and existing `cli_callbacks` suite (three tests)
pass, including malformed-token and static-callback construction checks.
