# Unit storage — 2026-11-21

Existing inhabited System.Void storage now persists through required #Nex primitive
binding kind 0x82 and ordinary nominal VALUETYPE signatures. Raw CLI VOID remains
no-result. MethodDef, imported/constructed MemberRef and structural callable result
contracts retain this distinction. Null and absent-field analysis no longer use unit
as a sentinel. No execution-engine semantics or Object/ValueType ancestry changes.

Validation:
- Authored defaults, arguments, returns, instance fields and a structural callback
  taking/returning unit execute in both engines; Main and Control return 42.
- Ordinary nominal empty-struct Control also returns 42 on .NET. This control omits
  structural callable signatures, which are neoCLR extensions.
- Exact C# read/write snapshot retains the unit binding. A patched ldnull unit return
  is rejected, rather than confused with an inhabited unit value. A unit-valued CLI
  entry point also rejects in both metadata readers.
- Raven sample uses an explicit source-owned Runtime Contract `unit` entry pointing
  to RavenUnitBinding/System.Void. Its nested Echo(Echo(())) result initializes a local, followed by a statement call.
  Ordinary unit Echo keeps a no-result ABI; the portable lowerer now materializes
  the selected unit default for the consuming expression. Both neoCLR engines return 42.
- 85 nominal interpreter tests pass, followed by focused reruns for entry rejection
  and the strengthened nested Raven sample. Two focused native tests pass. C# contract and
  Raven regression logs are retained alongside the API snapshot check.
- Full-core attempt includes all 263 sources; the first current diagnostic is the
  Ptr<T> generic-special-constraint restriction. This is an admission gap, not a
  proposal to remove the constraint or replace IntPtr. The full library remains unqualified.

The .NET regression selects System.Runtime/System.ValueTuple as the unit contract
and explicit target core, checks Debug/Release nested-call side effects and void ABI.
The default .NET statement/void-signature baselines run alongside it: 6/6 pass.

Raven uses unified main 8b49fc998 with the consumed-unit-call correction; prior
source baseline was 5cadb9164. Runtime Contract schema and Raven language semantics
are unchanged. No format-default switch or website publication.

Reproduction (repository SDK environments, fresh output paths):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-unit-binding fresh/authored
dotnet path/to/updated/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/unit-binding/ownership.json -o fresh/RavenUnitBinding.dll samples/metadata-forwarding/unit-binding/Void.rvn samples/metadata-forwarding/unit-binding/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking unit_binding
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

The recorded full-core attempt used the pre-correction compiler with the new metadata
library: its constraint diagnostic precedes method-body emission and does not validate
the new producer correction across the full library.
