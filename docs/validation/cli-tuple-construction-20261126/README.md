# Structural tuple construction — 2026-11-26

Existing `NewTuple` authoring now persists `newobj` (0x73) with a MemberRef owned
by the structural tuple TypeSpec. The intrinsic `.ctor` has HASTHIS/default calling
convention, void return, and one parameter per element in positional order. Both
readers reject a mismatching constructor signature. The runtime loader lowers it
to existing `Instruction::New(Type::Tuple(...))`; no user constructor body is called.
Names remain descriptive and do not become nominal tuple identities.

The author suggested a dedicated instruction, then explicitly preferred the
TypeSpec-based encoding after discussing the alternative. This extends the owner
contract rather than the opcode space. A dedicated opcode would avoid a synthetic
constructor MemberRef, but would require another decoder/tooling extension without
changing the tuple operation. Newobj already supports value construction on the
CLI stack, not only reference allocation; see [Microsoft's instruction reference](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.newobj?view=net-10.0).
The tuple TypeSpec remains a neoCLR extension that unmodified CLR cannot execute.
This is not a claim of ordinary CLR binary compatibility or heap allocation.

Validation commands (matching metadata DLL beside Raven's driver):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-tuple-construction tests/fixtures/cli-tuple-construction
dotnet matching/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o tests/fixtures/cli-tuple-construction/RavenTupleConstruction.dll samples/metadata-forwarding/tuple-construction/Consumer.rvn
cargo test --test cli_nominal_extended cli_tuple_
cargo test -p neoclr-codegen --test linking cli_tuple_
python3 scripts/build-api-docs.py --check
```

Authored and Raven Main/Nested entry points construct (7,42), select the second
element, and construct a nested tuple containing a Boolean and that pair. The C#
reader checks exact snapshot roundtrip and rejects a static constructor signature;
the runtime reader rejects the same malformed artifact. The existing tuple-field
read tests are included in the focused engine filters.

No new Runtime Contract setting, compiler source change or output-default switch.
Tuple mutation and element addresses are not newly enabled. Full-core and default
format qualification remain open.

Results: four focused interpreter/metadata tests and two native tests pass, including
existing tuple-read regressions. Each engine executes both new authored entries and
both Raven entries. A direct call substituted for newobj is rejected by the runtime
reader. The authoring snapshot/malformed-signature check and API fingerprints pass.

Full-core retry uses `target/cli-method-bounds-20261121/full-core/full-core.rvnproj`.
Emission advances past tuple.new to `extended reference.test requires a local
class/interface or core Object: !1`. Generic-parameter type tests are the next
confirmed persistence gap. This does not prove complete class-library execution.
