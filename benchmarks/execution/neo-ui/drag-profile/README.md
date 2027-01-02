# Profiling Neo.UI sun dragging

The benchmark moves the sun through the original 60 positions in an AppKit window at 2× backing scale. Every launch checks the sun pixel, coordinate text, resize behavior and reset. The drag clock starts before AppKit dispatches a mouse event and ends when the view finishes its CPU draw. The draw-only clock starts inside the view. Startup, compositor presentation and scanout are outside both intervals.

## Full-window controls

| Configuration | Drag median | Draw median | Launch drag medians, min–max |
| --- | ---: | ---: | ---: |
| Interpreter CLI | 8.81 ms | 8.50 ms | 8.18–11.65 ms |
| Default demand JIT | 9.18 ms | 8.86 ms | 8.78–12.83 ms |
| JIT with only `PaintBoard` on the source tier | 8.82 ms | 8.46 ms | 8.27–10.00 ms |
| JIT with all application methods on the source tier | 9.02 ms | 8.69 ms | 8.38–10.85 ms |
| JIT with direct scalar lowering | 8.93 ms | 8.59 ms | 8.58–11.95 ms |
| JIT with identity reuse | 9.10 ms | 8.76 ms | 8.57–9.81 ms |

Each entry is the median of six launch medians. A second way of comparing engines is to subtract each round’s two launch medians first. On that basis the JIT cost 0.72 ms more than the interpreter at the median and was slower in five of six rounds. Switching just `PaintBoard` to source execution saved 0.56 ms against the default JIT by the same calculation, also in five rounds. These estimates overlap and are sensitive to host load. [All 36 launch measurements](timings.csv).

## Neighboring-frame test

A separate diagnostic assembly contains two copies of `PaintBoard`. Disassembly matched all 65 instructions. A small router alternates the copy used on each drag. Inside one demand-JIT process, one copy is published and the other executes on the source tier. Reversing which copy is published reverses which frame in each pair uses the JIT. An independent publication trace confirmed that only the selected copy was published. All eight launches passed the window checks.

| JIT setting | Per-launch medians of JIT minus source draw time | Median of those medians | Pairs with slower JIT |
| --- | --- | ---: | ---: |
| Default | +0.51, +0.13, +0.33, +0.16 ms | +0.24 ms | 67/120 |
| Reuse validated identities | −1.12, −0.81, +0.59, +0.39 ms | −0.21 ms | 59/120 |

The default tier added a small repeatable cost to the draw loop at the launch-median level. Most individual frame times overlap. With reuse enabled, the direction varied across launches. This experiment supports a contribution from the default handling of the loop and calls; it cannot apportion the entire full-window difference or establish a consistent end-to-end benefit from enabling identity reuse. [Every neighboring frame](neighboring-frames.csv).

## Sampled drag stacks

Three additional launches per engine used macOS `sample` at a requested 1 ms interval. The parser counted only main-thread stacks inside both the drag redraw and `drawRect:`. This excludes event-loop waits, compilation at startup, resizing and verification reads. Each sample is assigned once.

Of 1,240 JIT samples, 40 (3.2%) were in method identity or ABI checks, including their children, and 22 (1.8%) ended in the JIT continuation or its bridge. That bridge can also call ordinary runtime services, which are counted under the work they actually do. Inside the Skia adapter the shares were 29.8% for JIT and 32.2% for interpreter (1,409 interpreter samples in total). The sample proportions indicate where time was spent. They do not assign an exact fraction of the latency gap to any one operation. [Stack counts by launch](stack-counts.csv).

## Setup

Apple M1, macOS 27.0.1, Skia m124, neoCLR revision `446e71e39`, release builds and the `shipping-html-8juElf` Raven SDK. The managed assembly SHA-256 was `220b4eb42d47416b5f00b8b789d99620491ee8b522fb0f6a2b1d2010b5b1b1ca`, matching the previously qualified window. The machine was shared with other development work.

From the diagnostic worktree root, with the SDK and Skia archive set up as in the [sample README](../../../../samples/neo-ui/README.md):

```sh
cargo build --locked --release -p neoclr -p neoclr-codegen --bins
cargo build --locked --release -p neoclr --bin neoclr
(cd samples/neo-ui && python3 run.py --compare-engines ../../target/release)
python3 benchmarks/execution/neo-ui/drag-profile/collect.py timing
python3 benchmarks/execution/neo-ui/drag-profile/collect.py stacks
python3 benchmarks/execution/neo-ui/drag-profile/neighboring_frames.py
```

The second Cargo invocation builds the interpreter CLI with its normal package features. Six timing rounds rotate six configurations through every launch position. The JIT controls can select the existing source execution path for a particular method at first admission. Direct scalar lowering and identity reuse are separate existing runtime experiments. Stack collection is a separate run. Raw logs and macOS `sample` call trees are in `samples/neo-ui/build/profile/`.

## What runs for one dot

`PaintBoard` draws a grid of 28 × 10 dots. Each dot sets up five arguments for the native circle import, makes the call and advances the loop. Raven emits 15 IL instructions per successful inner iteration, including the loop comparison and branch. At default settings that is 4,200 single-instruction JIT entries for the successful iterations alone. The code generator returns to the VM after each instruction. For a call, the JIT also checks that the resolved method agrees with its published signature. With identity reuse disabled, this check serializes the method identity. Both engines use the existing FFI validation and marshalling path and the same Skia adapter.

[Scene](../../../../samples/neo-ui/src/Scene.rvn) · [JIT continuation generation](../../../../runtime/codegen/src/demand_entry.rs) · [VM instruction dispatch](../../../../src/vm.rs) · [Bound-call validation](../../../../src/entry_tier.rs)
