# Runtime Value binding — 2026-11-21

The format contract and limits are recorded in ../../design/extended-cli-v1.md.
Raven compiler source is unified main 5cadb9164; subsequent main commits change docs
only. The compiler bundle uses the refreshed metadata library. Explicit bootstrap
ownership remains required; no Runtime Contract or language change.

Validation:
- All 203 C# metadata groups pass, including exact snapshot bytes, raw VALUETYPE field
  signatures, default nominal struct execution on .NET, malformed binding rejections
  and a missing explicit binding rejection.
- Focused interpreter test executes authored and Raven defaults/fields, preserves
  host-created erased Void/Int32/String carriers, rejects bare Int32 arguments and
  rejects malformed images. Nonempty structural packing is not claimed.
- Focused native test executes authored and Raven Main functions, returning 42.
  The Raven static Value.Empty method also checks correct System.Runtime projection.
- All 263 core sources attempted without exclusions; first failure is System.IntPtr
  admission. This is not proof that other declarations/constraints pass.
- API snapshot check recorded in api.txt. No website build or publication.

Reproduce with repository SDK environments:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-value-binding fresh/authored
dotnet target/cli-value-binding-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/value-binding/ownership.json -o fresh/RavenValueBinding.dll samples/metadata-forwarding/value-binding/Value.rvn samples/metadata-forwarding/value-binding/Consumer.rvn
cargo test --test cli_nominal_extended value_binding
cargo test -p neoclr-codegen --test linking value_binding
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory before retrying project emission.
Use a fresh output directory while retaining the RavenValueBinding assembly name.
Extended packing/unpacking, generic Value methods and imported ownership remain open.
