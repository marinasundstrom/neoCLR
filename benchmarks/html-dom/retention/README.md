# Keeping the selected Shipping option

The captured Shipping response selects `lb` in the price-unit field. The generator inserts unselected sibling options immediately before it and verifies that `lb` is still the field's only selection. Each run reads the file inside the query function. After that function returns, the caller holds just one object:

- **Eager subtree.** The option from `HtmlDocument.Parse`, with its existing attributes and text child.
- **Lazy façade.** An `OptionView` containing a row index and a reference to the compact document. Keeping the view also keeps the source string and both row tables.
- **Detached copy.** A new `HtmlElement` constructed from the façade's tag, the two attributes present on this fixture, and its text. The copy routine is specific to this fixture.

All three paths check the selection, its value `lb`, and its label `pound`. The harness collects once with the result live, calls `GC.KeepAlive`, then returns from that frame and collects twice more. The second sweep measures what releasing the selected option actually freed. The third sweep must reclaim zero objects and zero bytes.

## Results on the demand-driven JIT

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
