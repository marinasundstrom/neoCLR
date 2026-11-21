# Self in interface arguments — 2026-11-21

Existing Related : Root<Self> now persists in InterfaceImpl/GENERICINST using the
established Self tag 0x54 and feature 0x40. There is no new extension or runtime rule.
Ordinary CLR cannot execute this neoCLR-specific signature; no CLR execution is claimed.

Validation:
- Authored Box : Related dispatches Root<Box>.Copy and returns 42 in both engines.
  Immutable snapshots round-trip exactly. Metadata authoring now resolves inherited
  Self arguments against the implementing class for conformance checks.
- Raven emits the same inheritance declaration and executes a concrete Copy call,
  returning 42 in both engines. Source baseline is unified main 8b49fc998 with the
  metadata DLL refreshed. Existing Self Runtime Contract points to
  NeoCLR.CoreProbe/System.Runtime.CompilerServices.Self; no new configuration.
- Concrete class owners for Root<Self> and executable MemberRef owners containing
  Self reject in both readers. Native body TypeSpec operands also reject unbound Self.
- 104 nominal interpreter tests, 203 C# contract groups, the authored fixture checks,
  two native entry executions and API snapshot validation pass.
- Raven's implicit Box -> Root<Box> source conversion still raises RAV1504 in both
  legacy and extended output. Reproduce by changing the sample binding to
  `let source: Root<Box> = Box()`. This existing compiler gap is deferred, not removed
  from the migration completion criteria; the supported concrete sample is not proof
  of compiler support for that implicit conversion.
- Full-core attempts all 263 sources and advances to method metadata admission for
  neoCLR.Runtime.MathAbs. It has not emitted the full library; defaults remain unchanged.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-self-interfaces fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-ownership samples/metadata-forwarding/self-interfaces/Consumer.ownership.json -o fresh/RavenSelfInterfaces.dll samples/metadata-forwarding/self-interfaces/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking self_interface_edges
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj to a fresh directory and invoke `neoclr --project <copy>`.
The conversion control uses the same assembly filename/ownership with --extended-cli
omitted; the diagnostic is recorded in legacy-conversion-gap.log.
