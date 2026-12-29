# PostgreSQL mapper benchmark — development

Two async process-isolated cases use the public mapper API and a reused connection:

- `postgres.positional-1`: one generated row, plain positional integer parameter.
- `postgres.named-32`: 32 generated rows, a named parameter object, reflected result objects.

Each operation executes a parameterized SELECT, buffers and materializes every row,
and verifies count, scalar properties and the sum of IDs. SQL is read-only and needs
no permanent schema. Connection setup and parameter-object construction precede READY;
all execution, parameter binding, mapping and checks run between BEGIN and END. Setup,
JIT compilation and connection opening are reported separately as process startup.
This is end-to-end latency/throughput including PostgreSQL, Docker networking and
result checks, not a measurement of mapper CPU in isolation. The two cases differ in
both binding and row count; do not interpret their difference as named-binding overhead.

Use a disposable, loopback-only trust-authenticated PostgreSQL server, as described in
[SQL qualification](../../docs/experiments/sql-postgresql/README.md). Do not use an
application database. Record the image ID, server version and host/container settings
with results. The server must remain running at the recorded port through all rounds.

First obtain a passing query qualification recipe with `--queries-only --aot`.
Then build and run using the existing [benchmark runner](../framework/README.md):

```sh
python3 benchmarks/postgresql/prepare.py \
  --recipe target/sql-query-validation/validation.json \
  --postgres-port PORT --output target/postgresql-benchmark
python3 benchmarks/framework/runner.py \
  --manifest target/postgresql-benchmark/manifest.json \
  --output target/postgresql-benchmark/results.json \
  --rounds 3 --warmups 2 --operations 8 --timeout 300
```

Preparation verifies qualification input hashes and fingerprints the worker, generated
port configuration, reflection roots and native artifacts. The runner verifies its
manifest inputs before/after all rounds and retains every sample. This is currently a
macOS host recipe; AOT emits the application ahead of time and links the same shared
native host used by JIT. It is not a self-contained deployment qualification. Windows and .NET/Go/JavaScript comparison programs remain work. The separate
[HTTP benchmark](../http-server/README.md) records the composed HTTP+JSON+SQL workload;
its results are not measurements of these mapper-only cases.
The worker is explicitly registered through the runner's marker protocol because
attribute discovery does not yet support Task-returning benchmark methods.

## Validation status — 2026-10-13

The worker compiles with the Preview 14 bundled Raven compiler and reference libraries;
the preparation script passes Python syntax checks. No mapper-only timing run or full
preparation run is claimed for this snapshot. Run the qualification recipe and both
cases before using results as performance evidence.

The worker uses separate bounds checks and awaits a selected query operation in a
local binding. Compound comparison parsing, await in a value-producing block, and
await inside compound assignment exposed compiler limitations during preparation;
these source forms avoid those limitations without changing the measured queries.
They are compiler gaps, not permanent Raven or neoCLR contracts.

## Frame decoding

[Frames.rvn](Frames.rvn) registers synchronous cases with `NeoClr.Benchmarking.BenchmarkSuite`. The project compiles the provider's [Wire.rvn](../../runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System/Data/PostgreSql/Wire.rvn) into the worker so it exercises the same header decoder and body reader as the provider. The header and body are slices of the same prebuilt array. Each complete-frame operation decodes the header in place, reads the body with a `PacketReader` and checks its contents and cursor. The header-only case stops after the tag and length. The control case measures the benchmark callback alone.

The cases cover an idle ReadyForQuery, a client_encoding ParameterStatus and a DataRow containing “Café 茶”. A diagnostic variant of ParameterStatus decodes the same two strings with lengths known to the benchmark and checks both NUL terminators. Comparing it with the real C-string path measures the effect of searching for the terminators. The benchmark excludes socket I/O, fragmented frame assembly and SQL row construction.

Using a macOS ARM64 development SDK and matching native host, run the following from the repository root:

```sh
"$RVNC" neoclr --project benchmarks/postgresql/Frames.rvnproj
python3 benchmarks/postgresql/prepare_frames.py --sdk "$NeoClrBundleRoot" \
  --runtime "$NEOCLR" --codegen "$CODEGEN" --host "$JIT_HOST" --output target/pg-frames
python3 benchmarks/framework/runner.py --manifest target/pg-frames/manifest.json \
  --output target/pg-frames/timing.json --rounds 3 --warmups 128 --operations 8192
```

