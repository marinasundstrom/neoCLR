# Metadata expectation corrections — 2026-12-02

Both failures noted during scoped-intersection qualification were stale negative
expectations, not implementation failures. No production or Raven code changed.

- `ExtendedEnumAttributeChecks` mutated an enum constructor signature to coded
  token 9 (TypeRef row 2) and expected immediate rejection. External enum identities
  are deliberately preserved until dependency linking. The test now derives all
  local non-enum TypeDefs from the actual image and still rejects those and nil.
  Existing enum payload/identity checks and CLR execution controls remain.
- `AuthoredStructuralConstraintChecks` rejected an intersection containing an
  explicitly authored constructed interface. Interface authoring now establishes
  extension eligibility. The test accepts a type satisfying both bounds, rejects
  types satisfying only one and rejects a duplicate bound. It separately verifies
  that reading the persisted external intersection without its provider snapshot
  still fails. The original union roundtrip remains independent.

Existing contract evidence:
[imported enum dependency validation](../cli-parameter-attributes-20261126/README.md)
and [authored interface admission](../cli-intersection-field-signatures-20261202/README.md).
These are existing neoCLR structural extensions; ordinary CLI enum identities still
use TypeDef/TypeRef and custom-attribute blobs. No new encoding or semantics.

Validation: metadata test project build succeeded with zero warnings/errors; the
complete C# metadata contract suite passed **204/204**, including the previous
failures. See contracts.log. Commands from repository root:

```sh
dotnet build tools/metadata/NeoCLR.Metadata.Experimental.Tests --no-restore -v quiet
dotnet tools/metadata/NeoCLR.Metadata.Experimental.Tests/bin/Debug/net10.0/NeoCLR.Metadata.Experimental.Tests.dll
```

This test-only change reuses the preceding Raven/both-engine execution evidence;
it does not qualify full implementation libraries or close the default-format and
handoff gates. No Rust build was needed and cleaned caches remain absent.
