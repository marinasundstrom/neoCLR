# Dependent callback arities — 2026-11-27

Native specialization materializes a dependent method's public function signature
before lowering its boxed Object(Object[]) implementation. The source parameter
origin list still described that single transport argument. Zero-argument Emit
therefore failed strict origin validation (one origin slot versus zero parameters).

The private closed execution function now receives one zero origin token per
materialized parameter. Source metadata and exact persisted snapshots are unchanged.
No definition/token is invented for synthesized execution slots, and strict origin
validation is preserved with more informative member/count diagnostics. This is a
native bookkeeping fix, not a new metadata feature or altered Raven/.NET behavior.
Dependent boxed methods remain a neoCLR extension to standard CLI bodies.

## Focused validation

- C# `--extended-dependent-arities`: exact snapshot round-trip for a FunctionType-
  constrained owner and boxed Invoke; typed calls use zero and two arguments.
  Regeneration passes. Separate generations have fresh MVIDs and PE timestamps;
  byte equality applies to each image's read/write snapshot, not separate builds.
- `cargo test --test cli_nominal_extended dependent_arities`: one test passes,
  verifies the original single transport parameter/origin remains intact and both
  typed entry points return 42.
- `cargo test -p neoclr-codegen --test linking dependent_arities`: one test passes,
  executes both fixture entry points natively with result 42.
- Raven main compiles the saved project with the full System.Runtime reference.
  `samples/metadata-forwarding/dependent-arities/Consumer.rvn` calls () -> int and
  (int,int) -> int through FunctionReflection forwarding. Both engines return 42.
- Complete SignalsDemo native execution exits 0 and prints:
  `signals: ordered subscriptions, duplicate handles, nullable arguments and removal passed`.
  Interpreter qualification is rechecked in this slice. Native emits the existing
  DAM2004 warning about reflection inside dynamic-dispatch implementations.
- API snapshot check: `python3 scripts/build-api-docs.py --check` passes. Website
  scope text reviewed/updated; no unrelated website build.

Use `dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
--extended-dependent-arities target/cli-dependent-arities-20261127/recheck` to
regenerate the authored fixture. Compile the saved project with Raven main's
`rvnc.dll neoclr --project`. Current build paths and exact input hashes are in
sha256.txt. Runtime invocations supply full core as --module and --object-root,
and target/cli-full-core-qualification-20261126/Seed.neoil as --system.
Interpreter: --execution interpreter --show-result. Native: --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
Signals additionally supplies Neo.Signals.dll as --module. Rust builds used
CARGO_INCREMENTAL=0 and the repository Xcode SDK.

No compiler source or Runtime Contract changes. Full-library compilation,
open/method-generic dependent combinations, public same-name nominal identity,
default-format simplification and final integration handoff remain open.
