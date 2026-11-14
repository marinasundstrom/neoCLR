# Numeric enum defaults and array qualification — 2026-11-14

Passed on macOS ARM64 with Raven `68481835e`. [Evidence](evidence.json) records
source/artifact hashes, executable results and focused-check logs.

- Sixteen native converter tests: existing converter/hierarchy contracts plus numeric
  defaults at generic/runtime-type roots, flags/aliases, unnamed values and Int32
  boundaries, invalid input, nested properties and numeric/string enum arrays.
- Public async sample, now showing numeric enum defaults before opting into names.
- Focused interpreter numeric-enum test, including both enum-array policies.
- Three runtime adapter checks and one backend malformed-service check.
- Existing JSON mapper corpus in native/interpreter execution and API-reference checks.

The final bundle reuses the exact compiled libraries/compiler/runtime from `build3`
and updates only the native backend to admit verified enum array backing in its
profile guard. `validation4` uses this bundle. The mapper corpus and focused
interpreter check use `build3`; these paths are unaffected by that final backend
admission check. API rendering uses the same `build3` library binaries, copied
unchanged into `final-bundle`. No website build or publication was performed.

The full interpreter converter suite also ran and stopped at type-valued attribute
metadata in `RuntimeNominalTypeInfo.GetCustomAttributesData`. The same attribute test
fails with the prior committed hierarchy bundle, so this is recorded as an existing
interpreter limitation rather than a numeric-enum regression. Only the focused
numeric-enum interpreter test is qualified here; native tests cover the full suite.

Reproduction with matching artifacts:

```sh
cargo test --lib reflection_enums::
cargo test -p neoclr-codegen --lib reflection_enums::
python3 scripts/validate-json-converters.py --bundle /absolute/path/to/bundle \
  --aot /absolute/path/to/bundle/bin/neoclr-codegen --output target/enum-validation
python3 scripts/validate-native-json.py --packaged-tools \
  --bundle /absolute/path/to/bundle --case json --output target/enum-mapper-validation
```

Use `-- --id json.enums.defaults` with the interpreter runner to select the focused
consumer. Exact runtime/module/object-root arguments are retained in the evidence.
Initial probes corrected test overload usage, the enum's nominal type descriptor,
and the native enum-array backing guards. Int32-only enums, other unsupported
mapping shapes and structural/nominal union prerequisites remain explicit gaps.
