# XML formatter type allowlist

Neo.Web's XML input and output formatters share `XmlMappings.Supports`. Strings,
32-bit integers and booleans take the existing scalar path. The constructor
validates configured types with `XmlSerializer.CanSerialize`. With eight or
more accepted entries it freezes the validated list into a `FrozenSet<TypeInfo>`.
Smaller lists keep the registration-order scan. The default XML configuration
has no DTO entries and incurs no set construction cost.

## Descriptor equality

The scan calls `mapping.Equals(query)`. The default set comparer uses
`EquatableTo<TypeInfo>`, which the sealed `TypeInfo` interface implements.
Runtime nominal descriptors delegate typed equality to runtime handle identity;
their virtual `GetHashCode()` hashes the descriptor's display name. Different
types can collide. FrozenSet checks equality inside the bucket.

[The executable probe](Allowlist.rvn) compares each of 16 DTO registration
tokens with descriptors obtained from 16 runtime instances. Typed and comparer
equality must both agree on all 256 pairs. For each matching pair the probe
checks equal hash codes, a single entry after freezing both descriptors, and a
successful lookup with another runtime descriptor. These checks passed on the
interpreter and JIT. They cover the nominal DTO descriptors used by this
formatter.

## Cost of construction and lookup

Times are microseconds per operation on a macOS ARM64 development machine.
Each lookup cell shows **scan / frozen set**. Freeze measures the additional
one-time cost of constructing the set from the accepted list. Each cell is the
median of three process runs. Within a run, the probe times eight constructions
or 128 identical queries using the same clock, callback and result checks.
The measured section excludes XML reflection validation, the three shared
scalar comparisons, serialization, and process and code-generator startup.

| Engine | Accepted entries | Freeze | First hit | Last hit | Miss |
| --- | ---: | ---: | ---: | ---: | ---: |
| Interpreter | 1 | 4540.5 | 376.8 / 385.4 | 393.1 / 447.1 | 416.9 / 434.1 |
| Interpreter | 4 | 11878.6 | 368.8 / 413.8 | 686.2 / 377.8 | 771.1 / 429.3 |
| Interpreter | 8 | 21726.2 | 373.3 / 396.2 | 1547.9 / 547.6 | 1298.3 / 629.2 |
| Interpreter | 16 | 49455.8 | 368.4 / 416.6 | 2724.8 / 476.2 | 2767.5 / 441.9 |
| JIT | 1 | 123.9 | 10.4 / 18.5 | 9.9 / 17.7 | 11.0 / 16.0 |
| JIT | 4 | 261.5 | 10.2 / 16.2 | 29.3 / 16.8 | 23.6 / 16.1 |
| JIT | 8 | 521.9 | 10.0 / 17.7 | 44.9 / 24.4 | 45.5 / 18.1 |
| JIT | 16 | 1082.6 | 10.7 / 17.7 | 84.3 / 18.4 | 83.9 / 19.4 |

The interpreter allocated one tracked object per scan (the list iterator) and
zero per frozen lookup. Freezing the already-built list allocated 21, 21, 25
and 29 tracked objects at sizes 1, 4, 8 and 16. The JIT measurement uses timing
only. These are membership costs; request throughput depends on the formatter's
hit distribution and serialization work.

Eight entries is a conservative cutoff for repeated lookups. At four entries
there can already be a benefit on misses and late hits. At eight entries, an
all-miss workload recovers the measured freeze cost after about 33 lookups on
the interpreter or 20 on the JIT. A first-entry hit takes
only one comparison at any size, so a workload dominated by that entry may
never recover its build cost.

## Reproduction

Build the following projects with the Raven-main compiler using
`rvnc neoclr --project <project>` and a matching development `NeoClrBundleRoot`.

- [Native.rvnproj](Native.rvnproj) runs the timing and equality probe. Execute
  XmlTypeAllowlist.dll on the JIT with System.Runtime and its native system
  image. Output rows contain the operation, list size, query index (0 first,
  1 last, 2 miss) for lookups, and elapsed 100 ns ticks for the entire loop.
- [Allocations.rvnproj](Allocations.rvnproj) runs the same probe with the
  interpreter's allocation counter. Execute AllowlistAllocations.dll with
  `--execution interpreter --gc mark-sweep --instructions 200000000`. The last
  column counts objects allocated during the loop.
- [Formatter.rvnproj](Formatter.rvnproj) runs the public XML formatter against
  the rebuilt Neo.Web. Load its dependencies and resolve the adjacent retention
  policy for the JIT. This checks empty, small and indexed configurations,
  duplicate registration, scalar handling, rejection of unsupported and
  unregistered types, and independence from mutations to the caller's array.
