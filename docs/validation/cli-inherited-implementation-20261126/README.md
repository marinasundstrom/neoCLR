# Inherited interface implementation admission — 2026-11-26

Full-core diagnostic inspection identifies RuntimeMemberInfo.GetCustomAttributesData:
public final virtual newslot (0x1e6 including HideBySig), with no interfaces on the
declaring class. Its derived descriptor classes introduce the interface contracts.
The writer already emits this valid CLI shape. Both extended readers incorrectly
required direct interface declarations on the method owner. The checks now admit
the supported final/virtual/newslot shape independently of that list. Other flag
validation remains unchanged; no compiler or runtime dispatch redesign.

The authored repro failed before the reader correction with the same shape on Root.Read.
Child introduces Reader and inherits Read from Root, which has no direct interfaces.
The authored fixture executes an interface call under the CLR. Raven compiles the same
pattern and both images return 42 in both neoCLR engines. Existing closed-family,
extension-section, malformed metadata and cross-assembly boundary checks pass.
The malformed WrongCategory test now obtains the actual Child token because adding
Reader changed table row order; its rejection intent is unchanged. Updated all dependent
malformed fixtures together. API fingerprint checks pass; no public API addition or
website build. The existing baseline sample public-field warning is unchanged.

Reproduction with repository SDK environment and matching metadata/compiler artifacts:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-closed-hierarchies /tmp/inherited-implementation
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o /tmp/inherited-implementation/RavenClosedHierarchies.dll samples/metadata-forwarding/closed-hierarchies/Consumer.rvn
cargo test --test cli_nominal_extended closed_hierarchies
cargo test -p neoclr-codegen --test linking cli_closed_hierarchies
python3 scripts/build-api-docs.py --check
```

Copy all generated DLLs into tests/fixtures/cli-closed-hierarchies before Rust checks.
The full-core project remains target/cli-method-bounds-20261121/full-core/full-core.rvnproj.
Its next failure is MVAR outside method scope. Full class-library execution and the
default-format migration remain incomplete. Raven compiler source and Runtime Contract
settings are unchanged. Compiler discrepancies remain for the eventual integration
handoff to task 01a18ea9-a19d-7bd2-a706-3ee0552107ad.

Research: ECMA-335 sixth edition II.15.4.2.2–3 allows final virtual newslot independently
of direct interface declarations. The CLR execution control corroborates this case.
https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf
