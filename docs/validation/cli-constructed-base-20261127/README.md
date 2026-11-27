# Local constructed class bases — 2026-11-27

A direct Raven `Derived : Base<int>` probe exposed a prerequisite for constructed
external ancestry: the extended writer used a bare TypeDef for a local generic base,
losing its arguments. The retained before.log records the resulting reader rejection.

Local constructed bases now use ordinary TypeDef.Extends -> GENERICINST TypeSpec,
with type arguments scoped to the derived declaration. Both readers validate ancestry
after TypeSpecs are available. Runtime field-offset calculation follows constructed
local ancestors by definition name and arity, preserving their own fields and generic
substitution. No wrapper, extension flag, new instruction or type-system change.

## Qualification

- clr.log: .NET execution and exact metadata round-trip for Base<T> -> Middle<T> ->
  Leaf, constructor chaining, private generic storage, an added inherited field and
  an override invoked through Base<int>. Same-named Base<T,U> appears first and must
  not be confused with Base<T>. Reflection verifies Leaf's Int32 base argument.
- The C# reader and runtime reject patched out-of-scope VAR, forbidden MVAR and a
  cyclic constructed base. These are negative metadata controls, not rewritten
  executable consumers.
- nominal-suite.log: all 232 nominal metadata tests pass on the final fixture/code.
- native.log: the same authored storage/override fixture returns 42 natively on
  macOS ARM64.
- compile.log, interpreter.log, jit.log, results.json and hashes.json: the direct Raven
  sample compiles against full extended core and returns 42 in both engines. It covers
  base construction and inherited generic Read; the richer override/arity checks are
  covered by the authored fixture. No opcode normalization or authored caller.
- api.log: API reference fingerprint validation passes.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-constructed-base target/cli-constructed-base-20261127/recheck
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking constructed_class_bases
python3 docs/validation/cli-constructed-base-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Rebuild both runtime executables after source changes before running the Raven script.
The runner/project use this checkout's SDK/core/seed/JIT paths; adjust them elsewhere.

Constructed external ancestry, including a nongeneric imported class whose ancestors
are generic, remains a separate migration gap. Native APIs already support broader
ancestry; this is incomplete persistence coverage, not a new exclusion from the type
system. Compiler source, Runtime Contract settings and format defaults remain unchanged.
Full-library compilation/execution and final handoff gates stay open.