Set `NEOCLR` to the runtime executable. The JIT and AOT workers use the same host library. Build time and input creation are outside the measured batch. Each engine runs in a private process and requires no PostgreSQL server.

For a separate allocation run, extract the `command` array of the `host-compile-link` step from a matching macOS HTTP AOT build report into a JSON file. The allocation driver uses that recipe to build a private counting host, links the same AOT object, and uses the interpreter's existing GC diagnostics. Use a fresh output directory.

```sh
python3 benchmarks/postgresql/frame_allocations.py --build target/pg-frames \
  --native-link /path/to/host-link-argv.json --output target/pg-frames-allocations
```

The driver runs 128, 384 and 640 operations in separate processes after the same 32-operation warmup. It requires the two successive differences to agree per operation. This removes fixed startup and registration costs and reports an explicit no-op control. Native results count objects and requested payload bytes by collector kind. The interpreter reports tracked objects only.

### Baseline with a header reader

On an Apple M1, three fresh processes per case and engine each ran 128 warmups and 8192 measured operations. These are median batch wall times divided by the operation count, in **microseconds**. They include the result check and benchmark callback. Startup is excluded. JIT and AOT used a paced native host with a 32 MiB heap.

| Case | Interpreter µs | JIT µs | AOT µs | Interpreter tracked objects | Native allocations / payload bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Callback only | 8.57 | 0.09 | 0.05 | 0 | 0 / 0 |
| Five-byte header only | 160 | 1.31 | 0.87 | 1 | 1 / 48 |
| ReadyForQuery | 189 | 2.08 | 1.47 | 2 | 2 / 96 |
| ParameterStatus | 1284 | 11.11 | 7.18 | 2 | 4 / 131 |
| Same status, known lengths | 1421 | 9.45 | 7.43 | 2 | 4 / 131 |
| One-field Unicode DataRow | 736 | 6.62 | 4.43 | 2 | 3 / 113 |

In this baseline, the header and body each get a reader. Together they cost 96 native payload bytes even for the one-byte ReadyForQuery body. ParameterStatus adds two strings totaling 35 bytes, and DataRow adds one string of 17 bytes. Neither text case allocates a native managed byte array per frame. The interpreter's managed count excludes the host buffers used by [its UTF-8 decoder](../../src/native.rs). It cannot be used to estimate total interpreter heap traffic.

For text, supplying known lengths helped the JIT in this run and left allocation counts unchanged. The other engines showed overlapping timing ranges across the two status cases. Measuring startup messages with their real field mix would help judge the value of avoiding unused strings while preserving UTF-8 validation.

The [measurement data](frame-results.json) includes individual batch times, allocation deltas and input hashes.

### Direct five-byte header

The framer reads the tag and signed big-endian length from the receive buffer once all five bytes are available. A header spanning reads uses the existing fragment buffer. Both paths apply the same frame and response size limits.

The columns show median microseconds per operation before and after the change, using the same inputs and batch sizes as the baseline.

| Case | Interpreter µs | JIT µs | AOT µs |
| --- | ---: | ---: | ---: |
| Callback only | 8.57 → 9.94 | 0.09 → 0.09 | 0.05 → 0.05 |
| Five-byte header only | 160.05 → 26.99 | 1.31 → 0.25 | 0.87 → 0.13 |
| ReadyForQuery | 188.64 → 81.02 | 2.08 → 1.01 | 1.47 → 0.74 |
| ParameterStatus | 1283.52 → 985.69 | 11.11 → 8.03 | 7.18 → 5.99 |
| Same status, known lengths | 1421.32 → 894.04 | 9.45 → 8.05 | 7.43 → 5.82 |
| One-field Unicode DataRow | 735.67 → 577.59 | 6.62 → 4.70 | 4.43 → 3.25 |

The header-only case now allocates zero tracked objects on all three engines. Each complete-frame case saves one tracked object on the interpreter and one allocation requesting 48 payload bytes on both native engines. The body reader and decoded strings still allocate. These measurements cover decoding a complete buffer. Fragment assembly and end-to-end query latency are outside the timed operation.

The [after measurements](direct-header-results.json) retain the batch times and allocation totals. The [protocol fixture](../../docs/experiments/sql-postgresql/Failures.rvn) passed on all three engines with a byte-at-a-time response and with four distinct rows split after successive header bytes.
