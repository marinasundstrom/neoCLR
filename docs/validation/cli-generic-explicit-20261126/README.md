# Constructed explicit interface persistence — 2026-11-26

Development qualification on neoCLR main and Raven unified main; no porting-branch
integration. Use the matching local metadata project to build Raven's net10 driver.
The sample uses the existing cli-typespec-20261114 source-core reference bundle.

MethodImpl declarations use MemberRef/TypeSpec for local generic interfaces. Both
readers validate exact constructed slot membership, substituted signatures and
normalized duplicates. The facade preserves multiple mappings on one body. Raven's
sample adds genuine property semantics rows, so accessor SpecialName validation is
also exercised. No new instructions or runtime dispatch semantics were needed.

Results:
- C# authoring and byte-preserving read/write snapshot pass. Ordinary CLR and extended
  images each execute Main, Distinct and SharedMain with result 42 on the CLR.
- The Rust interpreter and native engine each execute six authored/Raven entries,
  all returning 42. Raven covers inherited Reader<T>, generic Box<T>, Boolean
  specialization and distinct Counter<int>/Counter<bool> property implementations.
- Both readers reject duplicate mappings, wrong owners and a same-signature mapping
  to Count<long> that the class never declared.
- Existing nongeneric explicit-interface execution passes both engines.
- 12 focused Raven compiler tests pass, including an executable CLR control for
  distinct constructed properties (previously returned 34; now returns 42).
- The metadata console's 203 existing groups passed earlier in this slice (an
  unrecognized focused argument invoked its default suite); the final new group was
  verified separately. No full-suite claim is made for its subsequent registration.
- RavenDoc fingerprint check passes. No guest API signatures or website build.

Reproduce (with repository SDK/compiler environment):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-explicit /tmp/generic-explicit-output
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o /tmp/RavenGenericExplicit.dll samples/metadata-forwarding/generic-explicit/Consumer.rvn
cargo test --test cli_nominal_extended generic_explicit_interfaces
cargo test -p neoclr-codegen --test linking cli_generic_explicit_interfaces_execute_natively
python3 scripts/build-api-docs.py --check
```

Copy the generated images into tests/fixtures/cli-generic-explicit before running
Rust tests. Build Raven with NeoClrMetadataProject pointing to this repository's
metadata project and UseRavenCoreReference=false. Compiler tests use net11.0 and
filters ExplicitPropertyIdentityTests, ExplicitInterfaceAcrossSyntaxTreesTests,
GenericInterfaceImplementationTests and SharedInterfaceDispatchTests. Required
Raven whitespace formatting completed, with workspace-load warnings only.

The porting branch already contained the ordinary/explicit property duplicate-check
fix (6f0bfd7f14467ac9d29c08df163999fb162d54d1); it was adapted to main's IPropertySymbol
API. Generic private member names also needed construction arguments, and CLR
explicit override matching needed exact constructed owner identity. Those changes
are general compiler fixes, not neoCLR-specific behavior. Native generic-owner
admission is target-specific. No Runtime Contract switches changed.

Full source-core compilation now passes the generic MethodImpl writer gate but is
still rejected by the reader with `requires bounded interface or class/struct`.
The retry copies target/cli-method-bounds-20261121/full-core/full-core.rvnproj to a
fresh directory and invokes `neoclr --project`. Imported interface declarations,
generic interface methods, static explicit contracts, scalar isinst persistence,
the earlier compound pattern/equality repro, full class-library execution and the
default-format switch remain open. This is not full migration qualification.

Matching Raven compiler commit: `71da739d8`.
