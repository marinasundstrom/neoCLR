# Static classes and selected Object scope — 2026-11-21

This closes metadata prerequisites identified by the dynamic-array overload probe.
Both readers now admit ordinary CLI Abstract|Sealed reference classes. Abstract
value types remain rejected. Existing abstract-instantiation and sealed-inheritance
checks remain in force; no Raven type semantics are changed.

The writer retains the explicitly selected external Object provider for static and
ordinary default class ancestry and implicitly emitted base-constructor calls. An
explicit fieldless selected Object base is admitted. IsExternalInit and
NullableAttribute obtain their core AssemblyRef directly: they no longer create an
unrelated core Object TypeRef as a side effect. Nullability stays in standard custom
attributes; no new flags, extension opcodes or metadata streams are introduced.

.NET comparison: [static-class guidance](https://learn.microsoft.com/en-us/dotnet/standard/design-guidelines/static-class)
and the [C# class specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/classes#15224-static-classes)
use abstract/sealed behavior and implicit Object ancestry. The authored static
method is loaded and invoked on .NET as a control. neoCLR's explicit Object-provider
selection is retained; this fixes persistence of its existing contract rather than
redesigning ancestry or making arbitrary imported class bases supported.

Validation:

- 203/203 C# metadata checks, including actual CLR invocation, byte-identical
  reread/write, exactly one selected Object TypeRef with nullable and init markers,
  explicit/implicit class ancestry, and malformed abstract-struct rejection.
- 121/121 Rust extended nominal metadata tests. The new Raven consumer returns 42;
  an authored malformed Abstract|Sealed struct is rejected by the runtime reader.
- Focused native Raven consumer returns 42 with the actual external Object artifact.
- API documentation fingerprint check passes; no new public API is introduced.

The Raven sample uses a static Utilities class, nullable Object echo calls, literal
null, and construction of an ordinary Marker class. Its checked-in artifact has
assembly identity RavenStaticRoots2 (the stable file is RavenStaticRoots.dll).
No compiler-source modification is needed. Use Raven main with the matching updated
NeoCLR.Metadata.Experimental dependency. The primitive/reference bootstrap remains
explicit; the auxiliary test core supplies identity only, not replacement runtime
Object behavior.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-static-storage fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library --core-reference api-docs/reference/NeoCLR.CoreProbe.dll --reference tests/fixtures/cli-nominal-extended/RavenObjectRoot.dll --object-library RavenObjectRoot2 -o fresh/RavenStaticRoots2.dll samples/metadata-forwarding/static-root/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_static_class_selected_root
python3 scripts/build-api-docs.py --check
```

Still open: the full dynamic-array Raven fixture's source/imported RuntimeTypeHandle
and ValueType ownership, full-core optional parameter defaults, earlier array opcode
persistence gaps, and the full-library/default-format qualification gates. This slice
does not qualify the full class library or change output-format defaults.

## Validation correction (2026-11-21)

The default 203-test command does not invoke ExtendedBoxingCoreChecks. Its dedicated
command initially rejected the new derived test owner because the test had not called
CompleteClassBaseReference. The setup now supplies all three imported Object slots
and the fieldless layout contract. `--extended-boxing-core <fresh-directory>` passes,
including nullable/init marker scope, explicit/default bases and snapshot assertions.
The earlier wording above grouped that coverage under the default suite incorrectly;
the Raven interpreter/native execution evidence remains unchanged. See root-contract.txt.
