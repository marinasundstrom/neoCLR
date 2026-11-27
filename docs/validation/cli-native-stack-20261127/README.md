# Native integer evaluation-stack authoring — 2026-11-27

Metadata authoring now normalizes IntPtr and UIntPtr to the same evaluation-stack
category. Raw `ldlen` uses that category rather than a length-only marker. Declared
parameter, return and local signatures remain unchanged. This aligns the authoring
validator with the existing extended CLI reader; no runtime implementation changed.

## Evidence

- `clr.log`: `ExtendedNativeStackChecks` authors raw `ldlen` array read/write/address,
  local, call and return flows, plus signed/unsigned native calls with all bits set.
  Exact image round-trip and .NET execution return 42. Reflection asserts IntPtr and
  UIntPtr return signatures remain distinct. An unconverted native return from an
  Int32 method is rejected by authoring.
- `rust.log`: `raw_native_stack_flows_preserve_storage_signatures` passes in the
  interpreter, using the checked-in `tests/fixtures/cli-native-stack/Consumer.dll`.
- `native.log`: `raw_native_stack_flows_execute_natively` passes on macOS ARM64.
- `regression-*.log`: existing compact native-array, native allocation-length and
  native-index metadata authoring/.NET controls pass. These are not full Rust suites.
- `raven.log` and `Consumer.rvnproj`: the sample compiles directly with Raven's
  neoCLR target and extended CLI output, against full extended System.Runtime.
- `raven-interpreter.log` and `raven-jit.log`: exact commands and observed exit 42
  for the direct Raven output. No opcode rewriting or authored caller is involved.
- `api.log`: API reference source and reference-assembly fingerprints pass.

The Raven sample is `samples/metadata-forwarding/native-stack/Consumer.rvn`.
It returns an array count through a nuint function and local, explicitly converts
it to int, and returns 42. Raw ldlen and high-bit flows are covered separately by
metadata-authored controls; the sample does not claim Raven emits every such flow.

## Reproduction

From the neoCLR root, using the installed .NET SDK:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-native-stack target/cli-native-stack-20261127/recheck
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended raw_native_stack_flows_preserve_storage_signatures
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking raw_native_stack_flows_execute_natively
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-native-stack-20261127/Consumer.rvnproj
python3 scripts/build-api-docs.py --check
```

The project snapshot uses local absolute paths; adjust these for another checkout.
Runtime commands and the seed/core/JIT artifacts are recorded in the execution logs.

## Limits

Storage identity is preserved, but native signedness is not a distinct evaluation
category. Conversion to Int32 remains explicit. This slice does not qualify mixed
I4/native arithmetic, change compiler emission, alter Runtime Contract settings, or
make extended CLI the default. Full-library compiler admission and final format/
handoff qualification remain open. Existing unaffected library failure evidence is
retained rather than treating these focused tests as full-library qualification.
