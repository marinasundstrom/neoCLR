# Extended checked arithmetic — 2026-11-27

The operation-family audit reproduced a missing extended `add.checked` case. This
slice maps the existing six native checked arithmetic operations to their standard
CLI bytes (D6–DB). C# authoring writes those bytes; the Rust CIL parser and both CLI
lowering paths produce existing checked runtime instructions. Signedness follows the
opcode. I4/I8/native-integer evaluation widths are preserved; floating operands and
stack underflow reject. No arithmetic engine or new extension flag is introduced.

The existing CheckedArithmeticChecks matrix supplies 108 ordinary .NET controls and
extended images: six operations × Int32/UInt32/Int64/UInt64/IntPtr/UIntPtr × success,
overflow and signedness-sensitive bit cases. The interpreter and native backend
exercise all 108 fixtures. Successful cases return 42; overflow is OverflowException
on .NET and terminal ArithmeticOverflow on neoCLR. Exact extended snapshots pass.
SDK negative stacks (empty, one operand, mixed widths, floats and strings) reject on
ordinary, native and extended export. A separate malformed floating-opcode image
checks typed runtime loading without allowing a caller-signature mismatch to mask the
arithmetic check. Underflow also rejects.

The direct Raven sample passes all six operations across signed/unsigned 32/64-bit
types; a separate overflow sample fails terminally. Both compile to extended output
and execute against full extended System.Runtime in interpreter and JIT modes. The
retained NativeWidthProbe.rvn fails source binding for nint/nuint arithmetic (RAV0024).
Its diagnostics are not successful Raven coverage; API-authored native-width cases
cover runtime persistence/execution independently. Compiler ownership remains unchanged.

## Validation

- 108 .NET reference executions and exact extended snapshots.
- 236 nominal metadata tests, including the 108-case interpreter matrix and malformed input.
- 28 CIL decoder tests, plus 2 arithmetic and 4 bitwise regression tests.
- One native backend matrix test covering all 108 images.
- Raven success=42 and ArithmeticOverflow in both interpreter and JIT.
- API reference/source fingerprints pass; no website build required.

Two stale pre-existing test expectations were fixed in separate commits: MethodSpec
ldftn admission, and using already-supported div.un as an invalid instruction. The
checked-opcode rejection expectations were updated with the implementation. A native
matrix harness initially expected exit 42 even for its expected overflow cases; it
now expects terminal exit 1 and verifies the ArithmeticOverflow diagnostic.

Reproduce on the tested macOS ARM64 toolchain from the repository root:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-checked-arithmetic /tmp/checked-extended-fresh
# Copy generated fixtures into tests/fixtures/cli-checked-arithmetic when regenerating.
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended --test cil --test cli_extended_arithmetic --test cli_extended_bitwise
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking extended_checked_arithmetic_executes_natively -- --exact
python3 docs/validation/cli-checked-arithmetic-20261127/run.py
python3 scripts/build-api-docs.py --check
```

The C# generator requires a fresh destination. Sync the matching metadata DLL into
Raven's driver before compiling and build runtime/codegen binaries first. The runner
uses recorded checkout-specific SDK/core/seed/JIT paths. Results/logs/hashes identify
artifacts. No 32-bit backend qualification or performance claim is made.

Existing [.NET/native checked arithmetic research](../checked-arithmetic/README.md)
remains the semantic reference. Checked conversions, constrained calls, pointer casts,
tuple stores, full-library compilation and default-format/handoff gates remain open.
