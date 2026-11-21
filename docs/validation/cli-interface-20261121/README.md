# Nominal interface implementations — 2026-11-21

Port existing local nominal interface relationships and class-reference dispatch to
standard InterfaceImpl, castclass and callvirt. Raven uses its existing emission;
no target-specific compiler case, language change, Runtime Contract option or new
extension encoding is required. This continues the author's compiler-simplification
direction. Existing behavior is described in class-interface-dispatch.md and
class-semantics.md.

The sample exercises a nonvirtual Cell implementation and an interface implemented
by abstract ValueSource, inherited through IntermediateSource and dispatched to
ConcreteSource's override. Both return 42. The reader walks validated local class and
interface ancestry for stack adaptation before the selected external core is linked.
Invalid interface casts and null calls retain terminal runtime faults, not guest
exceptions. Ordinary .NET execution of the corresponding authored graph confirms
successful dispatch and InvalidCastException/NullReferenceException behavior.

Metadata inspection retains CLI Virtual|Final|NewSlot for implicit nonvirtual
implementations. The native execution model projects this bounded shape to its
existing nonvirtual method representation. General Final semantics and runtime
reflection flag parity remain migration gaps; this is not a permanent divergence.
Nominal InterfaceImpl declarations are admitted, but only class-reference execution
is qualified here. Boxing/constrained value calls, explicit MethodImpl, default
interface bodies, generic/external members and Self dispatch bodies remain open.

## Validation

- 203/203 C# metadata contract groups pass. The updated fixture checks standard CLI
  execution, extended snapshot round-trip, implicit-implementation flags and malformed
  InterfaceImpl owners/targets and method flags.
- 18 focused Rust tests pass: class_interfaces 7, cli_inheritance 2,
  cli_nominal_extended 6 and cli_self 3.
- Three native tests pass, comprising 25 executions: C# and Raven nine scalar entries
  plus tuple forwarding (20), null receiver failures (3), invalid casts (2).
- After final authoring and Raven fixture refresh, all six nominal Rust tests and
  the native positive test (20 executions) pass again against the saved artifacts.
- API reference/source fingerprint validation passes. No website build was needed.

The full C# suite precedes the final equivalent local-variable flag refactor;
the final focused authoring run verifies that version. Native negative checks precede
the final fixture refresh. Logs record those runs separately.

## Reproduction and provenance

Raven unified main 209e8c7e9 supplied the compiler from the preceding slice. Its
metadata dependency was replaced with this slice's freshly built DLL before emitting
the final Raven fixture. No Raven compiler source changes were needed. Hashes of
the compiler, metadata dependency, source, core reference and saved fixtures are in
provenance.txt. Tests select the existing minimal Object/ValueType test core explicitly;
this does not qualify whole-core migration.

Use the repository .NET SDK and Xcode SDK environment described in adjacent evidence.
Use fresh output paths for emission, then copy fixture DLLs/report into
tests/fixtures/cli-nominal-extended before Rust/native tests.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/cli-interface-20261121/final-authoring
dotnet target/cli-abstract-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o target/cli-interface-20261121/final/RavenNominal.dll samples/metadata-forwarding/NominalContracts.rvn
cargo test --test class_interfaces --test cli_inheritance --test cli_nominal_extended --test cli_self
cargo test -p neoclr-codegen --test linking extended_cli_nominal_classes_and_structs_execute_natively
cargo test -p neoclr-codegen --test linking extended_cli_callvirt_null_receiver_faults_natively
cargo test -p neoclr-codegen --test linking extended_cli_invalid_class_downcast_faults_natively
python3 scripts/build-api-docs.py --check
```
