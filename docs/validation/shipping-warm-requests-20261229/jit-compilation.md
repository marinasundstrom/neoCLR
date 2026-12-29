# Shipping app JIT compilation

By the first verified PostgreSQL quote, lazy JIT had compiled **9,968 fewer managed bodies (77.5%)**. It had used **28.56 fewer seconds of Cranelift compiler-thread CPU (67.3%)**, including the cost of the lazy trampolines. The remaining 98 requests exercised the same two routes and added two managed bodies. Other routes may compile more.

| Milestone | Eager bodies | Lazy bodies | Eager CPU (s) | Lazy CPU (s) | Eager code (MiB) | Lazy code (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Link complete | 0 | 0 | 0.000 | 0.000 | 0.00 | 0.00 |
| Managed host entry | 12,867 | 0 | 42.462 | 0.671 | 91.52 | 2.31 |
| Listener ready | 12,867 | 1,590 | 42.462 | 9.450 | 91.52 | 14.27 |
| First verified page | 12,867 | 2,231 | 42.462 | 12.259 | 91.52 | 20.08 |
| First verified quote | 12,867 | 2,899 | 42.462 | 13.901 | 91.52 | 23.83 |
| 100 verified requests | 12,867 | 2,901 | 42.462 | 13.902 | 91.52 | 23.83 |

Body counts use the 12,867 method IDs entering JIT lowering, including methods synthesized by linker projections. The earlier linker selection report counted 11,397 methods before final projection. Both engines had the same JIT input IDs. The helper column in the raw data covers additional native functions emitted by codegen, such as the host entry wrapper. CPU and code bytes include every compiled function. At the first quote, eager spent 42.447 CPU-seconds compiling managed bodies and 0.014 on generated helpers. Lazy spent 13.230 on bodies, 0.652 on 12,867 entry trampolines and 0.019 on helpers. Code size measures emitted bytes, excluding allocator padding, metadata and linker storage. [Counts, CPU nanoseconds and code bytes by category](jit-compilation.json)

## Measurement

Two private processes started together on an Apple M1 with macOS ARM64. Both used the same release probe, shipping assembly, reflection roots, native host and local PostgreSQL database. The sample enabled account routes and served English requests. Each client waited for the app's listener message, fetched the home page and posted a 2.5 kg parcel to Sweden. It checked the status and response content, including the 120.00 quote. It then alternated the same GET and POST to reach 100 completed requests. The shared public app received none of the benchmark traffic.

The probe read the calling thread's CPU clock immediately before and after each successful Cranelift 0.121.2 `Context::compile` call. It recorded the symbol, elapsed CPU and emitted byte count outside the timed interval. The measurements exclude linking, neoCLR lowering to Cranelift IR, relocation, publication, waiting and managed execution. The managed host entry marker precedes the call into the host. The listener marker is the app's own output after starting the server. Page and quote markers follow validation of each HTTP response.

Both modes used the same set of selected method IDs. In eager mode `neoclr_value_N` identifies the compiled body for selected method N. In lazy mode the same symbol identifies its trampoline, and `neoclr_lazy_body_N` identifies its body. Other generated symbols count as helpers. Each mode ran once. CPU times describe compiler work through each milestone and cannot directly explain differences in elapsed startup time.

## Reproducing the profile

Use a private neoCLR checkout at `e82bcb114` and a writable private copy of the Cargo registry source for `cranelift-jit-0.121.2`. Set `profile_dir` to the directory containing this report and `jit_source` to the absolute path of the copied crate. In the private checkout, run the following commands on macOS ARM64.

```sh
git apply --unidiff-zero "$profile_dir/jit-milestones.patch"
(cd "$jit_source" && git apply --unidiff-zero "$profile_dir/cranelift-compile-cpu.patch")
cargo --config "patch.crates-io.cranelift-jit.path='$jit_source'" build --release -p neoclr-codegen
```

Build the shipping sample and its reflection roots with the matching development SDK, prepare the local rates database, and use the sample's normal environment. Set `probe` to the absolute path of the resulting `target/release/neoclr-codegen`. From the shipping working directory, pass the private compiler to the SDK launcher. Use a fresh log path and a free port per mode. The driver also accepts the private compiler's direct `--jit-run` command with the framework module and binding arguments. [Shipping setup](../../../samples/web/shipping/README.md)

```sh
python3 "$profile_dir/measure-jit-compilation.py" lazy 55526 lazy.log -- \
  neoclr run bin/neoclr/ShippingQuotes.dll --execution jit --jit-compiler "$probe" \
  --reflection-roots bin/neoclr/ShippingQuotes.reflection.json -- 55526 5432
```

Repeat with `eager`, a different port in both places, and a fresh log. Each invocation prints its cumulative measurements as JSON. The probe patches are for private measurements only.
