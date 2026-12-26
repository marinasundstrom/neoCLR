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

[Main.rvn](Main.rvn) checks rounding in both directions, a carry, signed Int32 minimum, optional grouping, culture separators, exact fits and restoration of a pre-existing prefix on short writes. The comparison formatter uses the same algorithm with reusable scratch storage and materializes its numeric result before appending. The text workloads assemble equal byte lengths from ASCII or from a fragment containing a precomposed accent, a combining accent and a joined emoji. The bulk-copy comparison uses the original byte loop, a checked bulk append, and String.Join on a prebuilt array followed by one bulk append. Every batch checks the result with ordinal equality.

## Reproduce

From the repository root, set `NeoClrBundleRoot` to a matching development bundle and `RVNC` to the stable Raven compiler DLL. Rebuild the interpreter, code generator and native host with the private copy binding from this checkout. Build the guest once, then use the same image on both engines.

```sh
probe=docs/experiments/composable-formatters
dotnet "$RVNC" neoclr --project "$probe/FormatProbe.rvnproj"
python3 "$probe/measure.py" --runtime "$NEOCLR" --bundle "$NeoClrBundleRoot" --engine interpreter
python3 "$probe/measure.py" --runtime "$NEOCLR" --bundle "$NeoClrBundleRoot" --engine jit \
    --jit-host "$JIT_HOST" --jit-compiler "$JIT_COMPILER"
```

For native allocation columns on macOS, build the JIT host using its normal compiler command with the additional inputs `-DNEOCLR_GC_PROFILE docs/experiments/composable-formatters/profile.c`. The helper prints the calling thread’s cumulative native GC allocation count and requested payload bytes when the host unloads. An ordinary JIT host can run the same checks and timing workloads.

## Original formatter experiment

Apple M1, macOS ARM64, Raven main at `f614afb2f` and neoCLR main at `8c6939d43`. Each process runs the correctness checks and warms up twice. The original driver timed three batches, excluding process startup and JIT compilation. It subtracted the median for a matching zero-iteration control that performs the same batch validation and I/O. Allocation columns subtract whole-process control counts and divide by the number of measured renders. Times are indicative of this host and batch size. Interpreter counters cover tracked guest objects and exclude host-owned string storage. The JIT byte counter excludes heap headers, padding and host allocations.

| JIT workload | Guest allocations per render | Requested payload bytes per render |
| --- | ---: | ---: |
| Length, shared destination | 0 | 0 |
| Length, materialized numeric text | 1 | 17 |
| Append 64 fragments directly | 0 | 0 |
| Concatenate 64 fragments, then append | 64 | 33,792 |
| Join 64 fragments, then append | 1 | 1,032 |

The final text is 1,024 UTF-8 bytes for either 64-fragment input. Repeated concatenation creates successively longer prefixes whose text totals 33,280 bytes. String.Join computes the final size first. A caller that already has the fragments and needs a string can use that existing path. A formatter with a reusable destination can avoid materializing even the final string.

The byte-at-a-time Raven append loop also does indexing and bounds work for every byte. The JIT timings for the 64-fragment ASCII workload show that eliminating allocations alone does not ensure the fastest copy. This observation motivated the bulk-copy comparison below. A string representation redesign would need evidence from other operations such as indexing, slicing and long-lived storage.

[Original measurements and workloads at 51923a0a3](measurements.csv)

## Checked bulk UTF-8 copy

The prototype specializes the source to a complete string and the destination to a managed byte array plus its current offset. A successful append advances the cursor by the UTF-8 byte length. An invalid offset or insufficient capacity leaves the cursor and every byte untouched. An empty string fits at the end of the buffer. This is a private experiment in the guest and its matching development runtime.

The JIT uses the existing checked byte-view copy kernel. The interpreter stores each managed byte as a Value and writes the range under one slot lock, updating assignment tracking for precisely those elements. Both paths accept the string’s existing bytes, including combining sequences and emoji.

