# Function cast operands (2026-11-27)

A Raven function value can already travel through Object and be pattern-bound back
to its structural function type. Before this slice, the checked-in Consumer compiled
in Native format and returned 42 in both engines, while ExtendedCli failed with
NEOMETA003 for `reference.test` to `() -> Int32`. Baseline logs and commands are retained.

The writer now uses standard `castclass` and `isinst` with a function TypeSpec operand;
the Rust reader admits that existing structural signature in its cast-target resolver.
Canonical function null checks (`ldnull; ceq`, or `cgt.un`) lower to the existing
ReferenceIsNull operation, as native authoring does. The initial full-core JIT check
exposed that general ReferenceEqual does not admit callable operands in native
codegen. This slice preserves the null-test operation; general callable identity
codegen remains an independently unqualified path.
The existing 0x53 structural-function encoding and feature bit are unchanged. No
synthetic delegate TypeDef, runtime instruction, function representation, compiler
source change or new conversion semantics is introduced.

This follows [ECMA-335](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf), Partition III, type-token casts and tests, with the existing neoCLR function
signature replacing a nominal .NET delegate type. Exact function signature matching,
object identity, null preservation and terminal cast failure remain runtime contracts.
Unlike .NET's catchable InvalidCastException, neoCLR retains terminal InvalidCast.
The reference baseline is `tests/function_types.rs`, particularly
`function_object_roundtrip_preserves_value_and_reference_contracts`.

## Checks

- Host metadata authoring and exact extended snapshot round-trips.
- Rust extended fixtures: successful cast and test followed by invocation,
  signature mismatch returning null, null cast/test, terminal wrong-signature cast.
- The same six cases against the matching full core for each format, in both engines.
  Native files use the native core. The authoring fixture imports the actual Object
  definition, designates it as the native root and supplies its existing slot contract.
  A bare bootstrap CoreObjectType does not supply this dependency contract.
- Raven Object-to-function pattern-binding consumer in both neoCLR engines and .NET.
- Five focused cast regressions, structural literal-null `cgt.un` controls, and the
  existing native function/Object identity contract test pass.
- API documentation fingerprint check.

Run from the repository root after building the metadata test tool and both Rust
executables and synchronizing the metadata DLL/PDB beside the Raven driver:

```
python3 docs/validation/cli-function-casts-20261127/run.py
```

The project retains explicit ExtendedCli output selection and the existing full core
and ownership Runtime Contract. This is not qualification of functions as union
alternatives, byref callable signatures or every source conversion. Broader metadata
and compiler gaps, full-library compilation, default-format cleanup and handoff remain
open. No website build is needed for this persistence-only slice.
