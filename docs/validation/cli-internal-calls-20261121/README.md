# Bodyless runtime services — 2026-11-21

The writer and both readers retain existing global InternalCall declarations using
standard MethodDef implementation flag 0x1000 and zero RVA. No new metadata extension.
Runtime service names/signatures and source semantics remain unchanged.

Validation:
- C# metadata controls inspect standard InternalCall and zero body RVA, public loaded
  implementation flags, and exact immutable snapshot round-tripping. Ordinary CLR
  does not provide neoCLR's runtime service registry; CLR execution is not claimed.
- Authored and Raven Main compare MathAbs(-42.0) with 42.0 and return 42 in the
  interpreter. NativeMain calls WriteLine and returns 42 in both engines, using the
  existing native --bind-console-write-line provider and aot-scalar/console.c host.
- Body-bearing, instance and unsupported-flag declarations reject in both readers.
  An unknown service name reads but fails runtime binding, preserving that boundary.
- 106 nominal interpreter tests and 203 C# contract groups pass. After extending the
  fixtures with WriteLine, both focused interpreter tests pass again. Two native
  entry executions and the API snapshot check pass.
- Raven unified main source baseline 8b49fc998 with refreshed metadata DLL. The small
  sample uses the existing host-core bootstrap so MethodImplAttribute resolves from
  the selected core. No new Runtime Contract configuration or compiler source change.
- Full-core includes all 263 sources without exclusions and now stops at call.generic.
  It has not emitted the full library, and the default-format switch remains gated.

Remaining gaps encountered and retained in the migration scope:
- MathAbs lacks a native backend service binding. native-math-gap.log captures its
  rejection; WriteLine qualification does not imply general native service support.
- The original cast-based sample hits unsupported floating-to-integer conv.i4
  lowering. float-conversion-gap.log records the rejection; no semantic divergence
  is intended. The comparison-based sample isolates InternalCall persistence.
- Generic/byref and other service signatures require their separate persistence work.

Reproduce with repository SDK environments and fresh output directories:

```sh
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests -- --extended-internal-calls fresh/authored
dotnet path/to/rvnc.dll neoclr --extended-cli --library -o fresh/RavenInternalCalls.dll samples/metadata-forwarding/internal-calls/Consumer.rvn
cargo test --test cli_nominal_extended
cargo test -p neoclr-codegen --test linking cli_internal_calls
dotnet run --project tools/metadata/NeoCLR.Metadata.Experimental.Tests
python3 scripts/build-api-docs.py --check
```

Copy full-core.rvnproj into a fresh directory and invoke `neoclr --project <copy>`.
