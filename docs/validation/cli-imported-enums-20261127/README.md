# Imported Int32 enum conversion — 2026-11-27

Extended emission now erases explicit imported Int32 enum conversion pseudo-operations
just as it erases local enum conversions: CLI already represents the value as I4 on
the evaluation stack. Runtime lowering consults the existing exact-provider enum
classification when adapting storage/calls to that stack. Nominal enum values remain
nominal in locals, arguments and returns. Definitions are not copied and no metadata
feature bit or instruction is added. The ordinary .NET enum behavior, including
undefined values, is preserved.

## Validation

- C# --extended-imported-enums authors a provider enum and static Echo method, plus
  a consumer with an enum local and cross-assembly call. Exact snapshots pass and
  the same extended PE executes on .NET. Main checks Int32.MinValue, -1, 0, named
  value 42, undefined value 99 and Int32.MaxValue, returning 42 only when all survive.
- Interpreter imported_enums test executes Main and verifies wrong-category rejection.
  A same-name enum in a different assembly does not rescue a struct supplied under
  the expected provider identity. Existing imported-enum attribute tests also pass.
- Native imported_enums test executes the same Main with result 42.
- The complete nominal metadata suite is run because common stack adaptation helpers
  now receive the provider classification: all 214 tests pass. Results are retained in nominal-tests.txt.
- Unchanged Raven code from the audit now compiles as ExtendedCli and returns 42 in
  both engines against full extended System.Runtime. The checked-in sample is
  samples/metadata-forwarding/imported-enums/Consumer.rvn. The preceding audit retains
  the successful native-format and ordinary .NET controls.
- API fingerprints pass; host XML/manual scope and website text are updated. No guest
  API signature or compiler source changes, and no unrelated website build.

## Reproduction and limits

Run the C# test project with --extended-imported-enums target/cli-imported-enums-20261127.
Run cargo test --test cli_nominal_extended and cargo test -p neoclr-codegen --test linking
imported_enums. Rust builds used CARGO_INCREMENTAL=0 and the repository Xcode SDK.
Build the saved Raven project using rvnc.dll neoclr --project, with the matching
metadata DLL in the driver. Run with full core as --module and --object-root, and
--system target/cli-full-core-qualification-20261126/Seed.neoil.
Interpreter: --execution interpreter --show-result. Native: --execution jit
--jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

This slice qualifies imported enum conversions, locals and direct call/return flows.
Imported enum boxing, type tests, managed-address storage, wider underlying types
and remaining storage combinations remain separately unqualified; their guards are
not removed here. Full-library compiler blockers, init-only emitter propagation,
default-format cleanup and final integration handoff remain open. Runtime Contract
and project format settings are unchanged.
