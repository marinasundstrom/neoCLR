# Imported generic global calls — 2026-11-27

Work began November26; this qualification completed November27. Existing public
ImportReference/MakeGenericInstance/Call authoring accepted generic global functions,
but extended writing required local MethodDefs. Imports now persist as generic
MemberRef signatures and MemberRef-owned MethodSpec rows. Namespace/global ownership
uses the existing extended MemberRefParent relationship; no new extension bit or IL
instruction is introduced. The generic call mechanics match CLI MethodSpec/MVAR use.

Both readers accept the imported form with bounded arity and signature validation.
Runtime lowering substitutes imported return contracts as well as parameter types.
The runtime resolver previously rejected all generic imports; it now admits global
ones while retaining exact assembly/revision/namespace, method arity, parameter,
constraint and substituted return checks. Imported generic nominal methods remain
outside this change; those are the next migration task, including interface admission.

## Validation

- Authored provider Echo<T> and consumer Relay<U> preserve open forwarded MVAR.
  Raw checks identify two MemberRef-owned MethodSpecs and the caller MVAR blob.
  The public snapshot round-trips exactly.
- Authored Int32 forwarding and direct Double invocation both return42 in interpreter
  and native execution. Raven's generic global forwarder also returns42 in both engines.
- Wrong MethodSpec arity rejects in the C# reader and runtime; a generic call using a
  bare MemberRef rejects in runtime decoding. A mismatched imported return contract
  rejects load/verification. These tests do not weaken dependency identity checks.
- Four existing local generic method tests (including structural arguments and malformed
  metadata) pass after changing internal MethodSpec storage to retain full method tokens.
- API documentation snapshot passes.

Raven compilation uses the saved full-core project/Runtime Contract because the minimal
standalone command reports a missing Self contract. Executable fixture tests supply the
explicit minimal System.Runtime1 core used by the provider. This qualifies the imported
call, not all production core APIs or full implementation libraries. No compiler source,
Runtime Contract settings or output defaults are changed. The compiler's Count/Find/
BeginScope admission discrepancies remain assigned to integration.

## Reproduction

Use the repository SDK environment, matching metadata DLL/PDB in Raven's driver, and
CARGO_INCREMENTAL=0 for Rust. Target paths retain the November26 working-directory date.
Refresh matching fixture outputs before running the focused Rust groups.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-generic-calls fresh
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --project target/cli-imported-generic-calls-20261126/RavenGenericCalls.rvnproj
cargo test --test cli_nominal_extended imported_generic_global_calls
cargo test -p neoclr-codegen --test linking imported_generic_global_calls
cargo test --test cli_nominal_extended generic_method
python3 scripts/build-api-docs.py --check
```

The saved project contains exact source/core/provider paths. The sample is
`samples/metadata-forwarding/imported-generic-calls/Consumer.rvn`. Artifact hashes
identify executable fixture inputs and compiler/metadata binaries. No unrelated website
build is needed. Full-library execution, remaining metadata combinations, default-format
simplification and the final integration handoff remain open.
