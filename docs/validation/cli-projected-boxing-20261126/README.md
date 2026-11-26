# Function-result boxing persistence — 2026-11-26

Standard box/unbox.any now admit existing ReturnType<T> TypeSpecs. The expression,
required feature and runtime specialization are unchanged. Both scoped method and
owner parameters remain function-constrained. No new Runtime Contract setting.

The Raven portable planner had three related omissions: projection locals, boxing a
projection to object, and admitting projected unboxing through its generic operand
path. The fix adds projection symbols to those existing capability-checked paths.
Inspection of porting branch codex/raven-compiler-port at 56632bd18 found the same
omissions; no branch integration was performed. Main remains the integration target.

Compiler validation starts from 17 passing NativeStructuralFunctionTests. The first
two focused regressions failed at local admission; further executable checks exposed
object conversion admission. The final regression covers inferred/explicit locals,
method/owner parameters and nullable/non-nullable inputs. Tests assert planner
acceptance, not a fixed instruction sequence. The Raven executable verifies behavior
in the engines; an unmodified CLR cannot execute the extended projection TypeSpec.

Authored fixtures exercise value roundtrips, owner projection, reference identity,
null and a mismatched boxed type. Interpreter checks also remove the method's function
constraint and require rejection. Native tests run the same success/failure entries.
The reference sample proves aliasing by mutation, not just equality.

Reproduce with repository SDK environments and a fresh output directory:

```sh
mkdir -p fresh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-projected-boxing fresh
dotnet path/to/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenProjectedBoxing.dll samples/metadata-forwarding/projected-boxing/Consumer.rvn
cargo test --test cli_nominal_extended projected_boxing
cargo test -p neoclr-codegen --test linking projected_boxing
python3 scripts/build-api-docs.py --check
```

Copy generated images to tests/fixtures/cli-projected-boxing before Rust tests. Build
the Raven net10.0 driver with NeoClrMetadataProject pointing to the local metadata
project and UseRavenCoreReference=false. The compiler tests use net11.0; build its
Raven.CodeAnalysis first, then run the focused tests with BuildProjectReferences=false.

The all-source-core attempt uses the existing
`target/cli-method-bounds-20261121/full-core/full-core.rvnproj` and advances to:

```
Native metadata encoding failed: extended MethodImpl requires local nongeneric interface declaration.
```

This is the next persistence gap. Whole class-library execution and the default-format
switch remain open, as does the earlier compound generic-pattern/equality repro.
No guest API signature changed. The host API manual covers the persistence expansion;
website validation is limited to the API fingerprint check for this slice.

Additional observed gap: an outer `is int result` pattern after the roundtrip was
rejected by the metadata writer as `extended reference.test requires a local
class/interface or core Object: Int32`. Scalar isinst persistence remains follow-up
work. The final sample uses explicit casts with null suppression for the known boxed
result; projection/null/mismatch coverage is unchanged.

Final results: 21 focused compiler tests pass (17 existing plus four new cases), one
interpreter test passes all ten authored/Raven entries and constraint rejection, and
one native test passes all ten entries (eight successes, two expected InvalidCast
terminations). C# authoring/snapshot checks and the API fingerprint check pass.
Required whitespace formatting was run for both touched Raven projects; workspace
loading warnings were reported by the formatter, with successful exit status.
The Raven sample emits the expected RAV0403 warnings for its two explicit null
suppressions. No broader test suite or website build was needed.

Matching Raven compiler commit: `b926810d8`.
