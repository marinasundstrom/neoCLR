# What an empty managed entry verifies and links

The application returns zero. Each fresh process loads its Raven assembly, the native System.Runtime dependency and the System seed with the same host bindings. The original-scope linker checks the combined program. The native backend then prepares its own execution projection. The measurements below end when that projection and its report are returned, before either JIT compiles the entry. They exclude input I/O and metadata decoding, which the [framework receipt experiment](../framework-receipt/README.md) measured separately.

## Where the time goes

Across four fresh-process trials per engine, median preparation consumed **1.402 s of process CPU on eager JIT and 1.423 s on lazy JIT**. Both requested exactly 3,923,414,834 Rust allocation bytes in 12,069,415 calls. Median elapsed time was 1.472 s and 1.457 s respectively. The observed preparation CPU ranges were 1.322–1.600 s eager and 1.380–1.463 s lazy.

| Within preparation | Eager CPU | Lazy CPU | Requested allocation |
|---|---:|---:|---:|
| Original-scope link, including combined metadata validation | 779 ms | 805 ms | 2,332 MiB |
| Typed verification, including disposal of the original program and verification report | 285 ms | 270 ms | 719 MiB |
| Specialization in the later native projection | 27 ms | 30 ms | 71 MiB |

Original-scope linking and verification account for about three quarters of CPU. Inside the link, validating combined metadata took 444–478 ms, and checking the framework dependency’s uses against the combined program, including dropping its normalized copy, took 180–182 ms. Inside typed verification, the framework body batch took 239–250 ms and requested 658 MiB. The corresponding application batch took 1.6–1.7 ms. The compiled empty application supplies 26 verifiable bodies even though its authored entry only returns zero.

## Which results can travel with the framework?

| Framework work | Reuse boundary |
|---|---|
| Source identities, slot counts, sequence point bounds, branch targets and legality of instruction prefixes | These facts can be computed from an immutable input module and the verifier rules. Identify rows by original module, revision and definition row. Bind any persisted result to exact contents and the validator/format version. |
| Inventory of symbolic type uses, call sites and constructor operands | Store the caller, operand and instruction position in source order. The same inventory can feed access checks, reference validation and rebinding. Preserve generic context, repeated use sites and diagnostics. |
| Resolved calls, visibility, referenced-assembly permissions, inheritance and interface relationships | Depend on the supplied modules, declarations, host root and contracts. A reusable answer would require a dependency record plus checks for additions that introduce ambiguity. Source-only facts suffice to locate what needs checking. |
| Typed stack and definite-initialization results | Framework bodies can consult resolved callees, substituted parameters, field shapes and the set of constructors used by the combined program. An application can introduce a construction use and trigger an additional initialization analysis. Reusing an entire body verdict requires establishing these dependencies first. |
| Joined row numbers, reachability, reflection roots, host bindings and selected bodies | Belong to the current application and load set. Translate stable source identities into current indices during linking. |

The four-app audit compared declaration identity, name, owner, parameters, instance flag, maximum stack and reachable instruction count for every verified framework body. All 3,649 summaries matched in order for empty entry, Hello World, collections and reflection. The reflection application moved **all 3,649 linked function indices**. The aggregate summaries omit intermediate stack states and resolution dependencies. Matching summaries therefore establish reproducibility for these inputs, not authority to skip a later check.

**Recommended next experiment.** Introduce a read-only traversal for type operands in access checking and reference-use validation. Both paths currently call `Function::map_types`, which clones the function and rewrites its operands; these callers discard the returned function. A shared visitor could consume unchanged operands and preserve all current context-dependent checks. Preserve signature materialization errors, type-token distinctions, operand order and error locations. Time the two phases directly and compare allocated bytes and diagnostics before considering a persistent artifact. The phase totals include reference resolution and other work, so they are not estimates of the savings. [Access checks](../../../../src/access.rs) · [Reference-use validation](../../../../src/references.rs) · [Type mapping](../../../../src/metadata.rs) · [Constructor and typed-flow analysis](../../../../src/verifier.rs)

