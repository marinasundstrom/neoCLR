# Composing formatters on one UTF-8 destination

The application owns both the length type and the unit policy. For example, a Length of 1,234,567 metres formatted as kilometres with two fraction digits in Swedish yields `1 234,57 km`. The group separator is U+00A0. The number formatter can be replaced without changing Length. Both formatters receive the same caller-owned byte destination.

```raven
let formatter = LengthFormatter(DecimalFormatter(true))
let style = LengthStyle(LengthUnit.Kilometers, 2, Culture.SwedishSweden)
let output = Utf8Destination(System.Array<byte>.Create(64))
if formatter.Write(Length(1234567), style, output) {
    Console.WriteLine(output.Text())
}
```

[Formatting.rvn](Formatting.rvn) implements an exact fixed-point conversion and rounds ties to even. Style construction resolves the number format once. As with .NET’s UTF-8 TryFormat pattern, the caller supplies bounded storage. This experiment passes a shared cursor through external formatters so the application can append a suffix or roll back the committed length on failure. Bytes beyond that length are scratch. Decoding the written prefix into a string is an explicit step. [.NET UTF-8 formatting contract](https://learn.microsoft.com/en-us/dotnet/api/system.iutf8spanformattable.tryformat?view=net-10.0)

[Main.rvn](Main.rvn) checks rounding in both directions, a carry, signed Int32 minimum, optional grouping, culture separators, exact fits and restoration of a pre-existing prefix on short writes. The comparison formatter uses the same algorithm with reusable scratch storage and materializes its numeric result before appending. The text workloads assemble equal byte lengths from ASCII or from a fragment containing a precomposed accent, a combining accent and a joined emoji. Each text case uses direct append, repeated concatenation, or String.Join on a prebuilt array. Every batch checks the result with ordinal equality.

## Reproduce

From the repository root, set `NeoClrBundleRoot` to a matching development bundle and `RVNC` to the stable Raven compiler DLL. Build once, then use the same guest image on both engines.

```sh
probe=docs/experiments/composable-formatters
dotnet "$RVNC" neoclr --project "$probe/FormatProbe.rvnproj"
python3 "$probe/measure.py" --runtime "$NEOCLR" --bundle "$NeoClrBundleRoot" --engine interpreter
python3 "$probe/measure.py" --runtime "$NEOCLR" --bundle "$NeoClrBundleRoot" --engine jit \
    --jit-host "$JIT_HOST" --jit-compiler "$JIT_COMPILER"
```

For native allocation columns on macOS, build the JIT host using its normal compiler command with the additional inputs `-DNEOCLR_GC_PROFILE docs/experiments/composable-formatters/profile.c`. The helper prints the calling thread’s cumulative native GC allocation count and requested payload bytes when the host unloads. An ordinary JIT host can run the same checks and timing workloads.

## Measurement

Apple M1, macOS ARM64, Raven main at `f614afb2f` and neoCLR main at `8c6939d43`. Each process runs the correctness checks and warms up twice. The driver times three batches, excluding process startup and JIT compilation. It subtracts the median for a matching zero-iteration control that performs the same batch validation and I/O. Allocation columns subtract whole-process control counts and divide by the number of measured renders. Times are indicative of this host and batch size. Interpreter counters cover tracked guest objects and exclude host-owned string storage. The JIT byte counter excludes heap headers, padding and host allocations.

| JIT workload | Guest allocations per render | Requested payload bytes per render |
| --- | ---: | ---: |
| Length, shared destination | 0 | 0 |
| Length, materialized numeric text | 1 | 17 |
| Append 64 fragments directly | 0 | 0 |
| Concatenate 64 fragments, then append | 64 | 33,792 |
| Join 64 fragments, then append | 1 | 1,032 |

The final text is 1,024 UTF-8 bytes for either 64-fragment input. Repeated concatenation creates successively longer prefixes whose text totals 33,280 bytes. String.Join computes the final size first. A caller that already has the fragments and needs a string can use that existing path. A formatter with a reusable destination can avoid materializing even the final string.

The byte-at-a-time Raven append loop also does indexing and bounds work for every byte. The JIT timings for the 64-fragment ASCII workload show that eliminating allocations alone does not ensure the fastest copy. The next comparison worth making is a checked bulk copy from a borrowed UTF-8 span into caller-owned storage. This experiment provides evidence for that targeted change. A string representation redesign would need evidence from other operations such as indexing, slicing and long-lived storage.

[Measurements for every workload on both engines](measurements.csv)
