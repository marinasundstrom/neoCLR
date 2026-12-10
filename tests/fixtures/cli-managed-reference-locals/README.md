# Managed-reference local fixtures

Generated from `ByReferenceChecks.Create()` using:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --managed-references tests/fixtures/cli-managed-reference-locals
```

The local aliases an Int32 slot, passes the alias through a generic replacement
and an increment function, and returns 42 from the original slot. The tests cover
ordinary CLI CLR execution, extended snapshots/CLR execution, native projection,
invalid references and native/extended runtime alias mutation. The Rust malformed
signature cases reject Void and nested-reference local targets.
