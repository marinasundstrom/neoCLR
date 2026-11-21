# Local value boxing — 2026-11-21

Baseline neoCLR 4fd8c1f2e / Raven 79d207494. Compiler source build 548420ba5 with a
matching metadata DLL. Raven uses the earlier native core reference; execution uses
the existing synthetic selected core. No compiler source or Runtime Contract changes.

## Validation

- Focused C# nominal authoring passes. Both ordinary and extended .NET execution
  verify boxed payload copy isolation. Value-target isinst preserves compatible box
  identity and returns null for mismatched/null inputs.
- 26 CIL decoder tests and 53 extended nominal tests pass. Added decoder checks reject
  truncated/nil/non-type boxing tokens. C# and Raven BoxMain return 42 in the interpreter.
- Native macOS ARM64 runs both final fixtures and returns 42. Raven tests a mismatched
  value type, a matching value type, and copy isolation after mutating the unboxed copy.
- The final local-value admission guard was followed by a focused interpreter rerun.
  It rejects reference storage as a boxing/unboxing target; positive emission is unchanged.
- API fingerprint check passes; no unrelated website build.

Existing runtime BoxValue, IsInstance and UnboxAny are reused. No engine semantics
were redesigned. Explicit Object scope remains necessary for the result of boxing
and value-target isinst. General TypeRef classification is not inferred from names.
The imported System.Character type test remains the reduced union blocker; the
full-core generic TaskRunWork<T> blocker is unchanged. This prerequisite does not
claim either imported-value support or complete class-library compilation.

The initial Raven probe used `as` on a value target and was rejected by the compiler;
it was corrected to an explicit cast. Nullable/unwrapping behavior was not changed.

## Reproduction

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-nominal fresh/authoring
dotnet matching-compiler/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll -o fresh/RavenValueBoxes.dll samples/metadata-forwarding/value-boxing/Box.rvn
cargo test --test cil --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking extended_cli_local_value_boxes_execute_natively
python3 scripts/build-api-docs.py --check
```

Create output parent directories; use repository .NET/Xcode SDK environment settings.
Hashes record final fixtures and copied compiler. Final XML/documentation edits do
not change generated bodies. See the encoding document for primary-source comparison.
