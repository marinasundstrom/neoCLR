# Authored reference test correction — 2026-11-14

The test expectation was wrong. Commit `da9e6aec7` intentionally removed the
nonvirtual generic-instance-method rejection in `CreateMethodReference` and
updated its XML remarks. The negative `GenericInstance` assertion in
`AuthoredFunctionReferenceChecks` was left behind. The current implementation and
[documented API](../../../api-docs/experimental-metadata.md#symbol-authored-method-interface-bounds--development-2026-10-16)
agree that ordinary nonvirtual generic instance methods are supported. This reuses
the existing .NET-style generic owner/method distinction; no contract change or
production implementation fix is needed.

Replace that assertion with a method on `Box<T>` taking `T` and method parameter
`U`, returning `U`. Check nonstatic/nonvirtual kind, interning, and substitution to
Int32/Boolean. Emit a forwarding call so the fixture's native serialization checks
exercise the constructed reference. Retain wrong owner/method arity and generic
virtual-slot rejection checks.

Validation command (matching SDK via DOTNET_ROOT and PATH):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --authored-references
```

[Before](before.log): reproduced the expected-ArgumentException failure at the
stale assertion. [After](after.log): the complete authored-reference group passes.
This resolves the failure recorded in the prior jagged-import receipt; historical
receipts remain unchanged. No runtime/compiler/API/website behavior changed, so no
new execution-engine matrix or API snapshot was needed.
