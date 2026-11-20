# Root virtual slots and class callvirt — 2026-11-21

Port existing class dispatch semantics through standard CLI persistence. Public
nongeneric concrete root-class virtual methods use Virtual/NewSlot and HASTHIS.
The runtime reader retains is_virtual and lowers local class callvirt to the existing
CallVirtual instruction, preserving null checks for virtual and nonvirtual methods.
No new instruction, extension bit or guest exception policy is introduced.

The host CallVirtual(MethodBuilder) overload incorrectly rejected nonvirtual class
methods. It now accepts owned nongeneric reference-class instance methods and rejects
static methods, constructors and value receivers. Other overloads retain their
existing bounded contracts. This corrects API admission to match ordinary .NET and
the existing runtime, rather than making a new target-specific semantic rule.

## Evidence

- 203/203 C# metadata contract groups pass. The expanded nominal fixture executes
  five successful entry points on .NET and verifies NullReferenceException for both
  virtual and nonvirtual constant-returning methods on null receivers. The same
  graph persists through extended metadata and snapshot round-trip.
- 15 focused Rust tests pass: nominal 6, extended nominal 4, function signatures 2,
  callbacks 3. Checks include malformed virtual flags (static or missing NewSlot),
  receiver classification, actual decoded CallVirtual, and null failures before
  entering constant bodies.
- Two native linking tests pass, covering twelve successful executions (C# and Raven
  static/instance/virtual entries and tuple forwarding) and two null failures. Fault
  rendering is checked as well as the process status. An initial new test expected
  lowercase "null"; the native standard message is "Null reference". The expectation
  was corrected, with no runtime behavior change.
- API snapshot/source fingerprint check passes. No website build needed.

`NominalContracts.rvn` uses `public open class Cell` and a virtual `Answer` returning
42. Raven requires open explicitly; the initial sample without it correctly received
RAV0308. The final compiled sample passes both engines. Source-language semantics and
Runtime Contract options are unchanged. Compiler code is unified Raven main
`238ec3302` (documentation head `e46b2af14`), reusing the preceding driver build with
this slice's metadata library. Fixture core remains the minimal explicit selected
Object/ValueType foundation used by the preceding nominal slices.

## Reproduction

Use the repository .NET SDK and Xcode SDK environment, as in adjacent evidence.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-virtual-20261121/qualified-fixture
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet target/cli-nominal-extended-20261121/compiler-fixed/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-virtual-20261121/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test cli_nominal_extended --test cli_nominal --test cli_functions --test cli_callbacks
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
cargo test -p neoclr-codegen --test linking extended_cli_callvirt_null_receiver_faults_natively
python3 scripts/build-api-docs.py --check
```

Refresh the driver's metadata DLL after building, use a fresh Raven output path,
and copy generated fixtures/report to `tests/fixtures/cli-nominal-extended` before
Rust/native tests. Hashes record the actual consumed compiler/library and fixtures.

## Remaining migration

Derived overrides, abstract classes, interface implementations/calls, external members
and generic slots still require persistence work. These are migration gaps, not new
Raven restrictions. Reuse-slot flags are rejected in this root-only slice. Structural
Invoke remains on its existing lowering path. No type-system redesign or nullable
annotation encoding changes. The existing research and executable contracts in
[class semantics](../../class-semantics.md), [class dispatch](../../class-dispatch.md)
and `tests/generic_classes.rs` establish the runtime behavior being ported; ordinary
.NET fixture execution checks the corresponding CLI behavior.
