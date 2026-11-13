# System.Guid qualification — 2026-11-13

Author-directed bounded addition; [contract and primary-source comparison](../../../api-docs/guid.md).
System.Runtime uses ordinary native value metadata and existing cryptographic
randomness. No compiler, host binding, runtime contract configuration or temporary
CLI encoding changes are introduced.

## Reproduction

Use the qualified `target/http-message-surfaces/inputs9/bundle` compiler and hosts
(or a coherent equivalent). Build the current System.Runtime first, then compose
an isolated bundle. Other assemblies and hosts are intentionally reused.

```sh
dotnet target/http-message-surfaces/inputs9/bundle/sdk/tools/rvnc/rvnc.dll \
  neoclr --project runtime/System.Runtime/src/System.Runtime/System.Runtime.rvnproj \
  > /tmp/guid-build.log 2>&1
python3 docs/validation/guid-20261113/compose-inputs.py \
  --base-bundle target/http-message-surfaces/inputs9/bundle \
  --output target/guid-fresh-bundle --build-log /tmp/guid-build.log
python3 scripts/test-runtime-library.py --bundle target/guid-fresh-bundle \
  --output target/guid-fresh-tests --suite guid \
  --mode interpreter --mode jit --mode native
```

The compiled [consumer](../../../runtime/System.Runtime/test/GuidTests/NeoClr/RuntimeTests/Tests.rvn)
checks N/D/B/P and surrounding whitespace, uppercase input, lowercase output,
malformed lengths/separators/hex/brackets/Unicode, fixed .NET and RFC byte vectors,
independence from mutable input/output arrays, default/Empty, boxed and typed equality,
hashing, high-bit and low-field ordering, Formattable dispatch, all-one values and
16 generated UUIDv4 version/variant/roundtrip checks. Random uniqueness is not
asserted probabilistically. The guard consumer checks short/long byte arrays and
unsupported X formatting in separate processes.

## Evidence and limitations

Final result: **PASS**, five discovered cases in each of interpreter, JIT and AOT
(15 passing test executions), plus three terminal guards per mode (nine expected
failures), with final input-integrity checks passing. Four native snapshot checks
and the legacy reference fingerprint check pass. Both equality operators are
covered manually on the Guid type page because the current renderer aliases their
member filenames; this exact limitation is recorded in API maintenance.

The final `tests.json.gz` report records compiler/library/host/source fingerprints,
all mode outcomes and terminal guards. `build-evidence.json.gz` identifies the new
System.Runtime and retained bundle inputs; `build.log.gz` records the source-core
build. Native API rendering comes from the same library and XML/Markdown sidecars.
`api-checks.json` records the renderer binary identity, rendered member inventory
and snapshot verification. No full website build or publication is performed.

The initial test-discovery attempt exposed fixture-only syntax/constructor mistakes;
these were fixed before execution. An intermediate run passed all five tests in all
three modes but correctly failed its final integrity check because the test-project
catalog was reordered during the run. Final validation uses fixed inputs and adds
explicit terminal guards. An initial final-documentation attempt raced bundle copy
and failed on a missing input; rendering was restarted after composition completed.
These attempts are not passing qualification evidence.

Validation is local macOS ARM64 using the existing qualified hosts. Windows provider
qualification is reused, not rerun. Random-provider failure injection is not added;
NewGuid terminates on the existing provider's Failure result. X/ParseExact/span
surfaces and UUIDv7 remain gaps. No performance or cryptographic-secret claim is made.
