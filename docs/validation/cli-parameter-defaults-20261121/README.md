# Parameter defaults in extended CLI — 2026-11-21

The full source-core build previously stopped at defaults on
System.Storage.FileText.AppendAllText. Existing ParameterDefaultValue and
MethodDefinition.ParameterDefaults now persist through ordinary CLI Param rows
(Optional|HasDefault) and Constant rows. Both metadata readers preserve presence,
scalar kind, exact floating-point bits and values. Explicit null remains distinct
from a required parameter, including the existing nominal zero-default convention.
No metadata extension feature, runtime arity change or new Raven syntax is added.

Comparison: [ECMA-335 II.22.9/II.22.33](https://www.ecma-international.org/wp-content/uploads/ECMA-335_6th_edition_june_2012.pdf)
and [.NET MetadataBuilder.AddConstant](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.metadatabuilder.addconstant)
provide the standard representation. Callers embed default arguments into their IL;
metadata does not make runtime arguments disappear. The test invokes an entry with
an omitted runtime argument and verifies rejection. Existing supported defaults
are Boolean, signed/unsigned integers, Single/Double, String and explicit null for
supported reference/nominal value types. This does not broaden the existing API to
enum/decimal/character defaults or optional-without-constant declarations. CLI strings
are UTF-16 on disk and decoded to neoCLR's UTF-8 text contract; malformed UTF-16 is
rejected. No catchable exceptions or type-hierarchy changes are introduced.

Validation commands (use fresh output directories and matching compiler metadata):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --parameter-defaults
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-parameter-defaults fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenDefaults2.dll samples/metadata-forwarding/parameter-defaults/Library.rvn
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference fresh/RavenDefaults2.dll -o fresh/RavenDefaultsConsumer2.dll samples/metadata-forwarding/parameter-defaults/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_raven_optional_arguments
python3 scripts/build-api-docs.py --check
```

- Default C# suite: 203 checks. The two parameter-default commands above are separate
  checks, not included in that count. They cover the existing native/CLI API,
  extended snapshots, CLR Type.Missing invocation, scalar/Unicode/null/nominal/array
  defaults, negative-zero bits, malformed flags/owners/kinds/Boolean/null/UTF-16 data.
- Rust extended nominal suite: 124 tests. Includes exact persisted values, malformed
  metadata rejection and artifact-only Raven import. The consumer executes omitted
  scalar arguments, explicit arguments and default nominal values, all returning 42.
- Native Raven consumer: the same three entries return 42 with only emitted artifacts.
- API source/reference fingerprints pass. No guest API signatures were added.

Fixture files keep stable names RavenDefaults.dll and RavenDefaultsConsumer.dll;
their actual assembly identities are RavenDefaults2 and RavenDefaultsConsumer2.
Compiler source and Runtime Contract selection are unchanged. The consumer was
compiled separately against the library image, not the source library.

The full source-core retry now advances to System.Result`2.TryGetOutput's out
parameter signature (dependent=False, out=1, parameters=1, noResult=False). The
writer diagnostic identifies the method and signature modes. Full class-library
emission, all Raven consumer qualification, the default-format switch and previously
recorded migration gaps remain open. This does not claim full-core success.
