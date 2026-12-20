# Repeated name lookups on HTTP headers

An incoming read-only view can have two distinct owners. A public snapshot
owns its field sequence, and the HTTP decoder finishes its fields before
publishing them. These sequences can support a permanent name index. A view
retaining a caller-owned sequence can observe replacement of an entry even
when its count stays the same. Those views and outgoing mutable headers keep
scanning the current fields.

For stable sequences with at least 12 entries, the 16th valid named lookup
builds a FrozenMap from name to first wire position. An integer array links
each position to the next occurrence. Construction visits positions in
reverse, so following links yields values in the original order. Only valid
ASCII field names enter the case-insensitive map. Invalid stored names remain
visible through positional access. Neither the index nor its construction
requires projecting HttpHeader objects from parsed fields.

## Measurements

The [probe](Main.rvn) snapshots 4, 8, 12 and 32 entries. Each four-call round
looks up an early hit and a miss with Contains, a late empty value with
GetSingle, and two interleaved Set-Cookie values with the string indexer.
Each timed batch creates and queries three independent snapshots. It includes
the cost of constructing the snapshots and promoting eligible ones. The
first 15 valid named lookups always scan. Positional reads and invalid queries
do not trigger promotion.

The table reports median elapsed milliseconds per collection over three
processes per engine and implementation on macOS ARM64. Each process runs
the same guest and dependencies. Only System.Web.dll varies. The baseline
was built from `2d0110edd`; the read-only index uses the rebuilt System.Runtime.
Measurements use the guest clock and exclude process and JIT startup.
Short runs are especially sensitive to host scheduling.

| Engine | Fields | Named calls | Scan (ms) | Adaptive (ms) | Scan / adaptive |
| --- | ---: | ---: | ---: | ---: | ---: |
| interpreter | 4 | 256 | 887.78 | 709.62 | 1.25× |
| interpreter | 8 | 256 | 1674.47 | 867.11 | 1.93× |
| interpreter | 12 | 4 | 23.70 | 21.17 | 1.12× |
| interpreter | 12 | 16 | 98.70 | 126.79 | 0.78× |
| interpreter | 12 | 64 | 284.21 | 202.64 | 1.40× |
| interpreter | 12 | 256 | 1026.98 | 507.11 | 2.03× |
| interpreter | 32 | 4 | 36.70 | 39.97 | 0.92× |
| interpreter | 32 | 16 | 129.97 | 270.61 | 0.48× |
| interpreter | 32 | 64 | 473.29 | 345.47 | 1.37× |
| interpreter | 32 | 256 | 2540.67 | 721.23 | 3.52× |
| jit | 4 | 256 | 15.17 | 17.64 | 0.86× |
| jit | 8 | 256 | 25.66 | 28.15 | 0.91× |
| jit | 12 | 4 | 0.62 | 0.68 | 0.91× |
| jit | 12 | 16 | 2.44 | 4.03 | 0.61× |
| jit | 12 | 64 | 10.09 | 6.38 | 1.58× |
| jit | 12 | 256 | 37.90 | 17.54 | 2.16× |
| jit | 32 | 4 | 2.34 | 3.01 | 0.78× |
| jit | 32 | 16 | 8.96 | 16.47 | 0.54× |
| jit | 32 | 64 | 37.07 | 20.16 | 1.84× |
| jit | 32 | 256 | 142.45 | 39.09 | 3.64× |

Both implementations scan at 4 and 8 fields. Timing differences in those rows
include the extra eligibility check and run-to-run variation. For 12 and 32
fields, building at the 16th lookup made runs ending there slower on both
engines. By 64 mixed lookups the measured saving covered construction on both.

The entire interpreter workload allocated 3,648 tracked objects with the
scan and 4,422 with the adaptive index. Peak tracked objects rose from 92
to 126. The gain is lookup time on repeatedly read larger collections.
A collection discarded immediately after promotion pays the construction cost.
An application that mostly tests its first field can also favor a scan. These
are collection measurements; HTTP request throughput was outside the experiment.

## Reproduction and correctness

Compile Native.rvnproj against the matching development bundle. Execute
HeaderNameIndex.dll with the bundle's system image, object root, System.Runtime,
System.Data, System.Networking and System.Web. Use `-- measure` on each engine.
For the interpreter use mark-sweep GC, GC statistics and an instruction budget
of 800,000,000. For the JIT supply the matching JIT host and code generator.
Output columns give field count, four-call rounds and elapsed 100 ns ticks
for the three snapshots. Swap in the baseline System.Web module and repeat.

Both engines pass `-- verify` for repeated values, ordering, case, invalid
names, missing and empty values, snapshot isolation and live retained headers.
The same probe covers empty maps, key collisions, source mutation, structured
keys, iteration and key lookup. Run `-- duplicate` separately to verify the
expected duplicate-key Fault. The JIT reports its existing dynamic-dispatch
retention diagnostic when compiling the probe.

The native header value suite passed 16 tests on the interpreter. All three
allocation tests passed, including a loopback response with enough fields to
build the index. Warmed Contains and GetSingle on parsed fields allocated zero
tracked objects in that test; positional access still projected one header.
