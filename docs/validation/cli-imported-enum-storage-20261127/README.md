# Imported enum managed storage — 2026-11-27

Provider-validated Int32 enums now participate in the loader's existing imported
value-storage classification. Existing initobj, ldobj and stobj encodings already
retain the nominal TypeRef. The previous slice's I4 stack adaptation bridges the
enum's nominal storage and CLI evaluation values. No copied definition, opcode,
feature bit or compiler change is needed.

## Validation

- C# --extended-imported-enum-storage authors two distinct imported enums. Main
  initializes Choice through its address, checks zero, writes undefined -1 through
  a managed reference, copies it, overwrites the original with 42 and checks both
  values. Exact snapshot round-trip and stock .NET execution return 42.
- A mutated ldobj reads Choice from a ByRef<Other> argument. Runtime decoding rejects
  it with a CLI evaluation-stack type mismatch, despite equal Int32 underlying types.
- Focused interpreter and native tests execute the positive consumer with result 42.
- The Raven sample uses full-core StringComparison, default initialization, ref
  arguments, reads, writes and copy isolation. Both engines return 42. Named and
  undefined values retain the prior semantics.
- API source/reference fingerprints pass. XML/manual scope and website text are
  updated; no guest API change or website build. The preceding 214-test nominal
  suite remains evidence for unchanged stack lowering; focused tests cover this
  provider storage-admission change.

## Reproduction

Generate fixtures using the metadata C# test project with
--extended-imported-enum-storage target/cli-imported-enum-storage-20261127.
Run cargo test --test cli_nominal_extended imported_enum_addresses and
cargo test -p neoclr-codegen --test linking imported_enum_storage.
Use the saved Raven project with rvnc.dll neoclr --project; source is
samples/metadata-forwarding/imported-enum-storage/Consumer.rvn.
Run RavenImportedEnumStorage.dll with full core as --module and --object-root,
and --system target/cli-full-core-qualification-20261126/Seed.neoil.
Interpreter: --execution interpreter --show-result. Native: --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
Rust builds used CARGO_INCREMENTAL=0 and the repository Xcode SDK.

The nominal type of a managed address remains exact; this is not permission to
reinterpret an enum as Int32 or another enum through a managed reference. Imported
enum boxing and type tests, arrays and other operation combinations are not qualified
by these tests. Full-library compiler blockers, init-only emitter propagation,
default-format cleanup and final handoff remain open. Runtime Contract settings and
format defaults are unchanged.
