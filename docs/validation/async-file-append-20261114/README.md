# Asynchronous append foundation — 2026-11-14

Author-selected first slice of the [logging proposal](../../design/asynchronous-file-logging.md).
Implemented on main after b696cc3bf; these worktree source fingerprints identify
this qualification before the subsequent buffered logger/options work.

The public append operation now returns Task<Result<Void, FileWriteError>> and
accepts cancellation. The blocking helpers have explicit Sync names, and maintained
JSON, localization and logging consumers were migrated. See the
[API contract](../../../api-docs/storage-items.md#asynchronous-append-development-2026-11-14).

## Evidence

- macOS ARM64 interpreter/JIT/native consumer: UTF-8 preservation, repeated await,
  collection while an operation is retained, preflight errors, missing parent,
  nonregular destination, pre-cancellation/no file creation, and empty creation.
  All three modes passed. JIT emitted the existing DAM2004 retention warning.
- Rust worker test: deterministic pending work, copied inputs, four-worker saturation,
  cancellation cannot complete before worker acknowledgement, teardown drops the
  owner without returning its still-held capacity, and eventual native cleanup.
- C worker test under UBSan: copied-input ownership, saturation, cancellation before
  open, cancellation after exactly one 64 KiB chunk, close failure, and owner teardown.
  The existing synchronous file-output C test also passed. Test-only barriers/faults
  are compile-time instrumentation, not production environment switches.
- Existing logging contracts: 16 tests in each of three modes (48), plus four guards
  in each mode (12). Standalone file logging: three native sample runs passed,
  including append preservation and environment overrides.
- Matching runtime/API snapshot refresh and check passed; four native-snapshot and
  four class-library-layout tests passed. No website build was required.

Commands and output are retained in the adjacent reports. Build inputs were composed
with `compose-inputs.py` from the verified logging-reload bundle, rebuilding Runtime,
Neo.Configuration.Json, Neo.Logging and Neo.Localization with the bundled Raven
4f7619fd8-working compiler, then building release runtime/codegen and the current
native helper host. Final local bundle: `target/async-file-append-20261114/bundle`.

Reproduce the managed qualification with:

```sh
python3 scripts/validate-file-append.py --bundle <matching-bundle> --output <fresh-directory>
cargo test -p neoclr file_append::tests --lib
```

Compile `docs/experiments/aot-console/file-append-test.c` with a matching platform C
compiler, C11, warnings-as-errors and UBSan, then run in an isolated working directory.
On this machine the Xcode toolchain and MacOSX26.2 SDK were used. The test includes
file-output.c directly to inject deterministic barriers and close failure.

## Limits and deliberate differences

.NET remains the append-behavior baseline; ordinary async names and explicit Sync
alternatives follow neoCLR's existing convention. Busy is typed admission failure,
not an exception. Native workers retain only copied UTF-8 and bounded capacity;
managed callbacks remain on the owner completion queue. The initial native adapter
reuses the existing invocation completion host and Task callback bridge. It does
not make managed guest worker leases support arbitrary I/O.

Windows branches are implemented but not executed in this qualification. Collector
matrix, native OS asynchronous file handles and high-throughput batching are not
claimed. A blocked OS call can outlive invocation teardown, but cannot use freed
guest state or release its admission capacity prematurely. Cancellation/IO failure
can leave partial output; no atomic-record, fsync or retry guarantee is added.

Buffered FileLoggerProvider, logging Flush/Stop and Neo.Options are subsequent
slices, not claims of these foundation test results.
