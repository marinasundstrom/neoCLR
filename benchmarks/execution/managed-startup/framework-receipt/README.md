# Reusing native framework metadata validation

This experiment asks whether an empty managed entry can start faster by reusing one result from preparing the same framework in a previous process. The artifact is a 40-byte receipt for structural validation of the native framework images. It contains a schema marker and a SHA-256 digest. The production loader on main does not consume receipts.

## What a receipt establishes

Before deserializing a binary NEOX module, the native reader walks its CBOR payload. It checks lengths, nesting and node budgets, UTF-8, permitted value kinds, minimal encodings, unique map keys and the end of the payload. These checks depend on the input bytes and reader profile. A cache miss runs the usual reader for each dependency and the System seed. Only after they all decode successfully does the process atomically replace the receipt. A hit skips the structural walk, then deserializes each image into fresh process-owned metadata. Both paths check the envelope and supported semantic format.

The key covers the ordered dependency and seed bytes, including their envelope and semantic format, the verifier executable (which includes the runtime contract), the host adapter binary, the object-root dependency index and binding options. Each image digest uses the same buffer as its decoder. Reordering equivalent options can cause an extra miss. The experiment is restricted to the native macOS managed-JIT command used by this suite. It has no PE import path or persistent executable code.

The launcher, runtime, host adapter and private cache directory are trusted. Use a private parent directory on a trusted local filesystem. The proof is a same-user build artifact. Its digest identifies inputs and does not authenticate a publisher. Someone able to replace both the receipt and its expected contents as the current user is inside this trust boundary. The reader rejects unexpected length or schema and refuses symlink receipts, unowned files or group/world-accessible caches. The single cache slot permits a changed framework to replace the previous one.

## What must run in each application

The application always goes through the full decoder. The combined program still validates source identities, references, accessibility, signatures, field initialization and borrows, then performs reachability, specialization and dispatch selection. One reason this boundary matters appears in the verifier's constructor analysis. A construction instruction in the application can require an additional initialization analysis of a framework value-type constructor. A receipt issued for an earlier application cannot answer that question. [Verifier](../../../../src/verifier.rs) · [Load-set preparation](../../../../runtime/codegen/src/linking.rs)

## Results on Apple M1

Four fresh-process trials per engine and scenario, using one release executable. Values are medians. CPU, elapsed time and allocation counts through entry share the same marker. Load CPU includes reading, decoding and constructing the runtime context. Peak RSS covers the whole process.

| JIT | Scenario | Entry elapsed (ms) | Entry CPU (ms) | Load CPU (ms) | Rust allocation calls | Requested (MiB) | Peak RSS (MiB) |
|---|---|---:|---:|---:|---:|---:|---:|
| Eager | Ordinary loader | 1432.6 | 1410.9 | 71.0 | 12,425,771 | 3863.3 | 482.0 |
| Eager | Empty cache, build | 1448.2 | 1431.2 | 176.8 | 12,425,823 | 3863.3 | 495.4 |
| Eager | Existing receipt | 1429.3 | 1417.5 | 151.9 | 12,204,548 | 3844.6 | 496.5 |
| Eager | Changed dependency, rebuild | 1495.0 | 1468.0 | 185.6 | 12,429,995 | 3865.5 | 481.9 |
| Lazy | Ordinary loader | 3009.5 | 1739.0 | 83.8 | 12,425,565 | 3863.1 | 512.6 |
| Lazy | Empty cache, build | 3436.6 | 1951.7 | 201.8 | 12,425,617 | 3863.1 | 488.4 |
| Lazy | Existing receipt | 3707.4 | 1949.0 | 188.7 | 12,204,342 | 3844.4 | 501.3 |
| Lazy | Changed dependency, rebuild | 2774.5 | 2056.4 | 221.6 | 12,429,789 | 3865.4 | 505.2 |

Framework-only preparation starts with the input buffers in memory. It includes hashing the executable, host and framework, reading the receipt, decoding the images and publishing a new receipt on a miss. These are parts of the load time above.

| JIT | Scenario | Key and lookup CPU (ms) | Decode CPU (ms) | Preparation CPU (ms) | Preparation elapsed (ms) |
|---|---|---:|---:|---:|---:|
| Eager | Empty cache, build | 107.5 | 65.7 | 173.5 | 174.2 |
| Eager | Existing receipt | 107.8 | 41.1 | 148.8 | 149.5 |
| Eager | Changed dependency, rebuild | 109.7 | 71.0 | 181.9 | 183.9 |
| Lazy | Empty cache, build | 120.9 | 78.6 | 198.7 | 367.2 |
| Lazy | Existing receipt | 137.6 | 46.8 | 184.3 | 350.7 |
| Lazy | Changed dependency, rebuild | 131.1 | 90.4 | 217.9 | 251.3 |

A valid changed dependency differs in a source sequence point. Both engines rebuilt the receipt for it, then reproduced the changed-input direct module and report on a subsequent hit. Removing a host binding also forced a rebuild. A malformed framework payload, a nonminimal CBOR map header, a truncated receipt and an unknown receipt schema all failed before entry. An application containing a stack underflow still failed joint verification on a cache hit.

For each engine the empty-entry receipt also served Hello World, collections and reflection unchanged. Each produced the expected stdout and exit status. All ten direct/hit pairs (four applications and the modified dependency on both engines) produced byte-identical selected NEOX modules and JSON reports. [Fingerprints, audit hashes and individual trials](results.json)

## Decision

Keep the receipt experimental. A hit avoided 221,223 Rust allocation calls and about 18.7 MiB of cumulative requests on each engine. Framework decoding saved about 25 ms of eager CPU and 32 ms of lazy CPU relative to building the receipt. Computing the key and checking the receipt took 108 ms and 138 ms respectively on hits. Against the ordinary loader, median load CPU therefore **increased** by 81 ms on eager and 105 ms on lazy. Empty-entry CPU showed no net improvement. Load is measured directly in every trial. The wider variation in time to entry, particularly during the lazy runs on this shared machine, limits conclusions from wall time or peak RSS.

A future experiment could supply a verifier build identity and host contract identity from a trusted SDK installation, then measure content validation separately. The measured decoding savings apply to the structural walk on these inputs. Addressing most of the time before entry would require evidence about more expensive work in combined-program verification and linking.

## Reproduction

Use the native entry, Hello World, collections and reflection assemblies from the [managed startup suite](../README.md). In a disposable checkout of the base revision `d4194e151`, apply the patch and build the binary and fixture tool.

```sh
git apply --unidiff-zero /path/to/prototype.patch
cargo build --release -p neoclr-codegen --bin neoclr-codegen --example framework-fixture
python3 /path/to/qualify.py --out "$CASES" --sdk "$SDK" --host "$HOST" \
  --codegen target/release/neoclr-codegen \
  --fixture target/release/examples/framework-fixture --results results.json
```

The Python driver uses the adjacent suite's command builder. It runs one process at a time, warms each engine, then repeats the four scenarios in forward and reverse order. Each measurement is a fresh process with a warm OS file cache. The entry marker is immediately before the native host invokes the selected managed entry. CPU uses the process clock. Elapsed time includes process creation. The Rust allocator counts calls and requested bytes through entry, including reallocations and excluding native host allocations. Peak RSS and exit CPU come from wait4 over the whole process. Output comparisons run separately from timed launches.
