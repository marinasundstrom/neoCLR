# Extended structural tuple stores — 2026-11-27

## Structural tuple-store persistence (2026-11-27)

`StoreTupleElement` now persists in extended CLI without changing its value-returning
contract. The writer spills the incoming tuple and replacement element to private
locals, updates the tuple through `ldloca`/`stfld`, then reloads the resulting value.
The original tuple copy is untouched. Temporary slots are reused for each tuple/element
pair and bounded by the local budget; the public authoring graph is unchanged.
Field references retain their structural TypeSpec owner, positional name and exact
element signature. No new opcode or extension feature is introduced.

The nominal reader now accepts structural tuple `stfld` with an addressed receiver,
using existing runtime field storage. Ordinary tuple reads share the standard field
lowering path. Unaddressed stores reject; static tuple fields and tuple field-address
operations remain outside this slice. Compared with .NET's nominal ValueTuple, the
instruction mechanics are the same while neoCLR retains structural tuple identity.

Native and extended authored controls preserve copy independence, nested values and
reference-element updates in interpreter and native execution. The same Raven tuple
assignment/copy sample returns 42 on .NET and in both neoCLR engines against full
extended System.Runtime. Compiler source, Runtime Contracts, target defaults and
runtime tuple semantics are unchanged. Pointer casts remain the direct writer gap;
retired array reserve stays retired. Full-library/default-format/handoff gates remain
open, and matched writer cases do not prove every supported type combination.

## Validation and reproduction

- Authoring writes extended and standalone native NEOX fixtures; exact extended snapshots pass.
- Seven tuple-focused nominal tests pass, including malformed unaddressed stores and
  existing read/construction/import behavior. Both native and extended fixtures execute
  Main (copy independence) and Nested (nested tuple and reference replacement), returning 42.
- Five tuple-focused native backend tests pass on macOS ARM64, including the same
  authored native/extended controls and existing Raven import/read/construction cases.
- The direct Raven consumer returns 42 on .NET, neoCLR interpreter and JIT.
- API reference/source fingerprints pass; no website build or performance claim.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-tuple-stores target/cli-tuple-stores-20261127/authored
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended tuple
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking tuple
python3 docs/validation/cli-tuple-stores-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Sync the matching metadata DLL/PDB into Raven's driver and build runtime/codegen
binaries first. The runner records checkout-specific core, seed and JIT-host paths
and hashes. The structural native control uses standalone NEOX, because the legacy
ordinary CLI reference projection rejects structural tuples. Tests resolve its
mangled function names rather than assuming extended CLI names. Initial harness
attempts used raw JSON/PE decoding and unmangled names; these were corrected without
changing production native semantics. Final logs record passing reruns.

The [existing structural tuple contract](../../structural-tuples.md) remains the
semantic reference. This is persistence qualification, not a new tuple model or
proof that the whole class library compiles.