The comparison uses identical 16-byte fragments, a preallocated destination, and an ordinal check of the committed output. The join case pays for producing one string and copying it to the same destination. The input array is built before timing. Each render produces 128 or 1,024 bytes. After two warmup renders, the driver reports the median of three eight-render batches. The guest acknowledges each batch before a separate command verifies its output. Timing includes one command round trip per batch. Only allocation counts use a zero-iteration control. Use `--suite all` to include numeric formatting and concatenation workloads.

For additional interpreter allocator measurements on macOS, compile the process-local counter and pass it to the driver:

```sh
clang -O2 -dynamiclib "$probe/profile-allocator.c" -o /tmp/format-probe-allocator.dylib
python3 "$probe/measure.py" --runtime "$NEOCLR" --bundle "$NeoClrBundleRoot" --engine interpreter \
    --allocator-probe /tmp/format-probe-allocator.dylib
```

The counter records successful malloc, calloc and realloc requests in separate untimed processes. These figures include interpreter execution and bookkeeping. They measure requested sizes, including the full size of each reallocation. The guest object and native GC columns retain their original definitions.

Median milliseconds per 1,024-byte render on the Apple M1:

| Engine | Input | Bytewise | Bulk | Join and bulk copy |
| --- | --- | ---: | ---: | ---: |
| interpreter | ASCII | 77.561 | 5.520 | 4.239 |
| interpreter | UNICODE | 40.707 | 20.787 | 5.293 |
| jit | ASCII | 4.075 | 0.613 | 0.241 |
| jit | UNICODE | 3.638 | 0.415 | 0.431 |

Both append paths used zero additional guest allocations per render on the JIT. Join used one, requesting 1,032 bytes. The interpreter reported zero additional tracked objects for all three paths. Its measured host allocator traffic for the ASCII workload fell from about 73.1 MB per render with bytewise writes to 6.8 MB with bulk writes. Join requested about 1.9 MB. These totals include VM overhead.

Use bulk append for incremental formatting. String.Join remains competitive when all fragments already exist. These results support proceeding with the shared UTF-8 destination in the formatting API. [All 24 measurements](bulk-measurements.csv)

## Public writer qualification

