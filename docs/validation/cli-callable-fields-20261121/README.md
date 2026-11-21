# Callable instance fields — 2026-11-21

Existing structural function expressions now persist in instance-field signatures.
Owner-scoped function TypeSpecs/Invoke MemberRefs preserve VAR placeholders until
validated against the actual caller. No new instruction, table or feature bit is used.
See [the format contract](../../design/extended-cli-v1.md#callable-instance-fields-and-owner-scoped-invocation-2026-11-21).

## Validation

- Raven Consumer.rvn in samples/metadata-forwarding/callable-fields compiles with the
  current metadata DLL and source 5cadb9164. Its generic callback box initializes,
  replaces, returns and invokes stored static callbacks. The three entry points return
  42 in interpreter and native ARM64 directly from the extended PE.
- Four authored entries cover generic class and struct constructor/field invocation
  and returning a stored callback for caller-side invocation. Both engines return 42.
  The same graph's ordinary CLI output, with Func representation, also returns 42 on
  .NET. This is an ordinary-output comparison; .NET does not accept the structural
  0x53 signature expression itself.
- Snapshots preserve the exact image, and FieldDefinition.TryGetSignature retains
  the formal VAR parameter/result of the callable field type.
- Two malformed field signatures (wrong VAR scope, unsupported convention) reject in
  both readers. A patched nongeneric caller invoking an open VAR-bearing Invoke
  MemberRef rejects in runtime admission. C# reading preserves bodies without claiming
  full executable validation.
- All 70 nominal metadata tests and 203 C# metadata contract groups pass. The native
  focused test runs all seven authored/Raven entries. API fingerprints pass.
- The unchanged full-core project includes all 263 System/neoCLR sources. It now
  advances past FunctionEqualityComparer<T>.equal/hash and stops at the Int64 field
  System.Time.Instant.StoredTicks (NEOMETA003). No sources were edited/excluded.
  See the retained full log/project. No unrelated website build was run.

## Comparison and limits

The persistence mechanics follow ECMA-335 Field/MemberRef signatures and field/callvirt
instructions, as used by the existing callable slice. neoCLR keeps its structural
function signature extension rather than introducing a nominal delegate type. A
callable field does not inline its parameter/result storage. Existing runtime value,
initialization, GC and fault semantics are unchanged; no engine implementation changed.

Binding still covers the existing global static targets. Captured/instance binding,
method-generic operands, readonly fields, wide scalar field/signature persistence,
complete source-core bodies/imports and the default-format change remain gaps. General
open tuple/union TypeSpecs are not newly admitted by allowing VARs inside function
TypeSpecs. Source-language and Runtime Contract configuration remain unchanged.

## Reproduction

Use the repository .NET and Xcode SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-callable-fields fresh/authored
dotnet target/cli-callable-fields-20261121/compiler/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll -o fresh/RavenCallableFields.dll samples/metadata-forwarding/callable-fields/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking callable_fields
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

For full core, copy full-core.rvnproj to a fresh directory and invoke the same compiler
with `neoclr --project <copy>`. Runtime Contracts and AsyncLibrary settings are identical
to the preceding full-core gate. Raven main's later commits only update documentation;
compiler source remains 5cadb9164. sha256.txt identifies retained fixture inputs.
