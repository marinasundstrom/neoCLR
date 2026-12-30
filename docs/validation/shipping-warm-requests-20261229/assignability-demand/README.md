# Which assignability answers does Shipping request?

The [helper profile](../reflection-helper-demand/README.md) measured 48.04 CPU seconds computing answers for every ordered pair of 3,434 closed type descriptors. Shipping called the resulting service during startup. This follow-up counts the two handles supplied by each managed call and the Boolean the production query actually returned.

## Results

Shipping made **32 calls covering 18 distinct ordered pairs and 18 distinct source rows** through the first quote. All 32 calls returned true. The listener already accounted for every pair. The first page repeated `QuoteViews → QuoteViews`; the first quote repeated `PostgresShippingRates → ShippingRates`.

| Interval | Calls | Distinct pairs | Source rows | Target columns | Positive / negative calls | Cumulative pairs |
|---|---:|---:|---:|---:|---:|---:|
| Launch through listener readiness | 30 | 18 | 18 | 16 | 30 / 0 | 18 |
| Listener through first verified page | 1 | 1 | 1 | 1 | 1 / 0 | 18 |
| Page through first verified quote | 1 | 1 | 1 | 1 | 1 / 0 | 18 |
| Whole trace | 32 | 18 | 18 | 16 | 32 / 0 | 18 |

Six distinct pairs compared identical handles. The other twelve tested different types. The most frequent was `MethodDefaultHttpResultMapper → HttpResultMapper`, checked ten times before the listener. All entries had matching returns, all 18 distinct answers agreed with independent replay of the emitted dispatch instructions, and the complete selected module and report matched the frozen export byte for byte. [Per-pair counts, exact handles, closed type identities and fingerprints](results.json)

**Next experiment:** evaluate individual requested pairs with the authoritative assignment rules and compare answers and CPU with eager preparation. Each observed source had just one queried target. Computing a complete 3,434-column row on first use of each observed source would still evaluate **61,812 pairs**, compared with 32 direct checks or 18 distinct answers if memoized. Those counts describe this single successful workload; they are not latency estimates. Include negative answers, open handles and malformed relationships in qualification, and preserve load-time diagnostic precedence. Measure the cost of retaining the metadata needed to answer a later query.

## Measurement

A diagnostic release build at `7422f0c15` locates the single `neoCLR.Runtime.ReflectionAssignable` entry in the final selection report. During native lowering it emits a trace call on entry and at each successful return of that method, reading the two original argument lanes and the actual result lane. The six generated continuation methods retain their original code. A delegated call therefore reports once, when the public query returns. The first handle is the source whose assignability to the second handle is being tested.

The harness starts a fresh LazyJIT process with the same 26 fingerprinted inputs, optional account routes disabled and a private loopback port. It observes the application's listener log line, verifies the English parcel form, then verifies a PostgreSQL-backed quote of SEK 120.00 for 2.5 kg to Sweden. Intervals end at the listener line or the log offset immediately after the parent verifies the corresponding HTTP response. A query is counted in the interval in which it returns. These boundaries can include background application activity.

The analyzer matches entries and returns by ordered pair, checks that each pair always returned the same answer, and replays each distinct pair against the selected dispatcher's emitted instructions. It resolves closed and open handles using the exact token inventories from this launch. Handle numbers are meaningful only with this linked image. This profile measures demand and makes no startup timing comparison.

## Reproduction

Apply [the diagnostic patch](probe.patch) to `7422f0c15` with `git apply --unidiff-zero` in a disposable checkout, then build the release `neoclr-codegen`. Use the same frozen Shipping command, working directory and local database as the [helper profile](../reflection-helper-demand/README.md#reproduction). From this directory, run:

```sh
python3 ../reflection-helper-demand/measure.py --binary /path/to/probe \
  --command /path/to/command.json --cwd /path/to/shipping --out /path/to/empty-results \
  --manifest ../startup-consolidation/launches.jsonl \
  --reference-hash 9daa180cd0bf5c03971d675581fd868cd5bd0976d0c2ec12fff7a33ada381465
python3 analyze.py /path/to/empty-results
```
