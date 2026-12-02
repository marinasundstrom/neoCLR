# Imported scalar receiver storage — 2026-12-02

A fresh build of the Logging abstraction reproduced the generic consumer failures.
Loading the provider first exposed the earlier failure: a valid System.Int32
reference was rejected before consumer MethodSpecs and generic owners could resolve.
The retained original generic-call errors were secondary to this dependency error.

The loader now admits scalar bindings from the exact selected provider declaration,
keeps declaring identity for MemberRef lookup, then maps the receiver to its runtime
storage. Names alone do not authorize a binding. No flag, IL encoding, metadata
format, Runtime Contract configuration or default changes are made. This follows
the author's direction to keep shared .NET/neoCLR metadata and IL semantics aligned.
Raven documentation is committed as `ef1102576`; no Raven compiler code changed.

## Validation

- Targeted imported generic class-call baseline passed before loader changes.
- The new minimal scalar fixture failed before the fix with the same primitive
  admission error. It now executes imported instance and static methods and returns
  42. A mismatched provider scope is rejected by loading/linking/verification.
- All 274 cli_nominal_extended tests passed; the strengthened focused scope-control
  regression also passed afterward. The fixture's Object-root setup was completed
  during development; the final source and binaries are retained in tests/fixtures.
- Rebuilt interpreter and codegen with CARGO_INCREMENTAL=0. The minimal scalar
  caller returns 42 in both engines using the selected explicit core and empty seed.
- Fresh Logging abstraction and both generic consumers compile. Both engines now
  pass the former admission errors and fail on Sequence<Object> to Collection<Object>
  stack conversion. This remains an imported ancestry gap, not a language rule.
- Full Logging generic-signature encoding remains open from the previous checkpoint;
  this runtime-only change does not claim to fix compiler emission or qualify the
  entire class library. Ordinary porting resumes after metadata integration gates.

Exact runtime commands, exit codes, hashes and logs are retained. The source fixture
is generated with metadata-test mode --extended-primitive-call; run the Rust
imported_scalar_instance_calls_use_provider_storage test. No RavenDoc or website
build was performed. Rust intermediate caches are removed only once cargo/rustc/test
processes are idle; executables and qualification artifacts are retained.
