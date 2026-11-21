# Nominal literal fields — 2026-11-21

Existing nominal Int32/Single/Double constants now survive extended CLI persistence.
This uses ECMA-335 Field flags and Constant rows; no new extension or runtime storage
is introduced. See ECMA-335 II.16.1.2 and II.22.9 in the
[primary specification](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf).
The implementation retains neoCLR's existing supported constant types; broader CLI
constant kinds remain gaps, not deliberate semantic alternatives.

## Evidence

- Focused C# authoring/readback passes for Int32, Single NaN payload bits, Double
  infinities and negative zero, including a System.Single primitive literal.
  Ordinary .NET raw-constant reflection matches Int32 and exact floating bits.
- Both readers reject mismatched constant types and invalid literal flags. Primitive
  reference declarations cannot gain literals. Literal fields allocate no storage.
- Raven compiled Consumer.rvn against the matching bootstrap-identity provider with
  the updated metadata DLL. Its imported NaN/infinity comparisons return 42 in the
  interpreter and native macOS ARM64. This checks imported constant semantics;
  exact payload/negative-zero assertions are metadata checks, not the native consumer.
- All 60 extended nominal tests and 203 C# metadata contract groups pass. API reference
  fingerprints pass. No guest API signatures changed and no website build was needed.
- Full-core before/after logs use all 263 System.Runtime sources, with no source edits
  or exclusions. Before: Single.NaN literal field rejection. After: generic
  System.ReadOnlySlice`1 declaration rejection. Exit 1 and no output assembly in either
  build; this is progress through persistence, not a complete class-library build.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-literal-fields fresh/authoring
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-literal-fields/NativeLiteralFields.dll -o fresh/RavenLiteralConsumer.dll samples/metadata-forwarding/literal-fields/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking raven_literal_field_imports
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Use the repository SDK environments. The matching compiler is Raven 5cadb9164 with this
metadata library. Transient artifacts are under target/cli-literal-fields-20261121;
sha256.txt records retained fixture/compiler inputs. For the full-core build, copy the
saved full-core.rvnproj to a fresh directory and run `rvnc neoclr --project <copy>`.
Absolute paths match this checkout; adjust them for another checkout. The source inventory
is retained in core-source-hashes.txt.

The broad checks precede only a literal-attribute rejection guard and documentation/
formatting changes. Those do not alter admitted fixture behavior. Focused authoring is
rerun for the final writer below; unchanged broader evidence is reused.

## Remaining migration work

An initial consumer using division and addition failed because extended nominal body
arithmetic still expects Int32. The final sample uses supported comparisons; floating
arithmetic is the next recorded body-alignment gap. Generic/memory-view declarations,
other imported primitive mappings, declaration cycles and full class-library/default-format
qualification remain open. Earlier TaskRunWork<T> evidence remains historical; the current
fresh full-core diagnostic is ReadOnlySlice<T>.