A separate name-collision fixture kept the framework fixed and changed only a type declared by the application. Both engines ran the distinct-name case and rejected the same-arity duplicate framework name before entry. The combined namespace must still be checked even when an unchanged framework was valid for a previous application.

## Measurement

A release build at `f5ae0120e` supplied the control. A second release build used the diagnostic patch. After a warm-up of each engine and build, the driver ran four serial fresh-process rounds per combination with reversed engine and build order. Each process had to exit zero with empty stdout. The independent cross-application audit ran after timing.

The probe samples process CPU, monotonic elapsed time, Rust allocation calls and requested bytes at phase boundaries. It counts a reallocation as one call and charges its new size. Cumulative requested bytes measure allocation traffic. They can exceed peak live memory many times over. There are no per-instruction clocks. Contiguous application and framework body batches have separate counters. The uninstrumented process controls quantify the effect of the counting allocator on total CPU, which also includes loading, compilation, execution and teardown.

Each breakdown has its own parent. Its rows partition that parent; rows from different levels should not be added. Remainders include index construction, drops, phase bookkeeping and work outside the last child boundary. The original typed-verification parent includes dropping the verified program and its report. The outermost native remainder includes disposal of temporary native-linking data. The raw output retains every elapsed and allocation sample for each engine. [Individual trials, input and binary fingerprints](results.json)

Median whole-process CPU with the probe versus the control was 1.506 versus 1.542 s eager and 1.528 versus 1.584 s lazy. The direction varied between paired trials. These controls describe run variability and cannot establish a speedup from diagnostic code.

### Native preparation, including original-scope checks

| Phase | Eager CPU (ms) | Lazy CPU (ms) | Rust allocation calls (eager / lazy) | Requested MiB (eager / lazy) |
|---|---:|---:|---:|---:|
| original link | 778.80 | 804.84 | 6,492,151 / 6,492,151 | 2332.48 / 2332.48 |
| verify and drop original | 284.63 | 269.87 | 3,638,612 / 3,638,612 | 719.12 / 719.12 |
| reflection and projections | 56.16 | 52.73 | 250,841 / 250,841 | 104.47 / 104.47 |
| select | 43.35 | 43.34 | 295,065 / 295,065 | 86.03 / 86.03 |
| normalize source | 39.84 | 39.91 | 325,020 / 325,020 | 121.70 / 121.70 |
| normalize joined | 39.76 | 40.75 | 306,752 / 306,752 | 120.98 / 120.98 |
| clone and join | 38.27 | 33.66 | 281,513 / 281,513 | 123.27 / 123.27 |
| remainder | 31.86 | 37.45 | 0 / 0 | 0.00 / 0.00 |
| specialization | 26.87 | 30.32 | 176,927 / 176,927 | 71.09 / 71.09 |
| dynamic access | 26.19 | 23.11 | 138,203 / 138,203 | 27.54 / 27.54 |
| relocate | 24.05 | 23.33 | 15,576 / 15,576 | 1.81 / 1.81 |
| bindings and report | 12.78 | 13.93 | 138,971 / 138,971 | 32.78 / 32.78 |
| source checks | 0.88 | 1.03 | 9,784 / 9,784 | 0.39 / 0.39 |
| host roots | 0.02 | 0.03 | 0 / 0 | 0.00 / 0.00 |

### Original-scope link

