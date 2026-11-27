# Static interface property persistence — 2026-11-27

The initial Raven provider and API-authored fixture both failed extended nominal
writer admission: static property accessors carry SpecialName, while the new helper
check admitted ordinary static methods only. The writer now normalizes that flag for
associated getters/setters, as it already does for class property accessors.
No blanket SpecialName exception is added for unrelated helper methods.

The fixture verifies a read-only static Answer property through .NET reflection and
a separate imported accessor call. Exact extended snapshots preserve Property,
PropertyMap and MethodSemantics associations. Clearing the accessor's static flag is
still rejected. The API-authored consumer and direct Raven sample return 42 in both
engines against full extended System.Runtime. Nongeneric and generic-owner helper
method controls also pass. No Rust implementation change or rebuild was needed.

Reproduction from the repository root with dotnet on PATH:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-static-interface-property target/cli-static-interface-property-20261127/authored
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-static-interface-helper target/cli-static-interface-property-20261127/method-control
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-generic-interface-helper target/cli-static-interface-property-20261127/generic-control
python3 docs/validation/cli-static-interface-property-20261127/run-authored.py
python3 docs/validation/cli-static-interface-property-20261127/run.py
python3 scripts/build-api-docs.py --check
```

Sync the matching metadata bridge DLL into Raven's driver directory before compiling.
Runners use checkout-specific SDK/core/seed/JIT-host paths. Logs/results/hashes retain
execution evidence; the native runtime binaries are unchanged from the preceding
static-helper implementation. API manuals and the writer XML summary are updated;
API fingerprints pass. No website build is necessary.

This is read-only static-property qualification; setters and broader generic property
combinations are not claimed as executed coverage. No compiler source, Runtime Contract
or default-format change. Full-library and final handoff gates remain incomplete.
