# Nominal static imports — 2026-11-21

Extended CLI now emits ordinary TypeRef-owned MemberRefs for supported nongeneric
static methods on external top-level classes/structs. Scoped ownership and complete
signature checks remain intact; no new #Nex encoding is introduced.

## Validation

- 203/203 C# metadata contract groups pass. Focused authoring creates a provider with
  equally named Add methods on a class and a struct. Both ordinary and extended
  consumers execute on .NET and return 42 using the supplied provider. Extended
  dependencies remain explicit: the ordinary control imports an ordinary snapshot.
- MemberReference facade resolution checks an explicit exact-identity resolver,
  public owner/member and complete signature. Missing resolver and a mutated Boolean
  result where Int32 is declared reject without executing a constructor or method.
- 6 extended/global-import, 13 CLI loader and 48 extended nominal tests pass (67 total).
  Both C# and Raven pairs return 42 in the interpreter. Private methods and changed
  return contracts reject. Existing global namespace import checks still pass.
- Native macOS ARM64 executes both separate provider/consumer pairs, returning 42.
- API reference/source fingerprint check passes. No unrelated website build.
- Reduced Choice advances beyond static System.String.Concat ownership and rejects
  the external System.Object signature. Earlier descriptions of its first failing
  import as an instance call were too broad; this audit identifies the actual target.
- The full-core generic TaskRunWork<T> blocker is reused from the preceding String
  slice; it was not rerun because nominal type admission is unaffected.

## Findings and bounds

The runtime FunctionImport envelope now admits nongeneric static nominal owners as
well as ownerless functions. Its serialized fields are unchanged. Nominal imports use
an empty namespace, retain scoped owner/name/parameters and require matching dependency
module/revision/result before binding. Existing access validation rejects private calls.
Instance/virtual calls, constructors, generic/interface/nested owners, inherited lookup
and imported nominal parameter/result types remain gaps.

The first Raven execution attempt selected the provider as the synthetic core because
that consumer had no independent core TypeRef. The fixture was corrected to derive the
selected core from the provider's explicit reference, and keep the provider as a separate
dependency. Production loading/assembly identity policy was not changed to accommodate it.

Broader global-import tests exposed a stale negative feature-bit expectation: 0x80 is
already the supported constants bit. The test now uses unknown bit 0x200. This was an
expectation error, not an admission bug, and was committed separately as eebd303fa.
Its focused check and the final global-import suite pass.

## Provenance and reproduction

Implementation started at neoCLR e4346f843 and Raven 64e3d90e0; the separate marker-test
fix was committed during this slice. Compiler source remains the 548420ba5 build with
intervening Raven documentation-only changes. The copied compiler uses the rebuilt
metadata DLL; hashes record the tested compiler and saved artifacts. Final additional
unsupported-owner guards and return-mismatch authoring checks were rerun in the focused
C# authoring suite; they do not alter positive fixture emission. Final XML remarks and
signature-diagnostic wording are nonsemantic. Runtime tests supply a synthetic core;
Raven uses the earlier native core reference, not a complete source-core build.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenStaticProvider.dll samples/metadata-forwarding/static-import/Provider.rvn
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference fresh/RavenStaticProvider.dll -o fresh/RavenStaticConsumer.dll samples/metadata-forwarding/static-import/Consumer.rvn
cargo test --test cli_nominal_extended --test cli_metadata --test cli_extended
cargo test -p neoclr-codegen --test linking extended_cli_static_imports_execute_natively
python3 scripts/build-api-docs.py --check
```

Use repository .NET/Xcode SDK environment settings and fresh output directories.
[Encoding and primary-source comparison](../../design/extended-cli-v1.md#nominal-static-method-imports--2026-11-21).
