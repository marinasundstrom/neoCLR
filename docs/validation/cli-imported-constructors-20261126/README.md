# Imported nongeneric constructors — 2026-11-26

The extended writer now admits imported nongeneric reference-class constructors via
ordinary TypeRef-owned MemberRefs and newobj. Both readers validate an instance,
void-result constructor signature. Runtime lowering retains exact dependency identity
and uses the existing Construct operation; normal linking validates the target method.
Special core Object/Attribute base-initializer handling remains unchanged. No new
opcode, extension feature, Runtime Contract or Raven source change is introduced.
The mapping extends the already qualified constructed-owner path and follows ECMA-335
II MemberRef and III newobj, as recorded in the existing extended CLI design research.

The authored provider Counter(int) stores its argument in a public field. The authored
and Raven consumers allocate Counter(42), read the field and return 42 in both engines.
Metadata checks assert the exact TypeRef parent and instance-void signature, preserve
snapshot bytes, and reject static/non-void constructor references. Rust negative tests
reject the same malformed images. Ten constructor-related interpreter tests and the
existing imported constructed-method native test also pass. API snapshot check passes.

## Production core probe and next gap

The previously rejected CancellationTokenSource allocation now compiles against the
full extended core and returns 42 in the interpreter. Native compilation reaches a
separate validation failure: `reference constructor requires an unconditional leading
base initializer with receiver-independent arguments`. This consumer is **not yet
qualified natively**. Do not infer full-library/default-format readiness from the
focused provider test.

Disassembly shows that CancellationTokenSource's constructor begins with three
ldloca/initobj pairs generated for local initialization, followed by ldarg 0 and the
Object base constructor call. The native leading_base_initializer recognizer currently
requires Arg(0) as the first instruction. Supporting safe local initialization before
that receiver/base-call sequence is the next separate native slice; retain the
existing restrictions on uninitialized-receiver escape and branch re-entry.
Compiler Count/Dispose projection discrepancies remain deferred to integration.

## Reproduction

Use the repository SDK and matching metadata DLL/PDB in the Raven driver.

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-imported-constructors tests/fixtures/cli-imported-constructors
dotnet ../Raven/src/Raven.Compiler/bin/Debug/net10.0/rvnc.dll neoclr --extended-cli --library --native-core-reference target/cli-typespec-20261114/bundle/lib/System.Runtime.dll --reference tests/fixtures/cli-imported-constructors/ConstructorProvider.dll -o fresh/RavenConstructorConsumer.dll samples/metadata-forwarding/imported-constructors/Consumer.rvn
cargo test --test cli_nominal_extended constructor
cargo test -p neoclr-codegen --test linking imported_nongeneric_constructors
cargo test -p neoclr-codegen --test linking imported_constructed_methods
```

Copy fresh Raven output to its fixture before engine tests. FullCore.rvnproj builds
the separate production-core probe; full-core-results.json records exact execution
commands and outcomes. No website build for this persistence change. Imported
value-receiver constructors and broader dispatch remain outside this bounded slice.
