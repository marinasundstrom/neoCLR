# Local class inheritance and overrides — 2026-11-21

Port existing concrete nongeneric class inheritance using CLI TypeDef.Extends and
virtual reuse-slot flags. Derived constructors retain explicit local base calls;
root constructors alone receive implicit Object initialization. Field tokens keep
their declaring owner and map to base-first runtime offsets. Local class upcasts
remain implicit in storage/calls. Existing runtime validation remains authoritative.

Raven's explicit Cell base view emits castclass. The decoder/writer/loader now map
that instruction to existing CastClass semantics for local class targets. Successful
downcasts retain identity and invalid casts remain terminal InvalidCast faults; .NET
comparison observes InvalidCastException. No new instruction or extension tag.

## Validation

- 203/203 C# metadata contract groups pass. The extended nominal fixture compares
  ordinary .NET construction/override dispatch and successful/failed downcasts,
  checks BaseType snapshot preservation, and rejects self-cycles, value bases and
  the module pseudo-type as a base. Existing malformed flags/fields remain covered.
- 42 focused Rust tests pass: CIL decoding 22, class inheritance 9, ordinary nominal 6,
  extended nominal 5. Checks include persisted override flags, local base identity,
  actual execution, type-token framing and InvalidCast fault classification.
- Three focused native tests pass with seventeen executions: fourteen successes
  (C# and Raven six scalar entries plus tuple forwarding), two null-receiver faults,
  and one invalid downcast. Native fault categories and exit status are checked.
- API snapshot/source fingerprint check passes. No website build needed.

The C# derived class uses base Number=17 and its own Extra=25, then overrides Answer
by reading both fields. Its consumer stores the instance as Cell, casts back to
DerivedCell and invokes the base virtual slot. Raven's DerivedMain explicitly calls
the base initializer and invokes through a Cell view, returning 42 in both engines.
The existing explicit selected Object/ValueType fixture core is reused.

Two implementation findings were corrected before qualification: implicit upcast
spills obscured the native leading-base-initializer contract, so only literal-null
adaptation now needs temporary storage; the C# reader must preserve nil interface
bases as zero rather than a typed nil token. The ordinary nominal self-cycle test
was updated from its former "direct core ancestry" diagnostic to the new cycle
rejection. This is an expectation change because local bases are now valid, not a
relaxation of malformed-metadata checks.

## Reproduction and provenance

Use the repository .NET SDK and Xcode SDK environment as in adjacent evidence.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-derived-20261121/qualified-fixture
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet target/cli-nominal-extended-20261121/compiler-fixed/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-derived-20261121/final/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test cli_nominal_extended --test cli_nominal --test cil --test class_inheritance
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
cargo test -p neoclr-codegen --test linking extended_cli_callvirt_null_receiver_faults_natively
cargo test -p neoclr-codegen --test linking extended_cli_invalid_class_downcast_faults_natively
python3 scripts/build-api-docs.py --check
```

Refresh the reused driver's metadata DLL after building; emit Raven into a fresh
path. Copy generated fixtures/report into tests/fixtures/cli-nominal-extended before
running Rust/native tests. Saved hashes identify actual compiler/library/fixture
inputs. Raven unified main is 2017a2823, compiler code unchanged since 238ec3302;
no compiler or Runtime Contract configuration change is needed.

## Remaining scope

Abstract classes, interface implementation/calls, generic/external bases, final
method flags and broader cast target kinds remain migration work. Existing bounded
branch-stack join rules remain; arbitrary common-base join inference is not claimed.
Ancestry is limited to 63 local classes, leaving room for the selected Object core in
the existing runtime chain limit. Duplicate inherited field names retain existing
runtime rejection. This ports the semantics documented in class-semantics.md and
class-dispatch.md and exercised by class_inheritance.rs; it does not redesign them.
