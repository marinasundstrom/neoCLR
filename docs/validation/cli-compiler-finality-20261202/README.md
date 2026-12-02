# Raven finality integration — 2026-12-02

Raven's NativeMethodSymbol now projects MethodInfo.IsFinal through the supported
host introspection view. No reader-definition access, metadata flag changes,
source-level relaxation or format-default change is involved. Both repositories
started clean at Raven 723568848 and neoCLR 5a0f6ca3a. The driver and independent
metadata probe were rebuilt with NeoClrMetadataProject pointing at the current
neoCLR metadata project. Raven commit `350bb2974` contains the projection, regression
probe and bootstrapping procedure update; hashes identify the exercised driver, bridge and runtime.

The new --method-finality-import regression failed before the fix on generic
Box<T>.Apply and passes afterward. It compares final/virtual flags with actual CLR
reflection, checks constructed owner/method views, final property accessors,
nonfinal ordinary/overridable methods, abstract interface declarations and the
production ArrayList<T>.Count versus Capacity getters. Property accessors are
queried through their property symbol, consistent with the compiler API.

The old Count project fails lowering before the fix; Capacity compiles. With the
fix, Count compiles. Export its forwarding function publicly for a separate
consumer, which creates a real ArrayList<int>, adds an item and reads Count through
the compiled provider. The consumer returns 42 in interpreter and JIT using the
full extended core. The JIT emits the existing DAM2004 retention warning. Two
adjacent ordinary .NET tests pass. No Rust build or cache change was needed.

## Full-library checkpoint

Recompile all source files for the four previously failing implementations with
the current driver/bridge and existing full-core/abstraction artifacts. Inspect
libraries-results.json: runner exit 0 does not imply compiler success.

- Neo.DependencyInjection: compiles successfully.
- Neo.Configuration: fails symbol-only callable admission for SubscribeReload.
- Neo.Logging: fails symbol-only callable admission for HashMap.Find.
- Neo.Options: fails symbol-only callable admission for HashMap.Find.

Finality projection is a qualified prerequisite, not completion of the full-library
gate. The remaining Import predicate and generic-virtual admission still require
focused investigation. Full fresh class-library compilation, real consumers in
both engines, default-format cleanup and combined bootstrapping remain open.
The core and abstraction dependencies were retained from the linked prior full
checkpoint; this does not claim a fresh build of every class-library component.

## Reproduction

Build Raven.Compiler (net10.0) and tools/NeoClrMetadataProbe with:
-p:NeoClrMetadataProject=/Users/robert/Projects/neoclr/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj
and -p:WarningLevel=0. Run the probe with --method-finality-import, the Count project
and the full-core path recorded in the copied project. Compile the copied projects
with rvnc neoclr --project, preserving their recorded sources and reference paths.
Exact engine commands and hashes are in execution-results.json and hashes.json.
Run run-libraries.py from the neoCLR root for the current full-library checkpoint.
The before-fix logs are historical observations, not current expected failures.
