# Opaque view declarations and generic properties — 2026-11-21

This slice persists existing memory-view declarations in the extended format and
qualifies owner-scoped property signatures, advancing a concrete full-core blocker.
It does not implement new view operations, change lifetimes or widen native storage.
See [the encoding](../../design/extended-cli-v1.md#opaque-memory-view-declarations-and-generic-properties-2026-11-21).

## Contract and comparison

TypeDef/GenericParam, ValueType ancestry, GENERICINST, properties and executable bodies
remain ordinary CLI structures. Required #Nex bit 0x200 adds explicit kind bindings
for the four canonical fieldless one-parameter view types. Kind values are stable 0..3;
all flags/reserved bytes are zero. The section follows primitive bindings when present.
The retained fixture exercises both sections together. Unknown kinds/tokens, duplicate
kinds, contradictory names/shapes and out-of-scope property VARs reject.

.NET's [span/memory family](https://learn.microsoft.com/en-us/dotnet/standard/memory-and-spans/)
also separates borrowed from persistent views. neoCLR already uses opaque runtime
values and explicit lifetime checks; this extension preserves that contract. It does
not make a fieldless CLI value type a usable .NET Span implementation. Ordinary CLI
tools may inspect declarations; execution requires a reader that understands the marker.
The runtime keeps the existing implicit value ancestry for opaque views internally;
the persisted TypeDef still extends ValueType. No Object/ValueType redesign is made.

## Validation

- Authored Slice/ReadOnlySlice/Memory/ReadOnlyMemory byte-view defaults and generic
  static property accessors run in both engines (four entries). Persistent default
  factories additionally return opaque Value::MemoryView values in the interpreter;
  the native entry points call those factories, exercising their existing byte-view ABI.
- A loaded borrowed-view declaration cannot be used as a stored field: the existing
  lifetime validator still rejects that shape. No lifetime checks are relaxed.
- Raven GenericProperties.rvn executes instance getter, generic indexer and static
  default-property calls in both engines (42, 42, 0). Value/index signatures use the
  owner VAR scope; no compiler source or Runtime Contract change is needed.
- Six malformed fixtures reject in both readers: unknown kind, nonzero flags, invalid
  token family, duplicate kind, contradictory canonical kind/name, and property VAR
  outside the owner's arity. C# snapshot serialization is byte-exact.
- All 69 nominal metadata tests, seven CLI framing tests and 203 C# metadata contract
  groups pass. The focused native test executes all seven supported entries. API
  source/reference fingerprints pass; no unrelated website build was run.
- A fresh full-core build includes all 263 existing System/neoCLR sources. It advances
  from ReadOnlySlice<T> declaration rejection to FunctionEqualityComparer<T>.equal
  function-valued field storage (NEOMETA003). See the retained project and full log.
  No class-library sources were modified or excluded from that build.

The initial native Int32-view probe still rejects with the existing interpreter-only
message; see native-int32-limit.txt and Int32ViewProbe.dll. This is a pre-existing
native profile limit, not a new semantic rule. Final executable view fixtures use
supported byte elements. The separate Raven generic-property fixture uses Int32.

A minimal Raven source-core view probe was attempted but lacks required core
primitive/unit definitions. It is not a passing sample or evidence of complete Raven
view-consumer support. A readonly backing field in the property probe also exposed
an existing unsupported field flag; the retained example uses ordinary mutable private
storage. Readonly field persistence remains a gap, not a changed Raven contract.

## Reproduction

Use the repository .NET and Xcode SDK environments and fresh output paths:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-memory-views fresh/authored
dotnet target/cli-memory-view-declarations-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenGenericProperties.dll samples/metadata-forwarding/memory-view-declarations/GenericProperties.rvn
cargo test --test cli_nominal_extended
cargo test --lib cli_metadata
cargo test -p neoclr-codegen --test linking memory_view_declarations
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Compiler source is Raven 5cadb9164 (later main commits only change documentation),
with the current metadata DLL. For full core, copy full-core.rvnproj into a fresh
output directory and invoke the same compiler with `neoclr --project <copy>`.
The full-core Runtime Contracts/AsyncLibrary settings remain those of the previous
263-source gate. Imported generic owners, MethodSpec, view bodies/internal calls,
function/readonly fields and full-library/default-format qualification remain pending.
