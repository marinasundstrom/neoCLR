# Owned String binding — 2026-11-21

Extended CLI binding kind 0x0e persists the existing System.String runtime-storage
contract, with class metadata, Object ancestry and a direct instance receiver.
No UTF-8 storage, nominal identity or native runtime semantic changes.

## Validation

- 203/203 C# metadata contract groups pass. Focused authoring checks String binding,
  Object ancestry and IsValueType false. Unknown/wrong kinds, reference flags and
  reserved bits reject; readback uses the existing facade.
- 13 CLI loader and 47 extended nominal tests pass (60 total). C# and Raven fixtures
  verify, return 42 from direct instance calls and preserve decomposed e + combining
  acute and a crab emoji in interpreter round-tripping.
- Native macOS ARM64 executes both fixtures' StringMain functions, returning 42.
  Their Echo method carries the text into Answer. Native evidence does not independently
  compare returned Roundtrip bytes; interpreter execution does.
- After tightening canonical-base validation and adding a wrong-kind negative case,
  fresh C#/Raven artifacts were regenerated and focused engine tests repeated.
  Broad results predate those guard/test-only refinements; final focused logs are
  refreshed.log and native.log. XML remarks changed afterward are documentation-only.
- API reference/source fingerprint check passes. No unrelated website build.
- Actual 263-source System.Runtime retry advances to generic
  System.Concurrency.Tasks.TaskRunWork`1 declaration rejection. This is not full
  String body/interface, class-library or format-default qualification.

## Findings and bounds

String is a CLI reference class, but the runtime's is_reference_type flag denotes
ordinary record-object storage. Setting it on intrinsic String caused validation to
reject the first projection. The loader now preserves Runtime representation and
leaves that record-object flag false, matching the native contract. Object ancestry
and direct non-byref receivers remain intact.

The Raven owner uses the existing m_value field convention, which existing compiler
lowering removes in favor of the intrinsic receiver. The first attempted this expression
was not supported by that source context and was corrected to the established convention.
No Raven compiler source change or language-semantic change was required.

The binding is not an ordinary application-defined CLR String class. neoCLR retains
UTF-8 storage rather than CLR UTF-16; ordinary executable CLI authoring rejects this
runtime designation. No ordinary .NET execution equivalence is claimed for the binding.
See `StringRepresentationChecks.cs` for the existing native Object-root/storage contract.
Imported/reference-only String bindings, constructors, generic interfaces/members and
nullable String flows remain gaps. Unknown kind 0x0e is rejected by older readers.

## Provenance and reproduction

Base neoCLR 4b28e45d8 and Raven 30b702323. The copied compiler derives from the
548420ba5 source build; intervening Raven changes were documentation-only. The matching
metadata DLL was rebuilt and refreshed. Saved hashes record compiler/fixtures/bootstrap.
The standalone Raven fixture uses the retained CLI CoreProbe with explicit source
ownership; unlike the Character test, it needs no bootstrap identity rewrite. The
reference was not modified. This legacy fixture does not qualify a complete native core.
Runtime tests use the existing synthetic selected core.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/string-storage/ownership.json -o fresh/RavenStringStorage.dll samples/metadata-forwarding/string-storage/String.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test --test cli_nominal_extended string_binding
cargo test -p neoclr-codegen --test linking extended_cli_string_binding_executes_natively
python3 scripts/build-api-docs.py --check
dotnet matching-compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use repository .NET/Xcode SDK environment settings and fresh output directories.
The full-core log was captured before the final equivalent canonical-base guard was
tightened; no complete artifact was emitted.
[Encoding](../../design/extended-cli-v1.md#owned-string-storage-binding--2026-11-21).