| Phase | Eager CPU (ms) | Lazy CPU (ms) | Rust allocation calls (eager / lazy) | Requested MiB (eager / lazy) |
|---|---:|---:|---:|---:|
| validate linked | 443.63 | 478.17 | 4,047,458 / 4,047,458 | 1434.27 / 1434.27 |
| uses dependency | 179.62 | 182.35 | 1,291,816 / 1,291,816 | 468.12 / 468.12 |
| bind members | 41.32 | 43.16 | 332,120 / 332,120 | 114.08 / 114.08 |
| normalize dependency | 39.50 | 33.33 | 304,435 / 304,435 | 120.24 / 120.24 |
| normalize combined | 36.96 | 37.10 | 325,025 / 325,025 | 121.70 / 121.70 |
| merge and ids | 18.15 | 19.92 | 140,303 / 140,303 | 66.12 / 66.12 |
| local services | 6.32 | 5.77 | 13,485 / 13,485 | 0.70 / 0.70 |
| remainder | 5.54 | 5.28 | 1 / 1 | 0.00 / 0.00 |
| uses application | 3.89 | 3.40 | 19,333 / 19,333 | 3.65 / 3.65 |
| uses seed | 2.95 | 2.70 | 13,661 / 13,661 | 2.14 / 2.14 |
| normalize application | 0.47 | 0.44 | 3,410 / 3,410 | 1.10 / 1.10 |
| normalize seed | 0.31 | 0.28 | 1,095 / 1,095 | 0.36 / 0.36 |
| primitive refs | 0.01 | 0.01 | 0 / 0 | 0.00 / 0.00 |
| source lists | 0.01 | 0.01 | 9 / 9 | 0.00 / 0.00 |

### Combined metadata validation

| Phase | Eager CPU (ms) | Lazy CPU (ms) | Rust allocation calls (eager / lazy) | Requested MiB (eager / lazy) |
|---|---:|---:|---:|---:|
| function validation | 158.39 | 170.99 | 1,857,794 / 1,857,794 | 712.52 / 712.52 |
| access inheritance variance | 156.37 | 165.13 | 1,409,036 / 1,409,036 | 491.55 / 491.55 |
| interfaces | 59.78 | 73.54 | 200,535 / 200,535 | 38.23 / 38.23 |
| function signatures | 28.48 | 27.80 | 186,333 / 186,333 | 60.85 / 60.85 |
| surfaces and enums | 28.08 | 28.93 | 340,740 / 340,740 | 120.98 / 120.98 |
| property and attribute validation | 3.50 | 3.70 | 29,864 / 29,864 | 6.45 / 6.45 |
| remainder | 3.02 | 3.08 | 13,661 / 13,661 | 2.14 / 2.14 |
| type declarations | 1.25 | 1.29 | 8,549 / 8,549 | 1.39 / 1.39 |
| ownership | 0.14 | 0.14 | 945 / 945 | 0.16 / 0.16 |
| storage categories | 0.07 | 0.06 | 1 / 1 | 0.00 / 0.00 |

### Typed verification and disposal of the original program

| Phase | Eager CPU (ms) | Lazy CPU (ms) | Rust allocation calls (eager / lazy) | Requested MiB (eager / lazy) |
|---|---:|---:|---:|---:|
| framework bodies | 250.26 | 238.75 | 3,432,374 / 3,432,374 | 658.31 / 658.31 |
| constructor discovery | 17.53 | 16.04 | 170,925 / 170,925 | 54.86 / 54.86 |
| remainder | 14.25 | 13.21 | 13,662 / 13,662 | 2.14 / 2.14 |
| application bodies | 1.71 | 1.57 | 21,651 / 21,651 | 3.81 / 3.81 |

## Reproduce

Use the SDK, host and native application inputs from the [managed startup suite](../README.md). In a disposable checkout of `f5ae0120e`, build the control, copy it outside the build directory, apply the patch and rebuild. Run on macOS with the two release executables.

```sh
cargo build --release -p neoclr-codegen
cp target/release/neoclr-codegen "$CONTROL"
git apply --unidiff-zero /path/to/combined-link/probe.patch
cargo build --release -p neoclr-codegen
python3 /path/to/combined-link/profile.py --out "$CASES" --sdk "$SDK" --host "$HOST" \
  --control "$CONTROL" --codegen target/release/neoclr-codegen --results results.json
```
