# Imported enum boxing — 2026-11-27

The writer now admits explicit imported Int32 enum box, unbox.any and isinst operands
as ordinary scoped TypeRefs. The provider still supplies nominal enum storage; no
copied declaration, custom opcode, feature bit or Runtime Contract change is needed.

Two negative checks uncovered adjacent implementation gaps. Native selection omitted
unbox.any operand types used nowhere else, preventing an otherwise valid checked
query from compiling. Selection now retains those types. A CLI string operand also
needs its Object reference view before native boxed-value querying; the decoder now
materializes that view without changing the string's reference semantics.

## Validation

The C# test command --extended-imported-enum-boxes authors a provider with distinct
Int32 enums Choice/Other and an importing consumer. Exact snapshot round-trip and
stock .NET execution validate boxing, exact isinst identity, other-enum/null tests,
null unboxing and unrelated-string failure. Cross-enum unboxing is separately checked:
.NET returns 42, while neoCLR preserves its documented exact-enum InvalidCast outcome.
This is an existing alignment gap, not a new guarantee of full CLR equivalence.

The complete nominal metadata suite passes all 216 tests. Focused native tests cover Main and TypeTests (42), Null
(NullReference), Mismatch (InvalidCast) and OtherUnbox (InvalidCast). The existing native unit-box regression also passes. Each native
entry is compiled independently, so negative paths cannot depend on a retained box
producer. The Raven sample boxes full-core StringComparison and extracts its value
through an enum pattern; both engines return 42.

## Reproduction

- dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests --
  --extended-imported-enum-boxes target/cli-imported-enum-boxes-20261127
- cargo test --test cli_nominal_extended
- cargo test -p neoclr-codegen --test linking imported_enum_boxes
- rvnc.dll neoclr --project Consumer.rvnproj (saved here; source path is absolute).
- Execute RavenImportedEnumBoxes.dll with the full extended core as --module and
  --object-root, and target/cli-full-core-qualification-20261126/Seed.neoil as --system.
  Interpreter uses --execution interpreter --show-result. Native uses --execution jit,
  --jit-compiler target/debug/neoclr-codegen and --jit-host
  target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.
- python3 scripts/build-api-docs.py --check

Rust uses CARGO_INCREMENTAL=0 and the repository Xcode SDK. Wider enums, remaining
operation combinations, compiler implementation-library blockers, init-only emitter
propagation, default-format cleanup and final handoff remain open. No compiler source
change. The public API surface is unchanged; XML/manual scope and website status are
updated without a website build.
