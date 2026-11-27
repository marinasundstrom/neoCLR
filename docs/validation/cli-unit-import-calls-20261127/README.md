# Imported result shape — 2026-11-27

Extended CLI readers now retain the actual MemberRef result shape as an explicit
FunctionImport.no_result value for globals, nominal members and constructed owners.
The linker compares that shape after generic substitution rather than inferring
no-result from runtime Void. The standard CLI signature already distinguishes raw
VOID from a nominal unit value; no persistence extension or instruction is needed.

The native serialized import contract adds optional no_result. Missing values keep
legacy inference (Void means no result); new CLI imports always supply true/false.
This avoids rewriting old native fixtures while preserving unit-valued imports.
Older strict native readers reject the added field; Rust struct-literal authors must
supply it. Return types still do not distinguish overloads. Exact assembly, namespace,
owner, parameters and result checks remain in place. No compiler source or Runtime
Contract changes were required.

Validation:
- C# --extended-unit-binding emits an imported unit-valued call and a no-result call,
  with exact inspection snapshots and the existing local CLR control.
- Interpreter imported_unit_binding test returns 42, rejects a patched no-result
  contract for the unit-valued function, and verifies native JSON round-trip plus
  legacy absent-field compatibility for the ordinary no-result function. Existing
  missing-provider/wrong-scope/wrong-category controls still reject.
- Native imported_unit_binding test returns 42 for the same image.
- Raven main builds Library.rvnproj then Consumer.rvnproj. The library exports
  Identity<T> and NoResult; the consumer instantiates Identity<unit> across assembly
  boundaries and consumes its value. Both engines return 42 against full System.Runtime.
- Existing imported constructed-method positive/negative tests pass. The complete
  cli_nominal_extended suite passes: 208 tests, no failures.

Run the saved projects with rvnc.dll neoclr --project. Run RavenUnitImportCalls.dll
with --module RavenUnitProvider.dll and full System.Runtime from sha256.txt, using
that core as --object-root and target/cli-full-core-qualification-20261126/Seed.neoil
as --system. Interpreter uses --execution interpreter --show-result. Native uses
--execution jit --jit-compiler target/debug/neoclr-codegen --jit-host
 target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

Signals duplicate-type validation and full-library/default-format/handoff gates
remain open. This closes the imported unit-valued call gap recorded in the preceding
unit-storage slice; it does not qualify complete Signals execution.