The [public API fixture](public/Main.rvn) compiles against development System.Runtime and includes the [sample's Length formatter](../../../samples/formatting/Length.rvn). It checks exact capacity, empty appends, multibyte writes, two cultures, and restoration of a nonempty prefix after failure in either the numeric text or its suffix. An outer formatter also recovers from a nested failure and commits a shorter representation. The separate `invalid-ascii` invocation faults on 128 on both engines, even with zero capacity.

Build `public/PublicWriter.rvnproj` and add `--suite writer` to the measurement commands above. On the Apple M1, direct writes of `Aé` and the same writes through the generic formatter both used zero tracked interpreter objects and zero JIT guest allocations per render. The full Length case converts metres to decimal kilometres, formats with F2 and appends the suffix. It used one tracked interpreter object and two JIT allocations requesting 32 payload bytes per render.

Formatter objects, culture, writer and storage are created before measurement. Interpreter allocator traffic includes VM bookkeeping, decimal arithmetic and formatting. The complete Length case requested approximately 187 MB of cumulative host allocations per render on this build. This measures allocation traffic, not retained memory. [All six measurements](public/measurements.csv)

## Direct decimal output and the cost of metre conversion

On the Apple M1, the baseline at `766d6c9f0` reproduced 186.51 MB of cumulative interpreter host allocator requests per Length render. Isolating general decimal division of 2,400 by 1,000 accounted for 161.92 MB, about 87%. Formatting a precomputed decimal 2.4 as Swedish F2 accounted for 24.51 MB in a separate workload. The full sample includes the nested calls and the unit suffix. The scenarios measure stages independently and their totals are approximate.

Decimal division uses base-ten long division on seven-limb value structs, with repeated comparisons, subtractions and scaling. These guest value operations consume interpreter bookkeeping and host storage. The divide-only case recorded zero guest heap objects. The allocator probe measures the entire interpreter process and does not attribute bytes to individual host functions.

The sample now constructs decimal kilometres directly from the signed metre coefficient and a scale of up to three. Removing trailing zeros preserves the previous representation, including for zero and both Int32 extremes. The framework formatter sizes the rounded output once and emits digits from base-10⁹ limbs into the checked destination window. Decimal.ToString and explicit-currency formatting use the same emission code with their own exact-size buffer.

| Full Length render | Before | After |
| --- | ---: | ---: |
| Interpreter host bytes requested | 186,511,080 | 4,077,212 |
| Interpreter tracked guest objects | 1 | 0 |
| Interpreter median milliseconds | 81.46 | 10.68 |
| JIT guest allocations / payload bytes | 2 / 32 | 0 / 0 |
| JIT median milliseconds | 2.63 | 0.18 |

Use `--suite decimal` with the public writer fixture and the same measurement commands above. Both revisions use eight renders per batch and three warmed batches. The before run uses the baseline runtime and its original Length source. The divide-only workload continues to exercise general division in both revisions. Timing is sensitive to host load. [All before/after measurements](public/decimal-measurements.csv).

Run the guest with `verify-decimals` for direct writer, string, culture, capacity and conversion checks. The `invalid-decimal-format` invocation must fault before an empty destination can mask an invalid format. The existing DecimalTests and CurrencyTests also passed on both engines.

## Grouped Single and Double

The same compiled guest formatted -1234567.5 with N2 before and after the grouped renderer change. On macOS ARM64, each run warmed the formatter, checked the exact localized text, and measured three batches of 32 renders against an empty-loop control. The baseline was `f7d71e3e2`. Build `grouped/GroupedFloat.rvnproj` and use `measure.py --suite grouped` with the engine and allocation probes described above.

| Value and culture | JIT allocations per render | JIT payload bytes per render | Interpreter host bytes requested per render |
| --- | ---: | ---: | ---: |
| Single, fr-CH | 3 → 1 | 77 → 25 | 4,992,472 → 877,386 |
| Double, hi-IN | 3 → 1 | 69 → 21 | 5,115,161 → 875,945 |

The remaining JIT allocation holds the result string. Interpreter tracked guest objects fell from one to zero in both cases. Interpreter string storage sits outside that counter. The separate host counter includes string storage and VM bookkeeping and measures cumulative allocation requests. [Allocation results](grouped/allocations.csv)

## Duration formatting

The guest formats -937841200000 ticks as Swedish g and checks the exact text `-1:2:03:04,12`. On macOS ARM64 each measurement used three warmed batches of 32 renders with an empty-loop control. For the string case both revisions call Duration.ToString. The bounded baseline at `b852ec6c0` appends that string with FormatWriter.TryWrite. The updated guest uses writer.TryFormat with a reused DurationFormatter and caller-owned storage.

| Path | JIT allocations per render | Interpreter tracked objects per render | Interpreter host bytes requested per render |
| --- | ---: | ---: | ---: |
| Return a string | 16 → 3 | 5 → 2 | 6,257,141 → 2,564,423 |
| Append to an existing writer | 16 → 0 | 5 → 0 | 6,356,995 → 1,833,244 |

Build `duration/DurationProbe.rvnproj` and pass `--suite duration` to the measurement commands above. To reproduce the baseline guest against the earlier library, omit the formatter construction and replace the two writer.TryFormat calls with writer.TryWrite of the formatted string. Host requests include VM bookkeeping and measure cumulative traffic. [Full allocation results](duration/allocations.csv)

## Numeric writer measurements

Build `numeric/NumericProbe.rvnproj` against the matching development bundle and run `measure.py --suite numeric` with the interpreter or JIT options above. The probe formats −1,234,567 with Hindi (India) N2, checks the UTF-8 output, and compares standalone ToString, copying that string into a writer, and direct formatting. Both composed cases construct one writer per render around an existing byte array.

In the macOS ARM64 development run (three batches of 32 renders), standalone integer formatting allocated 1 tracked object per render on the interpreter and 2 on the JIT. Copying into a writer measured 2 and 3.03 respectively. Writing directly measured 1 and 1.03. JIT tracked payload fell from 90.66 to 40.66 bytes per composed render. These counters cover allocations reported by each engine. Subtracting a zero-iteration run also leaves small harness effects.

The same probe formats −1,234,567.5 as Double. On the JIT the standalone string measured 1 tracked object and 21 payload bytes per render. Copying that string into a writer measured 2.03 objects and 61.66 bytes; direct formatting measured 1.03 objects and 40.66 bytes. Both composed paths recorded 1 interpreter-tracked object. A separate interpreter malloc pass measured approximately 1.43 MB requested per render for copying and 1.35 MB for direct formatting, including interpreter execution overhead. Requested bytes measure allocation traffic, not retained memory.

## Composite formatting

The composite probe formats a preboxed integer and Double with Hindi (India)
punctuation and a joined emoji between them. The aligned template pads the
integer on the left and the emoji on the right. Build
`composite/CompositeProbe.rvnproj` and run `measure.py --suite composite`.
On macOS ARM64, both engines checked the exact text over three warmed batches of
32 renders. Each allocation count subtracts a zero-iteration control. The baseline
was `844495135`.

| Per render, before → after | Plain fields | Aligned fields |
| --- | ---: | ---: |
| JIT guest allocations | 63 → 32 | 74 → 32 |
| JIT guest payload bytes | 947 → 549 | 1,181 → 554 |
| Interpreter tracked guest objects | 7 → 4 | 8 → 4 |
| Interpreter host bytes requested | 12,610,296 → 12,766,172 | 15,267,950 → 15,048,377 |

The host counter includes VM bookkeeping and string storage. The plain case
requested about 1.2% more host bytes even though both guest counters fell.
These measurements describe allocation traffic for the two templates.

## Raven string interpolation

Build `interpolation/InterpolationProbe.rvnproj` with the matching development
compiler and run `measure.py --suite interpolation`. The two plain cases produce
`[👩‍💻/é/7/👩‍💻/é]` with either the former concatenation chain or eager writer
interpolation. The other two cases produce `[👩‍💻  /  007]` with String.Format or
aligned, formatted interpolation. Each run checks the exact text. Measurements
use three warmed batches of 32 renders and subtract a zero-iteration control.

| Allocations per render | Concat chain | Plain interpolation | String.Format | Formatted interpolation |
| --- | ---: | ---: | ---: | ---: |
| JIT guest objects | 22 | 15 | 83 | 84 |
| JIT guest payload bytes | 430 | 322 | 1,065 | 1,049 |
| Interpreter tracked guest objects | 2 | 4 | 7 | 7 |
| Interpreter host allocation traffic (MB) | 0.85 | 2.67 | 14.61 | 10.27 |

In these macOS ARM64 workloads, the writer saves JIT allocations on the plain
string and reduces interpreter host allocation traffic on the formatted string.
For the short plain string, interpreter host traffic increases. Host traffic
includes VM bookkeeping and string storage. The JIT figures count managed guest
allocations. The probe measures allocation, and elapsed time depends on host load.

### Interpreter direct-call allocation follow-up

A plain append enters `InterpolationWriter.AppendText`, then
`FormatWriter.TryWrite` and the checked UTF-8 copy. Resolving a direct call
instantiated the method signature and body, and validating its type operands
copied the body again. Repeating those steps for every fragment charged host
allocations even when the writer's initial 64-byte buffer fit the whole result.

The interpreter now shares a resolved method body across frames after its
first successful operand check. The cache uses the complete function reference,
including its owner, generic arguments and definition identity. It lives with
one execution and retains up to 1,024 targets and 65,536 body instructions.
Each call still checks caller access and the actual receiver. The compiler,
formatter and JIT use the same paths as before.

The same compiled guest and bundle produced these warmed macOS ARM64 measurements.
Host bytes count allocation traffic across a render, including reclaimed storage.

| Per render | Concat chain before | Concat chain after | Plain interpolation before | Plain interpolation after |
| --- | ---: | ---: | ---: | ---: |
| Interpreter host allocation calls | 4,455 | 2,043 | 11,891 | 4,718 |
| Interpreter host bytes requested | 848,722 | 349,244 | 2,673,859 | 922,788 |
| Interpreter tracked guest objects | 2 | 2 | 4 | 4 |
| JIT guest objects | 22 | 22 | 15 | 15 |
| JIT guest payload bytes | 430 | 430 | 322 | 322 |

Reusing method metadata removed 65.5% of plain interpolation's host allocation
traffic. This short writer path still allocates its writer and buffer and executes
more helper calls than the concat chain. The composite fixture separately checks
that each hole evaluates and displays before the next, including different plain
and formatted displays on the same object.

### Profiling the remaining plain-hole gap

On macOS ARM64 at `33c93e30d`, the warmed byte counter reported 573,544 more
host bytes per plain writer render than per concat render. In a separate pass,
a malloc/calloc/realloc interposer sampled one allocation request in 13 and
captured its native stack. Recording began after the guest's ready signal and
ended after a batch of 128 renders. The following figures are estimated
**inclusive** bytes per render for plain interpolation minus concatenation.
A single allocation can appear under more than one function.

| Stack contained | Additional host bytes per render, approximately |
| --- | ---: |
| `vm::record_fields`, including type substitution and validation | 121,000 |
| `vm::resolve`, including constructor resolution | 100,000 |
| `Slot::cell`, for frame and managed storage | 87,000 |
| `EvaluationStack::push` | 55,000 |

Updating a writer's byte count could rebuild every field of its type just to
obtain the storage type of one field. The interpreter now shares successful
field layouts for non-generic nominal types within an execution. Generic and
structural owners keep their original field signatures, including tuple labels.
The cache retains up
to 1,024 types and 4,096 fields in total. Constructors, stores and field-address
instructions can reuse a layout. Access, initialization and readonly checks still
use the caller and receiver at the instruction.

With the same guest image, bundle and three warmed batches of 32 renders, the
separate allocation counter measured the following per render.

| Measure | Concat before | Concat after | Plain interpolation before | Plain interpolation after |
| --- | ---: | ---: | ---: | ---: |
| Interpreter host bytes requested | 349,244 | 349,244 | 922,788 | 871,018 |
| Interpreter host allocation calls | 2,043 | 2,043 | 4,718 | 4,401 |
| Interpreter tracked guest objects | 2 | 2 | 4 | 4 |
| JIT guest objects | 22 | 22 | 15 | 15 |
| JIT guest payload bytes | 430 | 430 | 322 | 322 |

The interpreter's host-byte gap fell from 573,544 to 521,774 bytes per render
(9.0%). Repeating the stack sample put the contribution through
`record_fields` at about 71,000 bytes per render. Method resolution and frame
storage still contribute to the remaining difference. The display-order fixture
passed on both engines, including a value with distinct ordinary and formatted displays.

### Constructor resolution in plain interpolation

At `4112b0738`, the allocation stack sample attributed about **73,900 host bytes
per plain render** to `resolve_constructor`, versus **14,600** for concatenation.
The difference of about 59,200 bytes was 11% of the 521,774-byte gap. These
inclusive estimates cover the constructor resolver and the work it calls.
They exclude the separate lookup performed when checking whether a declaring
type needs initialization. The counter measures all allocations in a separate run.

The interpreter now reuses a successfully resolved constructor for a non-generic
nominal owner or runtime String. The key includes the overload signature and
definition identity. Each construction still checks access, initializes the
declaring type when required, creates a receiver and executes the body. Constructor
chaining checks the already resolved method against the constructor contract.
Direct calls and constructors share one execution's retention limits of 1,024
targets and 65,536 body instructions. Generic construction still resolves its
substituted signature, preserving descriptive tuple labels.

| Per warmed render | Plain before | Plain after | Concat before | Concat after |
| --- | ---: | ---: | ---: | ---: |
| Interpreter host bytes requested | 871,018 | 809,808 | 349,244 | 349,244 |
| Interpreter host allocation calls | 4,401 | 4,243 | 2,043 | 2,043 |
| Interpreter tracked guest objects | 4 | 4 | 2 | 2 |
| JIT guest objects | 15 | 15 | 22 | 22 |
| JIT guest payload bytes | 322 | 322 | 430 | 430 |

The warmed counter measured 61,210 fewer host bytes per plain render, reducing
the interpreter gap by 11.7%. In the repeated stack sample, allocations under
the constructor resolver fell to about 40,200 bytes per plain render, versus
16,100 for concatenation. Stack sampling and total allocation counting are
independent measurements. Both engines passed the interpolation display-order
fixture using the same compiled guest and runtime bundle.

### Method names in interpreter dispatch

At `b7529dd8f`, the interpreter cloned the executing method's name before every
instruction. A writer runs several instructions for each append. The frame
already retains the method while the instruction executes, so the interpreter
can copy its name when it reports a fault or prepares a host call that can
outlive the instruction. Faults retain the same method and instruction offset.

The same interpolation guest and bundle produced these per-render counts in
three warmed batches of 32 renders with a zero-iteration control.

| Render | Host allocation calls before | After | Host bytes before | After | JIT guest objects | JIT guest payload bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| concat | 2,043 | 1,885 | 349,244 | 337,710 | 22 | 430 |
| plain | 4,243 | 3,680 | 809,808 | 730,181 | 15 | 322 |
| composite | 19,805 | 15,619 | 3,562,096 | 2,977,469 | 83 | 1,065 |
| formatted | 13,713 | 11,060 | 2,623,697 | 2,226,172 | 84 | 1,049 |

Plain interpolation requested 79,627 fewer host bytes per render (9.8%).
Concatenation saved 11,534 bytes, narrowing the gap from 460,564 to 392,471
bytes. Guest allocation counts on both engines matched the previous run.

### Argument and local storage in plain interpolation

At `553a657f7` each managed call allocated a typed cell for every argument and
local, even when its caller had just returned from an identical append. To
separate the costs, a macOS ARM64 malloc/calloc/realloc interposer sampled one
allocation request in 13 during 128 renders. The stacks immediately above
`Slot::cell` distinguish the argument-value iterator from the declared-local
type iterator in frame creation. A matching zero-render command removes the
estimated command-processing traffic. These numbers cover the cell allocations
themselves, excluding argument vectors, type clones and constructor receiver
installation.

| Estimated host bytes per render | Argument cells | Local cells |
| --- | ---: | ---: |
| Plain interpolation | 52,100 | 53,400 |
| Concat chain | 24,700 | 4,300 |

On successful return the interpreter can retain up to 64 cleared cells per
execution. Reuse requires exclusive ownership, including the absence of weak
observers. Clearing a cell releases its value, type, write history and array
accounting state before storage is retained. A new frame sets the declared
type, initial value and its own array-usage tracker. Parked frames still own
their live slots.

The independent allocation counter used the same compiled guest, three warmed
batches of 32 renders and a zero-iteration control.

| Render | Host allocation calls before | After | Host bytes before | After | Interpreter guest objects | JIT guest objects | JIT guest bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| concat | 1,885 | 1,807 | 337,710 | 306,198 | 2 | 22 | 430 |
| plain | 3,680 | 3,394 | 730,181 | 614,637 | 4 | 15 | 322 |
| composite | 15,619 | 14,175 | 2,977,469 | 2,394,096 | 7 | 83 | 1,065 |
| formatted | 11,060 | 10,022 | 2,226,172 | 1,806,820 | 7 | 84 | 1,049 |

Reusing cells saved 115,544 host bytes per plain render (15.8%).
The remaining host-byte gap against concatenation was 308,439 bytes.

### Evaluation-stack growth in plain interpolation

At `149e4f891`, returning a frame released its evaluation-stack buffer. The
next append had to allocate storage again on its first operand push. To isolate
this cost, the macOS ARM64 allocation probe sampled one request in 13 during
128 warmed renders, selected stacks containing `EvaluationStack::push`, and
subtracted a matching zero-render command. The estimated growth traffic was
87,731 host bytes per plain render and 34,106 for concatenation. The 53,625-byte
difference accounts for about 17% of the measured 308,439-byte gap. The excess
was concentrated in 2,112-byte requests, enough for four `Value` operands
on this build.

The interpreter now returns an empty buffer to its execution when a frame
returns successfully. A newly admitted frame can take that buffer on entry.
Each execution keeps at most eight buffers with capacity for at most four
operands each. Larger buffers drop on return. A running or suspended frame
owns its operands and capacity until it returns, and the evaluation-stack limit
still applies to its live operand count.

The before-and-after counter runs used the same compiled guest, three warmed
batches of 32 renders and a zero-iteration control.

| Render | Host allocation calls before | After | Host bytes before | After | Interpreter guest objects | JIT guest objects | JIT guest bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| concat | 1,807 | 1,791 | 306,198 | 272,406 | 2 | 22 | 430 |
| plain | 3,394 | 3,352 | 614,637 | 525,933 | 4 | 15 | 322 |
| composite | 14,175 | 13,906 | 2,394,096 | 1,825,968 | 7 | 83 | 1,065 |
| formatted | 10,022 | 9,844 | 1,806,820 | 1,430,884 | 7 | 84 | 1,049 |

Reusing evaluation-stack buffers saved 88,704 host bytes per plain render (14.4%).
The remaining host-byte gap against concatenation was 253,527 bytes.
The counter found 42 fewer allocation requests for plain interpolation and
16 fewer for concatenation. Their difference accounts for 54,912 bytes, or
17.8% of the previous gap. A repeat stack sample estimated less than 1 KB of
growth per render for either case. JIT guest allocations matched the baseline.

### Call argument vectors in plain interpolation

On the interpreter at `c2a8b95de`, sampled allocation stacks attributed
81,515 host bytes per plain render and 33,355 per concatenation to collecting
call operands and converting them to parameter storage types. The difference
was about 19% of the 253,527-byte gap. These estimates include conversions
inside the argument collector. Building the parameter type vectors separately
accounted for an estimated 21,145 and 9,388 bytes respectively. The profile
sampled one allocation request in 13 over 128 renders and subtracted a
zero-iteration control.

Ordinary direct managed calls now convert the operand suffix in declaration
order and drain it into the callee’s typed slots. Earlier operands stay on the
caller’s stack, including while a nested expression evaluates another call.
Host calls can retain owned arguments across suspension. Constructor chaining
also keeps its existing owned-argument path. Parameter type vectors remain a
separate allocation.

The same compiled guest ran in three warmed batches of 32 renders with a
zero-iteration control. Counts below are per render.

| Render | Interpreter host requests before → after | Interpreter host bytes before → after | Interpreter guest objects | JIT guest objects | JIT guest bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| concat | 1,791 → 1,792 | 272,406 → 255,774 | 2 | 22 | 430 |
| plain | 3,352 → 3,358 | 525,933 → 490,669 | 4 | 15 | 322 |
| composite | 13,906 → 13,922 | 1,825,968 → 1,585,544 | 7 | 83 | 1,065 |
| formatted | 9,844 → 9,859 | 1,430,884 → 1,271,548 | 7 | 84 | 1,049 |

Plain interpolation saved 35,264 host bytes per render. Its gap against
concatenation fell from 253,527 to 234,895 bytes (7.3%). Guest
allocations held steady on both engines. Both passed the fixture that checks
plain display dispatch and the order of hole evaluation and formatting.
