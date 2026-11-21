# Method category constraints — 2026-11-21

Existing method reference/value/default-constructor constraints now persist as
standard CLI GenericParam flags (4/8/16), matching the established type-parameter
mapping. Both readers preserve the native constraint kinds and reject variance,
contradictory reference/value bits, and unsupported flags. FunctionType is not
silently mapped onto CLI AllowByRefLike despite the numeric overlap at bit 32.
No new metadata extension, type classification rule or language semantics.

Compared with [.NET GenericParameterAttributes](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.genericparameterattributes?view=net-10.0),
the ordinary flag representation is the same. Native function requirements and
method type-bound rows remain separate migration work. Existing runtime constraint
validation remains authoritative; this slice does not redesign it.

## Validation

```
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-method-categories fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenCategories.dll samples/metadata-forwarding/method-constraints/Consumer.rvn
cargo test --test cli_nominal_extended cli_method_categories
cargo test -p neoclr-codegen --test linking cli_method_category
python3 scripts/build-api-docs.py --check
```

Rebuild the metadata DLL and copy it to the Raven driver output before compiling.
Raven compiler source and Runtime Contract selection are unchanged.

- Dedicated C# check: exact snapshot and flag recovery; real CLR execution of
  reference/value/default-constructor and combined value/constructor constrained
  calls; CLR rejection of a string argument for a value requirement; malformed
  method flags; writer rejection of native-only FunctionType.
- Interpreter: 2 tests pass. Four authored and three Raven entries return 42.
  Malformed flags are rejected by the Rust reader. Changing the Value requirement
  to Reference while retaining its Int32 instantiation is rejected by loading or
  verification, exercising the existing runtime constraint contract.
- Native: 1 test passes, executing the same seven entries. Raven exercises a
  struct-constrained identity, a class-constrained identity, and a constructor
  requirement satisfied by a nominal class with a public parameterless constructor.
- API source/reference fingerprints pass. Host XML and manual API reference are
  updated; no guest public signature change or unrelated website build.

Fixture hashes and logs are adjacent. These focused checks do not claim a broad
class-library or all-generics qualification.

## Next migration boundary

Copy the prior source-core project into a fresh directory and run
`rvnc neoclr --project <copy>`. The retry at
`target/cli-constraints-20261121/full-core/full-core.rvnproj` passes
System.Enum.Parse's existing struct constraint and now stops with
`extended boxing/unboxing requires a local value type`. The failing operand needs
further diagnosis in the next slice. Full source-core compilation/execution,
remaining migration coverage and the default-format switch remain open.
