# Extended checked conversions — 2026-11-27

## Checked conversion persistence (2026-11-27)

Extended CLI now writes and reads all twenty standard `conv.ovf.*` and
`conv.ovf.*.un` instructions using the existing checked-conversion runtime operations.
The destination is signed/unsigned 8/16/32/64-bit or native-sized integer; `.un`
controls source interpretation. Nominal loading accepts I4, I8, native int and F,
rejects reference operands and underflow, and normalizes results to CLI stack widths.
No extension flag or numerical engine policy changes. .NET OverflowException remains
neoCLR terminal ArithmeticOverflow, preserving exception-free semantics.

The 852-case .NET reference matrix covers bounds, signedness, fractional floating
inputs, NaN and infinities. Extended snapshots round-trip exactly; all cases pass
interpreter and native backend execution on macOS ARM64. Direct Raven samples qualify
26 nonidentity checked casts and overflow in interpreter and JIT against full extended
System.Runtime. Raven currently rejects double-to-nint/nuint casts before emission;
API-authored native-width cases qualify persistence independently. Runtime Contract
configuration and compiler source are unchanged. No 32-bit qualification is claimed.

Constrained calls, pointer casts and tuple stores remain inventoried follow-up.
Retired array reserve is not restored. Full-library, default-format and handoff gates
remain open.

## Validation and reproduction

- C# generator: 852 ordinary .NET executions and exact extended snapshots; invalid
  empty/reference stacks rejected by ordinary, native and extended export.
- Full focused suite: 237 nominal metadata tests and 29 CIL decoder tests pass.
- Six native backend tests cover all 852 fixtures, grouped by source representation.
- Additional loader test rejects reference operands and underflow.
- Raven Success returns 42 and Overflow reports ArithmeticOverflow in both engines.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-checked-conversions /tmp/conversions-fresh
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended --test cil
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking extended_checked_conversion_
python3 docs/validation/cli-checked-conversions-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Use a fresh generator destination; sync matching metadata DLL/PDB into the Raven
compiler driver and build the runtime/codegen binaries before the Raven runner.
The runner records checkout-specific core, seed, driver and JIT-host paths/hashes.
The isolated FloatingNativeProbe project records unsupported source casts; its
failure is not successful execution coverage. The sample avoids those two casts and
identity conversions. No Raven compiler source changes are included.

Existing [checked conversion research](../checked-conversions/README.md) supplies
the .NET semantic reference. The stale field-attribute owner test discovered during
validation was corrected in a separate commit, without changing runtime semantics.
