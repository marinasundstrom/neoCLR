# Value override persistence — 2026-11-21

Extended CLI now admits existing nongeneric value Object overrides with ordinary
public reused virtual slots. ValueType ancestry and native runtime semantics are
unchanged. New/abstract value slots remain rejected.

## Validation

- 203/203 C# metadata contract groups pass. Focused authoring compares ordinary and
  extended images on .NET: GetHashCode resolves to the Object base definition, direct
  managed-receiver calls return 42, and ToString returns the authored text. Facade
  readback preserves override flags. Mutated NewSlot/Abstract value methods reject.
- 13 CLI loader and 41 extended nominal tests pass (54 total), preserving is_override,
  is_virtual and receiver_byref for both C# and Raven artifacts and rejecting bad flags.
- Fresh Raven sample compiles without diagnostics. Both saved images call ToString
  and GetHashCode using managed receivers and return 42 in interpreter and native
  macOS ARM64 execution. The runtime tests do not independently compare returned text;
  the text call result is discarded before computing the integer result.
- API reference/source fingerprint check passes. No unrelated website build.
- Reduced Choice and the actual 263-source System.Runtime project now reach the
  nominal field-storage rejection instead of the earlier value override guard.
  Neither full-core emission nor complete union carriers are qualified.

## Bounds and provenance

The existing runtime contract is exercised by `tests/object_root_identity.rs`
(explicit_value_type_ancestry_preserves_boxed_object_override) and
`tests/object_equality.rs`. This persistence slice preserves that contract; it does
not introduce new override dispatch. It does not yet admit boxed/constrained extended
bodies or generic value owners. Ordinary .NET comparison reuses CLI Virtual/NewSlot
semantics documented by the preceding inheritance/override slices.

An initial Raven fixture used a readonly private val and exposed the independent
readonly-field flag gap. The final fixture uses ordinary private var storage to isolate
override persistence; readonly flags remain explicitly deferred, not a new restriction
on Raven source semantics. The union discriminator/payload fields are the next full-core
migration prerequisite. Runtime Contract configuration and Raven source are unchanged.

Base neoCLR cec72ec08 and Raven 869e54f7f. The copied compiler derives from the previous
548420ba5 Raven source build (the intervening Raven commit is documentation-only), with
the current rebuilt metadata DLL substituted. SHA256SUMS records compiler and fixture
bytes. Runtime tests use the existing synthetic selected core; Raven compiles against
the earlier native core reference. These fixtures do not prove source-core readiness.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenValueOverrides.dll samples/metadata-forwarding/ValueOverrides.rvn
cargo test --test cli_nominal_extended --test cli_metadata
cargo test -p neoclr-codegen --test linking extended_cli_value_overrides_execute_natively
python3 scripts/build-api-docs.py --check
dotnet matching-compiler/rvnc.dll neoclr --project target/cli-project-20261121/full-core/System.Runtime.rvnproj
```

Use repository .NET/Xcode environment settings and fresh output directories. One
Raven retry correctly refused an existing output; the final run uses a fresh directory.
XML remarks changed after compilation do not alter emission.
[Encoding](../../design/extended-cli-v1.md#value-type-overrides--2026-11-21).
