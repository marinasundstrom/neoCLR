# Nominal generic constraints — 2026-11-21

Existing one-local-nongeneric-class/interface-bound-per-type-parameter contracts now
persist in standard GenericParamConstraint rows. GenericParam remains the owner and
TypeDefOrRef the target encoding. No extension section or source-language change.
See the extended CLI design entry for ECMA-335 II.22.21 comparison and current gaps.

Validation:
- Authored class and interface constrained calls return 42 on CLR and both neoCLR
  engines. CLR rejects construction with an unrelated type; mutated constraint targets
  also make neoCLR reject unsatisfied arguments during load/verification.
- Wrong owner, duplicate owner and invalid target reject in both readers.
- Exact immutable snapshots preserve bytes. Importing the loaded definitions exposes
  the expected Root/Contract through the public TypeConstraints API.
- Raven ClassBound<Leaf>/InterfaceBound<Leaf> static calls return 42 in both engines.
  Source conventions retain explicit open Root and existing ordinary type semantics.
- 97 nominal interpreter tests, two native tests (four entry executions), 203 C#
  contract groups and API snapshot check pass; adjacent logs retain evidence.
- Raven source baseline 8b49fc998 on unified main; compiler bundle refreshes only the
  metadata DLL. No Runtime Contract changes or source compiler changes.
- Full-core attempts all 263 sources without exclusions. Current first diagnostic is
  generic System.Collections.Sequence<T> interface admission. This does not qualify all
  prior declarations, and the default-format switch remains gated on full-core support.

Limits remain explicit: multiple bounds per parameter, constructed/imported targets,
generic interfaces and method constraints need later slices. These are existing host
or admission gaps, not proposed permanent departures from .NET.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal-constraints fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenNominalConstraints.dll samples/metadata-forwarding/nominal-constraints/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking nominal_constraints
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory and invoke `neoclr --project <copy>`.
