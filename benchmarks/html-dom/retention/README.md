# Keeping the selected Shipping option

The captured Shipping response selects `lb` in the price-unit field. The generator inserts unselected sibling options immediately before it and verifies that `lb` is still the field's only selection. Each run reads the file inside the query function. After that function returns, the caller holds just one object:

- **Eager subtree.** The pre-migration library returns an option with its own attributes and text child.
- **Production typed view.** The current library returns an `HtmlOptionElement` over a row in its document-owned tree.
- **Lazy façade.** An `OptionView` containing a row index and a reference to the compact document. Keeping the view also keeps the source string and both row tables.
- **Detached copy.** A new `HtmlElement` constructed from the façade's tag, the two attributes present on this fixture, and its text. The copy routine is specific to this fixture.

All paths check the selection, its value `lb`, and its label `pound`. The harness collects once with the result live, calls `GC.KeepAlive`, then returns from that frame and collects twice more. The second sweep measures what releasing the selected option actually freed. The third sweep must reclaim zero objects and zero bytes.

## Production compared with the eager baseline and prototype

The rerun uses the same query against both library versions, verifies that the result is an `HtmlOptionElement`, and compares it with the prototype's `OptionView`. Each number is the bytes freed on releasing the only remaining option. [Per-process bytes and object counts](typed-retention.csv)

| Price options | Form bytes | Eager subtree | Prototype | Production |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 1,385 | 30,734 | 619,357 | 561,717 |
| 258 | 11,625 | 30,734 | 4,832,157 | 4,307,509 |
| 1,026 | 42,345 | 30,734 | 19,269,021 | 16,753,429 |

On the largest form the production option retained 2.40 MiB (13.1%) less than the prototype and 545 times as much as the eager option. Both views keep their backing documents reachable. The prototype holds the input and two tables of offsets. Production holds rows containing tag names or decoded text, plus attribute objects. The production sweep freed 1,069 tracked objects for the largest form, versus six for the prototype and eight for the eager subtree. This comparison measures the lifetime of one selection after the rest of the application has released the document.

The same instrumented JIT, host, runtime seed and dependency binaries ran both SDK builds. Only the System.Web library and its separately compiled benchmark executable differed. Two fresh processes per case returned identical counts, the final control sweeps were empty, and the eager and prototype counts reproduced the original measurements.

| System.Web implementation | System.Web.dll SHA-256 | Retention.dll SHA-256 |
| --- | --- | --- |
| Eager baseline | `c73f4be51218fa25fe598bb2a72437c764ed4f805a33a01a05975521fec8d6fe` | `1b606f319af5d5e121f6feafa9b65061c100b145bc72d2e3bba635be80db5ed5` |
| Production at `7fc73db3a` | `1a5c32dbf8620190306bfecefee1846b19a1f3ac329693c0707547ca28ab66b9` | `5d7a6ea4a09090da1e5ad6d3c5f34ed0bbf8de3cf6105a0032fe26a52047925a` |

## Original eager, prototype and detached measurements

Each column reports bytes released when the caller lets go of the selected option. Both runs of every case gave identical counts. [All 18 process results](measurements.csv)

| Price options | Form bytes | Eager subtree | Lazy façade | Detached copy |
| ---: | ---: | ---: | ---: | ---: |
| 2 | 1,385 | 30,734 | 619,357 | 30,734 |
| 258 | 11,625 | 30,734 | 4,832,157 | 30,734 |
| 1,026 | 42,345 | 30,734 | 19,269,021 | 30,734 |

The eager option and the detached copy each retained eight tracked objects. The façade retained six at every size, but the storage behind them grew to 18.38 MiB on the largest form. Use the façade for navigation while the document is already needed. A component or cache that outlives the document can detach the option and release the rest. The byte counts describe this prototype's row arrays on this VM. They do not predict the footprint of a packed native table.

The default branch budgets allowed all three cases through 450 price options. At 1,026 options the eager parse reached the managed object limit and the compact parse reached an array limit. For the matched comparison the probe sets one budget for every process: 32,768 managed objects, 1,048,576 logical array elements, and 256 MiB of logical array payload. Those limits bound execution and do not preallocate the reported bytes.

## What the bytes measure

The benchmark-only [probe](retention-probe.patch) counts the allocator-requested sizes of blocks deallocated on the collecting thread during the managed object table's sweep. This includes released slots, backing buffers, strings and any object-table pages released by that sweep. Allocator rounding, resident memory, JIT code and peak parsing allocations are outside this measurement. Object-table occupancy can affect the byte count for a small subtree. Each case starts a fresh process.

## Reproduce on macOS ARM64

Use a separate checkout of the demand-driven JIT at `ff4ef49649c1200d5cc209577a9f34a1caf2c42c`. From this benchmark directory, with `engine` pointing to that clean checkout, `cli` to its demand-capable CLI and `NeoClrBundleRoot` to a development bundle containing the eager HTML library:

```sh
git -C "$engine" apply "$PWD/retention-probe.patch"
cargo build --manifest-path "$engine/Cargo.toml" --locked --release -p neoclr-codegen
"$NeoClrBundleRoot/bin/rvnc" neoclr --project Retention.rvnproj
python3 measure.py --cli "$cli" --compiler "$engine/target/release/neoclr-codegen" \
  --host "$NeoClrBundleRoot/bin/neoclr-jit-host.dylib" --lib "$NeoClrBundleRoot/lib"
```

To reproduce the library comparison, compile the same retention project once per library version. The eager DLL predates the node-table migration, and its `HtmlElement` class changed to an interface in production. Keep the matching runtime module set with each compiled benchmark. The `library` mode invokes the public parser in whichever System.Web assembly is loaded.

```sh
# Set eager and production to the respective SDK roots, and host to the shared JIT host.
for version in eager production; do
  if [ "$version" = eager ]; then
    export NeoClrBundleRoot="$eager"
    set -- library facade
  else
    export NeoClrBundleRoot="$production"
    set -- library
  fi
  "$NeoClrBundleRoot/bin/rvnc" neoclr --project Retention.rvnproj
  python3 measure.py --cli "$cli" --compiler "$engine/target/release/neoclr-codegen" \
    --host "$host" --lib "$NeoClrBundleRoot/lib" --assembly bin/neoclr/Retention.dll \
    --modes "$@" > "$version.csv"
done
```
