# Metadata contract failure audit — 2026-11-14

Author-directed follow-up to the cleanup slice. The baseline at `4ee6f6f66` had
185/197 passing C# metadata groups; the identical 12 failures were already recorded
on `31983005c`. This change fixes the failures without changing Raven semantics,
Runtime Contract settings, execution opcodes, metadata encoding or resource limits.

## Decisions for all 12 failing groups

| Failing group | Finding | Fix and retained checks |
| --- | --- | --- |
| Generic instantiated and forwarded calls | Stale expectation after CLI Boolean/I4 alignment | Accept and execute I4-to-Boolean generic calls; reject I8 in CLI/native writers. |
| Concrete value overrides retain direct dispatch | Test harness exceeded the 4096-field input limit | Move the tiny CLR override definitions to a dedicated fixture assembly. Preserve concrete managed receiver and direct-dispatch assertions. |
| Member custom attributes and classless discovery | Same oversized test assembly | Move enum/attribute inputs to the small fixture. Preserve CLI/native attribute identity, constructor, payload and invalid-target checks. |
| Core-marked namespace function binding | Same oversized test assembly | Move marked/unmarked namespace containers and marker attribute to the small fixture. Preserve core selection, unmarked rejection and declared Boolean/Int32 signature mismatch rejection. |
| Open method-parameter constrained calls | Implementation loses a primitive's nominal owner by implicitly converting it back to its scalar signature | Retain the selected local nominal owner during bound validation. Direct/inherited bounds succeed; a different primitive without the bound is still rejected. |
| Pointer signature round trips and introspection | Implementation counts a synthetic method-function wrapper as an extra persisted component | Give method components their full existing depth-16 budget. Return, parameter and FunctionType views share identity; depth-17 pointers and unsupported structural pointer uses remain rejected. Nested/public function projection limits are unchanged. |
| Imported special constraints | Stale expectation that importing constrained native types is unsupported | Import ReferenceBox, accept String and reject Int32. Keep category conflicts, constructor checks and ordinary CLI execution. |
| Text override references | Stale System.Char spelling after grapheme identity moved to System.Character | Use canonical Character; preserve override/constructor/owner rejection checks. No Char alias is introduced. |
| Interface declarations | Stale rejection of static interface helpers and generic abstract members | Emit and execute a static helper on CLR; inspect the generic method definition. Keep invalid constructors, fields, cycles, bodies and malformed native metadata checks. |
| Typed argument stores bounds and caller isolation | Stale Boolean/I4 rejection | Execute Boolean into Int32 argument storage and retain caller isolation. Reject I8 and invalid/uninitialized slots. |
| String signatures literals locals and rejected operands | Stale rejection of reference Ceq | Execute String reference comparison on CLR and accept native emission. Keep String arithmetic, integer storage and malformed literal rejection checks. |
| Generic signature recognition and constraint rejection | Mixed: stale category-constraint rejection, plus a real invalid bound accepted | Recognize and preserve supported special flags. Reject the CLI Module pseudo-type as a nominal method bound; retain malformed signatures, variance and index rejection. |

The three reader fixtures are small, independent C# inputs in
`tools/metadata/NeoCLR.Metadata.ContractFixture`; limits were not raised to make
tests pass. General type/method constraint tests continue to qualify real nominal
bounds, independently of the malformed Module-bound fixture.

## Contract comparison

The CLI Boolean evaluation category remains I4, while declarations retain Boolean
identity. Existing [Boolean alignment research](../cli-boolean-stack-20261114/README.md)
and [reference comparison evidence](../cli-reference-branches-20261114/README.md)
apply. Generic instantiation must reject arguments which fail their bounds, as in
[MethodInfo.MakeGenericMethod](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.methodinfo.makegenericmethod?view=net-10.0).
The fix restores bound validation using neoCLR's explicit nominal primitive owner;
it does not infer interfaces from a primitive's name. CLI special flags and the
Module pseudo-type follow ECMA-335 II.10/II.22. Reference equality uses the existing
CLI [Ceq operation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ceq?view=net-10.0).

The depth-16 inspection budget is a neoCLR resource bound, not a CLR type-system
rule. This correction makes the synthetic callable view consistent with the same
already-admitted method components; it does not expand persisted signatures.

## Validation

Final results and exact commands are recorded alongside this document. The C#
harness passes all 197 groups, including CLR execution and native round trips.
Raven's existing Boolean source fixtures are reused for both execution engines;
no compiler source or fixture bytes are changed. Focused Raven pointer/constraint
checks use the patched metadata project on unified main. API snapshot validation
covers the unchanged guest API selection; corrected host behavior is documented
manually. No website build is needed for this fix.


Results: **197/197** metadata groups; **23/23** Raven focused tests on net11.0;
Raven Boolean interpreter/native tests pass in both persistence formats (23 input
cases per format per engine); API fingerprint check passes. Historical baseline
logs remain unchanged in `../cli-finally-20261114/`. Source/fixture identities are
pinned in `provenance.json`; logs have trailing whitespace/blank lines removed.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -p:WarningLevel=0
dotnet test ../Raven/test/Raven.CodeAnalysis.Tests/Raven.CodeAnalysis.Tests.csproj -p:WarningLevel=0 -p:UseRavenCoreReference=false -p:NeoClrMetadataProject="$PWD/tools/metadata/NeoCLR.Metadata.Experimental/NeoCLR.Metadata.Experimental.csproj" --filter 'FullyQualifiedName~PortablePointerSignatureTests|FullyQualifiedName~SpecialTypeConstraintMetadataTests|FullyQualifiedName~SharedTypeConstraintTests'
cargo test --test cli_booleans
cargo test -p neoclr-codegen --test linking raven_booleans_execute_natively_in_both_formats
python3 scripts/build-api-docs.py --check
```

.NET commands used `/Users/robert/.dotnet`; native tests used the Xcode macOS 26.2
SDK/default toolchain on macOS arm64. Existing compiler build warnings and
unaffected Rust dead-code warnings are retained in the logs.
