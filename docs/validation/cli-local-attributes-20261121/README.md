# Local attribute MethodDef constructors — 2026-11-21

This slice extends standard CustomAttribute constructor admission from external
MemberRefs to output-owned MethodDefs. Data inspection remains nonexecuting; local
constructors retain ordinary executable bodies. It also admits the selected-core,
fieldless System.Attribute base and its parameterless constructor call, preserving
the actual base chain and existing Object/ValueType ancestry. No new feature bit or
instruction is introduced. The primary standard-row reference is linked in the
preceding `cli-attributes-20261121` record and the extended CLI design document.

## Verification

- 203/203 C# metadata contract groups pass. Targeted authoring compares ordinary
  CLI and extended CLI against actual .NET metadata inspection and explicit object
  construction (42), checks distinct assembly/module data (9/7), MethodDef tokens,
  snapshot arguments and rejection of nil/nonconstructor/out-of-range tokens.
- 13 loader and 13 nominal Rust integration tests pass. New C# and Raven fixtures
  retain local attribute owners/arguments and execute explicit construction to 42.
  Two focused tests are rerun against the final saved Raven fixture.
- One native test executes both C# and Raven artifacts, each returning 42. The
  synthetic core Attribute constructor now calls Object's constructor as required
  by the existing runtime chain verifier; the earlier ret-only fixture was incomplete.
- Raven main efdb29a5a builds against the changed API and emits the checked sample
  without diagnostics. No Raven compiler source or Runtime Contract change is needed.
- API reference/source fingerprint check passes; website content reviewed and updated.
  No website build is needed for this persistence change.

The full C# run caught a new scope regression: selecting Attribute for every external
base also affected structs with an explicitly selected ValueType. The writer now
selects ValueType first. The final 203/203 run includes the existing ValueTypeBaseChecks
contract, proving the supplied scope is preserved. This was fixed before commit.

## Full-library gate

Reused `../cli-project-20261121/full-core.rvnproj` without source changes. The compiler
exits 1 and publishes no assembly. It now passes local attribute constructor selection
and identifies `System.Object` as outside the supported nominal profile (NEOMETA003).
The full-core log is preserved. Next work is source-owned roots and their actual
signature/body dependencies. String fields, properties, type annotations, richer
attribute arguments, general external class inheritance and mixed native/extended
identity linking remain unported. No full-core readiness or default switch is claimed.

The source-built native System.Runtime artifact from the 2026-11-14 bundle serves as
a compiler reference. Execution uses the explicit test core in tests/support, not
that native assembly. Both .NET and neoCLR comparisons exercise real persisted method
bodies. C# authoring uses an unsigned descriptor for the host core identity; host .NET
resolves its actual System.Attribute base. Synthetic zero digest is only an authored
reference fact for that test, not an integrity claim or persisted runtime requirement.

The Raven fixture and full-core recheck were emitted with the compiler-directory
metadata DLL recorded in sha256.txt. The final metadata-project DLL additionally
contains the independent ValueType selection correction; that change does not affect
the local reference-class sample or System.Object rejection. Final C# validation uses
that correction. A final build also passes after extracting the identical external-base
admission expression into a named Boolean; its DLL hash is recorded. The saved C# fixture predates only tighter rejection/diagnostic
checks and the unrelated ValueType correction; final Rust/native tests execute those
exact saved bytes. This records provenance rather than implying byte-identical builds.

## Reproduction

Use the repository .NET SDK and Xcode SDKROOT/toolchain environments. Rebuild
Raven.Compiler with `UseRavenCoreReference=false` and `NeoClrMetadataProject` pointing
at this repository's matching metadata project. Create fresh output directories.

```sh
dotnet compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference source-built-core.dll -o fresh/LocalAttributes.dll samples/metadata-forwarding/LocalAttributes.rvn
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/local-attribute-authoring
cargo test --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_local_attribute_construction_executes_natively
python3 scripts/build-api-docs.py --check
```

The full-library check is `compiler/rvnc.dll neoclr --project` against the unchanged
full-core project cited above. The runtime tests require no local compiler: saved
fixtures, mutation offsets and explicit core contracts are checked in.
