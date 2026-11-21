# Primitive migration audit — 2026-11-21

This is prerequisite evidence and an implementation plan, **not new extended support**.
Base revisions: neoCLR b8a4f7083; Raven main 1a892cb7d. Compiler source remains unchanged
from the preceding source-root/property qualification; this uses that compiler with
the property slice's metadata DLL. See sha256.txt for exact artifacts.

The included ScalarProbe.rvn has Echo(sbyte) and an explicit narrowing conversion.
Using the same compiler/reference and sources:

- Existing native format: emission succeeds (exit 0, no diagnostics).
- Extended CLI: emission fails (exit 1) with NEOMETA003, `extended CLI signature outside
  supported structural profile`. There is no extended output. This verifies a real
  prerequisite separate from the full-core declaration guard, not an execution result.
- Two existing Rust primitive-reference linking tests pass: exactly one executable
  owner is required, and invalid memberless reference storage is rejected. These are
  baseline semantic constraints for the future persistence port, not extended tests.

Reproduction (repository .NET and Xcode SDK environments):

```sh
dotnet compiler/rvnc.dll neoclr --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/NativeProbe.dll docs/validation/cli-primitive-audit-20261121/ScalarProbe.rvn
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/ExtendedProbe.dll docs/validation/cli-primitive-audit-20261121/ScalarProbe.rvn
cargo test --lib primitive_reference_tests
```

The full-core System.SByte failure is already recorded in
../cli-properties-20261121/full-core.log; unchanged full-core compilation was not repeated.
No runtime code, compiler code, public API or accepted extension encoding changed.
See ../../design/extended-cli-primitives.md for inspected contracts, the proposed
storage-binding representation and executable acceptance criteria.
