# Source-owned Object persistence — 2026-11-21

Extended CLI now persists the existing authored abstract System.Object with nil
Extends, complete virtual slots and a protected constructor with no bootstrap base
call. Local derived classes call that constructor and dispatch through the root.
The host still selects the exact library root; snapshot readers do not infer a
root designation. This is a bounded persistence port, not a type-system redesign.

## Validation

- 203/203 C# metadata groups pass. The new fixture checks nil Extends, absent bootstrap
  Object TypeRef, a ret-only root constructor, loaded IsNativeObjectRoot=false and
  malformed nonabstract/sealed/nonpublic root flags. Existing ordinary CLI rejection
  and native authoring tests remain in the suite.
- 13 unchanged loader tests pass; all 17 extended nominal tests pass after correcting
  the test consumer's qualified import name. Both C# and Raven images execute derived
  virtual dispatch and return 42. Wrong root identities and invalid slot contracts
  reject. Root flag mutations reject in both readers.
- One macOS ARM64 native test executes both images, each returning 42. It supplies the
  original extended root PE as the explicit root dependency, not a native re-encoding.
  The separate small test host and empty System seed are native fixtures. The persisted
  ToString/Equals signatures are validated; this test executes GetHashCode dispatch.
- Raven unified main 1bd81e786 builds with the matching metadata API and emits the
  sample without diagnostics using --source-object-root, --library, --core-reference
  api-docs/reference/NeoCLR.CoreProbe.dll, and --extended-cli. Compiler source and
  Runtime Contract configuration are unchanged. The final artifact was emitted as
  RavenObjectRoot2.dll and copied to the stable RavenObjectRoot.dll fixture path;
  its assembly identity remains RavenObjectRoot2.
- Full System.Runtime (the same 263-file project and ownership manifest from
  cli-project-20261121) now passes the System.Object guard and rejects the unsupported
  System.Time.HebrewCalendar declaration. Its properties are among the unported
  features. No full-core output or consumer execution is claimed.
- API reference/source fingerprint check passes. Manual reference, XML remarks and
  website feature content updated; no unrelated website build.

The reader now maps Family instance-constructor access to existing Protected runtime
visibility and Family source metadata. It does not admit general protected methods
or redesign access rules. Root signatures retain the bounded CLASS/local-TypeDef
encoding; the legacy reference projection's ELEMENT_TYPE_OBJECT is distinct. Ordinary
.NET execution of a source-owned alternate root is not supported or tested.

## Reproduction

Use the repository .NET and Xcode SDK environments. Build Raven.Compiler with
UseRavenCoreReference=false and NeoClrMetadataProject pointing at this repository.
Refresh the compiler's metadata DLL after reader/writer changes. The compiler build
log predates the protected-constructor fix; the matching rebuilt DLL was copied before
Raven emission and the full-core attempt. Final XML-only remarks do not affect emission.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/root-authoring
dotnet compiler/rvnc.dll neoclr --extended-cli --library --source-object-root --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenObjectRoot.dll samples/metadata-forwarding/object-root/Object.rvn samples/metadata-forwarding/object-root/Consumer.rvn
cargo test --test cli_metadata --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_source_owned_object_executes_natively
python3 scripts/build-api-docs.py --check
```

Base revisions: neoCLR f4507cd61; Raven 1bd81e786 (docs-only changes in this slice).
Full-core qualification, native primitive/source-core declaration coverage, properties,
generics, richer bodies and default-format cleanup remain open.
