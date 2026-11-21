# Nominal initobj operands — 2026-11-21

Standard initobj now persists local nominal TypeDef and supported imported TypeRef
operands, alongside existing scoped TypeSpecs. This reuses ECMA-335 III.4.5 semantics:
zero value storage and clear reference storage without calling a constructor.
[Primary specification](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
The existing runtime initialization operation and Object/ValueType hierarchy are unchanged.

## Evidence

- `Consumer.rvn` in `samples/metadata-forwarding/nominal-initialization` compiles with
  Raven source 5cadb9164 plus the current metadata DLL. Two actual extended-PE entries
  default a fresh struct and reset a previously nonzero struct; both return zero.
- The authored image adds live class-reference and Object-reference null resets.
  All four entries agree with actual .NET execution; snapshot round-trips are byte-exact.
  Core Object tokens reuse the short-form signature's scoped TypeRef. The new path
  exposed a duplicate Object-row bug, now fixed in the writer's shared import helper.
- Both engines execute all six entries. Five malformed controls reject: nil TypeDef,
  module TypeDef, mismatched local/operand type, method-token family, and bare generic
  TypeDef lacking arguments. Fresh local address/initialization remains an indivisible
  checked pair; no general uninitialized-pointer relaxation is introduced.
- All 68 nominal metadata tests and 203 C# metadata contract groups pass. Native
  initobj regressions also retain existing generic initialization coverage. See logs.
- API source/reference fingerprints pass. No unrelated website build or full-core
  rerun: the existing 263-source ReadOnlySlice<T> gate is not changed by this slice.

## Reproduction

Use the repository .NET and Xcode SDK environments:

```sh
dotnet target/cli-nominal-initialization-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenNominalInitialization.dll samples/metadata-forwarding/nominal-initialization/Consumer.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal-initialization fresh/authored
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking initobj
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Runtime Contract configuration and target ownership are unchanged. Raven compiler
source and emission semantics do not change. Imported value operands keep the existing
resolved ordinary-struct/Character admission; this slice tests TypeRef initialization
with Object, not a new imported-storage matrix. Imported enum/other primitive storage,
unbound primitive operands, imported generics, MethodSpec and memory views remain gaps.
`ldtoken` is unchanged. Full-core/default-format qualification remains pending.

A direct CLR probe of the Raven image failed to resolve its NeoCLR.CoreProbe dependency
before executing the entry. See `clr-raven-probe.txt`; it is not evidence of a semantic
mismatch or successful Raven-on-CLR qualification. The .NET comparison above uses the
authored image with standard System.Runtime references.
