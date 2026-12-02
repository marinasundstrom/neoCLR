# Generic final callable contracts — 2026-12-02

Raven commit `232b707ff` supplies the host metadata API's explicit isFinal contract
for final new-slot implementations. The matching SDK change models them as ordinary
private reference nodes while retaining virtual-call dispatch and receiver checks,
like reader-backed imports. No dependency flags, public source semantics, Runtime
Contract settings or format defaults are changed. Ordinary nonfinal generic virtual
slots remain rejected. Binary host consumers must be rebuilt with the new SDK.

## Passing evidence

- Metadata --method-finality passes before the change, then gains authored generic
  final calls, interning/conflict/rejection checks, snapshot roundtrip and real CLR
  execution returning 42; a null receiver still throws NullReferenceException.
- Adjacent --authored-references passes. API source/reference fingerprint validation
  (`scripts/build-api-docs.py --check`) passes without running RavenDoc.
- Raven --generic-final-call-import with the recorded Logging project first fails
  with the class-slot error, then emits concrete, constructed-owner and interface
  NullLogger.BeginScope<T> calls. The earlier --method-finality-import still passes.
- Both production consumer projects compile with the matching rebuilt driver.
- Configuration, DependencyInjection and Options still compile against retained
  full-core/abstraction artifacts. This is not a fresh entire-class-library build.

## Remaining failures (not qualified)

- Logging now fails with `imported generic signature requires complete construction`.
- Consumer, which includes NullLogger<int>, fails both interpreter and JIT loading:
  ``unsupported external type in nominal profile: Neo.Logging.NullLogger`1``.
- Concrete, which omits that constructed receiver but retains concrete and interface
  generic calls, fails both engines with `imported MethodSpec requires a generic
  global or nominal-owner MemberRef`.

The failures are retained verbatim. Emission success is not runtime qualification.
The next work belongs to imported generic signature encoding and runtime nominal/
MethodSpec loading. Complete integration before returning to ordinary porting; no
output-format cleanup is justified by this checkpoint. The adapter has no Raven
implementation yet, so the current compiler correction is C# only.

## Reproduction

Build the metadata test executable and run --method-finality and
--authored-references. Build the Raven probe and driver with NeoClrMetadataProject
pointing at the matching SDK; use the commands documented in the probe README.
Compile the copied projects via rvnc neoclr --project. Run run-libraries.py from the
neoCLR repository root and inspect individual exit codes, since runner exit zero is
not a success aggregate. Engine commands, exit codes and exercised binary hashes
are retained. No Rust build, cache cleanup or RavenDoc generation was performed.
