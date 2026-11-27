# Imported constructed class bases — 2026-11-27

Existing external generic class-base contracts now persist as ordinary GENERICINST
TypeSpec Extends with a provider-scoped TypeRef. The declaring class's generic argument
origins are retained. The C# reader validates reference category and argument scope;
the runtime resolves the exact provider, validates class kind/arity and counts its
own and inherited instance fields. Fields stay on their declaring TypeDefs.

Provider ancestry may itself contain local or external generic constructions. Layout
counting follows declaration identity, with cycle/depth checks and rejection of
ambiguous scoped references. Generic arguments remain in the actual runtime base
signature for ordinary linking, storage substitution and override validation. Field
counting does not erase them or replace linking with a name-only layout guess.

## Validation

- clr.log: .NET execution and exact snapshots for a provider Base<T> : Ancestor<T>,
  consumer Derived<Unused,T> : Base<T>, and concrete Leaf. The external base uses
  VAR 1 rather than VAR 0. Provider-private fields, a local inherited field,
  constructor chaining and a virtual override return 42. Reflection verifies the
  provider assembly and Int32 base argument.
- nominal-suite.log: all 233 tests pass in the final nominal metadata suite, including missing provider,
  sealed/interface/value base and out-of-scope argument rejection. Existing
  nongeneric and local constructed ancestry tests remain in the suite.
- native.log: the authored provider-layout/override fixture returns 42 natively on
  macOS ARM64.
- GenericBase.log, GenericBaseConsumer.log, interpreter.log, jit.log and results.json:
  direct Raven two-assembly compilation against full extended core and execution
  return 42 in both engines. The consumer forwards U to the imported base, adds local
  storage and overrides Read in a concrete leaf, invoked through Base<int>.
- hashes.json identifies the tested Raven artifacts/toolchain. api.log records API
  reference fingerprint validation.

No compiler source changes, opcode rewriting or authored Raven caller are involved.
The .NET control uses ordinary CLI generic inheritance; no additional extension flag
or runtime type-system rule is introduced.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-constructed-base target/cli-imported-constructed-base-20261127/recheck
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking imported_constructed_class_bases
python3 docs/validation/cli-imported-constructed-base-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Rebuild runtime executables after runtime changes. The runner uses checkout-specific
SDK/core/seed/JIT paths; adjust them on another machine. The checked-in fixture is the
final authored version with negative provider variants. Full dependent-library builds,
other unqualified metadata combinations, format defaults and final integration handoff
remain open. Runtime Contract configuration and Raven semantics are unchanged.
