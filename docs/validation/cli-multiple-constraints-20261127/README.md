# Multiple nominal method bounds — 2026-11-27

## Multiple nominal method bounds (2026-11-27)

Extended GenericParamConstraint tables now permit repeated parameter owners with
distinct nominal targets, using ordinary CLI rows. Method authoring retains the full
list of class/interface requirements. Both readers reject duplicate owner/target pairs,
unsorted owners and multiple resolved class bounds; existing category conflicts and
runtime generic-argument conformance remain enforced. A class plus two interfaces
round-trips and executes on .NET and both neoCLR engines. No new extension flag,
constraint semantics or opcode is introduced.

Raven imports the API-authored three-bound method and calls it with a conforming
imported class in interpreter and JIT against full extended core. Source-level Raven
conjunction declarations are a separate remaining gap: NeoClrCallableDefinitionBuilder
uses a structural intersection constraint for multiple source bounds. The retained
probe returns 42 on .NET but extended writing rejects its structural bound. Do not
flatten it into nominal rows and erase its native structural representation merely
to pass this slice. Structural TypeSpec constraint persistence is the next mapping.

The old DuplicateOwner negative fixture now duplicates the target as well: repeating
only the owner with a distinct interface/class bound is valid. Updated tests still
reject real duplicates, conflicting class bounds and an argument satisfying only the
class requirement. Compiler source, Runtime Contracts and output defaults are unchanged.
Full-library/default-format/handoff gates remain open.

## Evidence and reproduction

- Authoring: class plus two interfaces, exact snapshot, three retained facade bounds,
  ordinary .NET invocation=42, duplicate and multiple-class snapshot rejection.
- Twelve constraint-focused nominal runtime tests pass, including violated argument,
  multiple-class/duplicate rows and prior local/imported/category/function bounds.
- Native backend control returns 42 on macOS ARM64.
- Full-core API provider plus Raven importing caller returns 42 in interpreter/JIT.
- Separate StructuralIntersectionProbe.rvn compiles/runs on .NET (42); the recorded
  extended failure is not successful neoCLR source-declaration qualification.
- API reference/source fingerprints checked. No website build or performance claim.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-multiple-constraints target/cli-multiple-constraints-20261127/authored
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended constraint
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking multiple_nominal_method_constraints
python3 docs/validation/cli-multiple-constraints-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Build runtime/codegen and sync matching metadata DLL/PDB into Raven's driver first.
The runner authors a separate full-core provider without an executable entry point,
compiles the Raven caller and records both engine results and artifact hashes.
The generator's optional third argument selects that core; its .NET invocation control
runs only for the default host-core fixture. Regenerate the old DuplicateOwner fixture
with --extended-nominal-constraints; it now repeats both owner and target.

The retained structural probe is compiled for .NET using rvnc --framework net10.0
--output-type console, then run with dotnet. Its extended attempt used the same
full-core configuration before the consumer was changed to the importing caller.
NeoClrCallableDefinitionBuilder.DefineMethod maps its conjunction to a
structural intersection; preserving that TypeSpec identity remains future work.
