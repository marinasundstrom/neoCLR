# What happens before the first Shipping test?

On macOS ARM64, we ran the prebuilt Shipping worker directly, selecting `shipping.forms`. The start boundary is immediately before process launch. The end boundary is the first VM instruction dispatch in the selected test, before its fixture setup or any of its 23 HTTP requests. All six launches completed every assertion. The worker, assets and SDK libraries were identical across runs. This uses the existing worker from the [prebuilt control](README.md#prebuilt-worker-control) and measures a different interval from the [response-copy comparison](response-copy.md).

## Baseline before interpreter link reuse

Seconds, mean of two fresh processes per engine. Each row excludes time charged to another row. Process CPU includes the JIT launcher up to child spawn and the code generator through test dispatch. The interpreter runs in one process.

| Work before first test | JIT elapsed | JIT CPU | Interpreter elapsed | Interpreter CPU |
| --- | ---: | ---: | ---: | ---: |
| Loading and decoding | 0.265 | 0.236 | 0.356 | 0.310 |
| Module assembly and normalization | 0.358 | 0.350 | 0.641 | 0.640 |
| Explicit primitive, host and member binding | 0.193 | 0.190 | 0.342 | 0.342 |
| Linked structural validation | 2.040 | 1.946 | 3.675 | 3.591 |
| Source and reference checks | 1.091 | 1.070 | 1.989 | 1.981 |
| Typed verification | 1.084 | 1.079 | 0.000 | 0.000 |
| First managed frame to first test | 0.025 | 0.021 | 0.015 | 0.014 |
| Remaining launch time | 0.451 | 0.049 | 0.105 | 0.100 |
| Total to first test | 5.506 | 4.941 | 7.124 | 6.978 |

Time to the first test was 6.080 and 4.932 s for JIT, and 7.106 and 7.142 s for interpreter. JIT process CPU varied less, from 4.745 to 5.137 s. The managed runner reached the selected test within 27 ms of the first frame dispatch in all four traces.

The loader row includes file reads, decoding into module rows and the reader’s own preparation. Module assembly includes combining rows and normalizing scopes. Binding includes the explicit primitive, host and member binding routines. A reference check can itself resolve a method, so the binding row measures a phase rather than every lookup in the process. Linked structural validation includes checks on types, members, ownership, signatures and access. Typed verification denotes the separate verifier analysis called by the JIT. Remaining launch time includes executable startup, host setup, disposal outside measured scopes and any other uninstrumented work.

## Why the baseline engines differ

The interpreter’s module reader calls `link_modules_with_object_root` to validate the input set, discards the resulting module, then returns the decoded modules. The run command constructs a `LoadedProgram` and links those modules again. Both passes perform structural validation, binding and source reference checks. Their inclusive wall times were **3.24 and 3.28 s** in the first interpreter run and **3.42 and 3.22 s** in the second. These intervals are already included in the table. [Module reader](../../../src/assembler.rs) · [run command](../../../src/main.rs) · [shared linker](../../../src/library.rs)

The demand-driven JIT links the original inputs once and calls `program.verify()` on the result. The ordinary interpreter run did not call that separate typed-verification routine in these traces. The [follow-up comparison](#reusing-the-interpreters-validated-program) carries the already validated linked module from the interpreter reader into execution and checks first-error order on malformed inputs. For a change that could benefit both engines, profile the checks inside `validate_linked`, the largest common phase. [JIT input verification](../../../runtime/codegen/src/linking.rs) · [linked validation](../../../src/vm.rs)

## Reproduction and limits

Use the [prebuilt worker command](README.md#prebuilt-worker-control) with the Shipping folder as the working directory. We ran one uninstrumented control per engine, then four instrumented launches serially in JIT, interpreter, interpreter, JIT order. Each process started fresh on the same Mac with normal filesystem caching. Control wall times were 23.346 s and 24.217 s for the complete process, of which the suite reported 17.646 s and 16.859 s. Subtraction includes teardown and is only a cross-check on startup.

To reproduce the instruments, apply the [diagnostic patch](startup-profile.patch) with `git apply --unidiff-zero` at revision `be6b2855f`. Build both executables together with `cargo build --locked --release -p neoclr -p neoclr-codegen --bins` and replace those two executables in a private copy of the SDK. Record the launcher's monotonic clock immediately before starting the process. The probe emits start and end stamps from the monotonic and process CPU clocks in nanoseconds. Subtract nested intervals, and charge the interval from first managed frame dispatch to first test dispatch once. The probe does no clock reads per instruction after the test starts. The [per-run observations](startup-phases.csv) include a total row for each launch.

The worker SHA-256 was `55d8a6c9925343f5c6e2e00218ea99ad200d3ec88af81b924f3ad8a605d5bd60`. The SDK manifest SHA-256 was `253049c9530e0b0c3d95f9c064232e9a27f8f674cf412c5aab8e2d9636701d6b`. This small local series establishes where CPU went. Process launch and scheduling can vary, particularly for a freshly built executable.

## Reusing the interpreter’s validated program

The multi-module CLI now retains the validated program returned by the reader. Both candidate launches made one link call, and both control launches made two. Mean time from process launch to the first instruction of `shipping.forms` fell from **7.59 to 4.23 s** (44%). Process CPU to that point fell from **7.46 to 4.03 s**.

| Serial launch | Link passes | Linking, elapsed s | First test, elapsed s | First test, CPU s | Suite, elapsed s |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 before | 2 | 7.516 | 8.090 | 7.871 | 17.350 |
| 2 after | 1 | 4.133 | 4.616 | 4.249 | 16.850 |
| 3 after | 1 | 3.331 | 3.838 | 3.809 | 17.234 |
| 4 before | 2 | 6.571 | 7.100 | 7.049 | 17.071 |

The four fresh interpreter processes used the worker and startup probe described above, the same private SDK libraries, and the same test selection. All four passed the 23 POSTs. The baseline runtime source was unchanged from `2e2e47fe0`. The timer ends before the requests begin. The two samples per binary measure local startup and do not establish an execution throughput change.

A separate comparison of the two executables checked stderr, stdout and exit status on four malformed source sets. An invalid dependency directive failed at parsing. A duplicate module identity took precedence over the dependency’s illegal entry point and the application’s missing reference. Removing the duplicate exposed the entry-point error, and removing that entry point exposed the missing reference. Both binaries emitted the same first diagnostic in each case and exited with status 1 before running the application.

The [linked validation profile](linked-validation/README.md) breaks down the remaining checks on both engines.
