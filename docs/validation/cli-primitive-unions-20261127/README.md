# Primitive unions and exact native payload identity (2026-11-27)

The baseline audit compiles generic-function, Int64 and String union consumers in
Native format but rejects ExtendedCli persistence. Using the matching native core,
all three baseline consumers return 42 in both engines. The first exploratory runtime
attempt used the wrong core format; only `baseline-execution-native-core.json` is
qualifying baseline execution evidence. Generic-function alternatives remain separate.

## Implemented mapping

The C# writer/reader now admit all 14 currently authorable scalar/String primitive
kinds inside union signatures. Standard CLI primitive element encodings compose
inside the existing union TypeSpec extension. Ordinary CLI has no structural union
signature: this preserves neoCLR's extension, not .NET binary compatibility. There
are no new metadata tags, feature bits, compiler options or language semantics.
Intersections and structural method bounds retain their existing eligibility rules.

Primitive pattern tests persist through ordinary `isinst`; the reader retains its
boxed-object result type. `unbox.any` can consume existing union storage. Comparisons
against literal null lower to the native null-test operation, including `isinst`
results; this does not admit arbitrary union reference equality. The backend recognizes
the private initialized null-local load/pop pair retained for CLI instruction mapping.

Native compact union tags now cover the missing narrow, unsigned and native integers,
keeping tag 4 reserved for mixed reference storage. Banked unions retain original
metadata type identities alongside lowered storage categories, so UInt32/Int32 and
UInt64/Int64 never become the same alternative merely because their machine storage
matches. Injection, tests, extraction and widening use those identities. Narrow values
normalize before injection, and Boolean/narrow extraction restores CLI Int32 stack
semantics. Numeric payloads remain separate from traced references. Existing managed
layouts/GC tracing are preserved; these tags are private backend details.

## Validation and limits

- Host tests cover all 14 primitive signatures, exact snapshots, imported forwarders,
  and unchanged intersection/constraint rejection.
- The Raven sample exercises all 14 kinds through local, argument, return, pattern
  and unbox paths, including negative, wide, unsigned, floating and UTF-8 string values.
  Native and ExtendedCli each return 42 in interpreter and native/JIT execution.
- The native identity fixture runs through the shared executable host and interpreter.
  Eight signed/unsigned/narrow/native cases check mismatching tests, exact extraction,
  direct bank injection and widening into unions also containing Double and String.
- All 12 native backend union tests pass, including managed-root/GC tests; three
  literal-null reader regressions and four isinst reader regressions pass.
- The previous closed-function-union host regression and API fingerprint check pass.

The full Raven .NET control compiles but terminates with BadImageFormatException in
Test_nint. A separately compiled copy skipping the two native-integer calls returns
42. This is a localized compiler discrepancy retained for integration, not successful
full .NET qualification; no Raven compiler source is changed. `run.py` asserts the
recorded macOS diagnostic as well as the successful subset result. Native and
ExtendedCli neoCLR controls still execute all 14 cases.

Run `python3 docs/validation/cli-primitive-unions-20261127/run.py` after building both
Rust executables and the metadata test tool. It synchronizes the bridge beside Raven,
uses explicit Runtime Contract configuration, records commands/results and hashes,
and requires both-engine success. Referenced full cores/host are existing qualified
development artifacts. The codegen test's actual native execution is independently
recorded in `backend-regressions.log`; compile-only success is not its oracle.

Full-library/default-format/handoff gates and open function alternatives remain open.
