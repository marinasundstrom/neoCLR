# Static interface helper persistence/import — 2026-11-27

The initial direct Raven probe failed to write its provider: the extended nominal
profile rejected every nonabstract interface method. The native metadata API already
supports static helpers, as covered by StaticInterfaceHelperChecks. This slice ports
that existing behavior; it does not introduce default instance interface bodies.

Mapping: public static nonvirtual MethodDef plus ordinary IL body; imports use a
TypeRef-owned MemberRef and `call`. No new extension flag or opcode is needed. Both
readers accept the helper separately from abstract interface contracts. A provider
also declares Reader.Read and a concrete ReaderImplementation which supplies only
Read, demonstrating that the helper is not an implementation obligation.

The C# fixture verifies ordinary .NET execution (42), exact snapshots, definition-based
import and rejection of a malformed provider whose helper has its static flag cleared.
The Rust interpreter test executes the imported helper and rejects that malformed
provider. A focused native test runs the same provider/consumer. The full nominal
suite passes 234 tests. Existing native static-interface helper/abstract/constrained
and imported-interface controls pass. Direct Raven sources compile and return 42 in
both engines against full extended System.Runtime without IL rewriting.

Reproduction (from the repository root, with the installed SDK/toolchain on PATH):

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-static-interface-helper target/cli-static-interface-import-20261127/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --static-interface-helpers
CARGO_INCREMENTAL=0 cargo test --test cli_nominal_extended
CARGO_INCREMENTAL=0 cargo test -p neoclr-codegen --test linking static_interface_helpers_execute_natively -- --exact
python3 docs/validation/cli-static-interface-import-20261127/run.py
python3 scripts/build-api-docs.py --check
```

The runner uses checkout-specific SDK/core/seed/JIT-host paths; adapt them elsewhere.
Build runtime binaries and sync the current metadata DLL into the Raven driver before
running it. Fixtures in tests/fixtures/cli-static-interface-helper come from the C#
command. Logs, results and hashes retain execution evidence. API manuals and XML
summaries describe the development scope; API fingerprints pass. No website build.

Public static helpers are qualified here; private helpers and arbitrary generic or
dependent combinations are not claimed. Compiler source and Runtime Contracts remain
unchanged. Full-library compiler admission, format defaults and final handoff remain open.
