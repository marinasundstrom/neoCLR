# Explicit primitive storage bindings — 2026-11-21

Required #Nex feature 0x100 preserves the explicit Runtime storage designation and
executable-owner/memberless-reference distinction. Ordinary TypeDef ancestry retains
Object/ValueType classification. No new runtime operation or Raven codegen rule.

## Results

- 203/203 C# metadata groups pass. The fixtures reject reference-class ancestry and admit type-only primitive
  reference libraries without dummy functions. All nine admitted kinds retain facade facts;
  duplicate tokens/kinds and malformed binding records reject.
- 24 CIL decoder + 13 CLI loader + 29 extended nominal tests pass (66 total).
  Both authored and Raven providers run in the interpreter, with Read/Replace,
  signed SByte boundaries and a result of 42. A separate fixture verifies local
  ValueType ancestry and executes through an explicitly selected owned Object root.
  Memberless, method-free references require exactly one owner; missing/duplicate owners reject
  without mutating the input. The nine-kind binding matrix also verifies.
- Two native macOS ARM64 tests pass: C# and Raven providers with an external test
  core (also linking the method-free reference library), plus the C# provider with
  an authored local ValueType/Object foundation.
- Raven's existing source-owned m_value lowering compiles the sample without
  diagnostics, using the explicit bootstrap ownership manifest. No compiler or
  Runtime Contract changes. Metadata writer/reader admission owns the format change.
- API reference/source fingerprint check passes. API/format/roadmap/website feature
  content and both integration documents updated; no unrelated website build.
- The actual 263-source System.Runtime project was retried and failed with NEOMETA003
  at System.ObsoleteAttribute's nominal profile guard. This is a remaining failure,
  not evidence that the full SByte implementation or class library now works.

The isolated provider tests use a synthetic runtime core; the local-foundation test
explicitly selects its own Object root. These do not qualify a complete source core,
external primitive-member import, generic primitive interfaces or native services.
I8/native-width, String provider, unit, handles, erased Value and Character bindings
remain unsupported. Existing primitive Float constants are also outside this bounded
profile. Standard .NET cannot execute these alternate fieldless providers; ordinary
conversion/storage semantics reuse the preceding .NET comparison evidence in
../cli-narrow-20261121, while this slice ports the explicit native storage contract.

## Reproduction and provenance

Base neoCLR 70715675f and Raven main 3de80dad4. The reused Raven compiler comes from
1bd81e786 (subsequent Raven commits were documentation only), with this slice's
rebuilt metadata DLL. The later type-only admission change affects only the
reference-library fixture; Raven and full-core inputs had methods. Final XML remarks
do not affect emitted bytes. The saved Raven
sample uses api-docs/reference/NeoCLR.CoreProbe.dll and its explicit manifest; it is
not the native-only full-core build. The full-core attempt uses the existing source
project and ownership manifest. Hashes record final saved images and compiler inputs.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal target/binding-authoring
dotnet target/cli-binding-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --bootstrap-intrinsics --bootstrap-ownership samples/metadata-forwarding/primitive-storage/ownership.json -o fresh/RavenPrimitiveStorage.dll samples/metadata-forwarding/primitive-storage/SByte.rvn
cargo test --test cli_nominal_extended --test cli_metadata --test cil
cargo test -p neoclr-codegen --test linking extended_cli_primitive
python3 scripts/build-api-docs.py --check
dotnet target/cli-binding-20261121/compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use the repository .NET/Xcode SDK environment and a fresh output directory. The final reference-only admission and wrong-ancestry checks are included in the
recorded test runs. [Encoding and remaining gaps](../../design/extended-cli-v1.md#explicit-primitive-storage-bindings--2026-11-21).
