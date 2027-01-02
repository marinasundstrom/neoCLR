# Copying buffered responses in the in-process client

This prototype changes the test transport used by Shipping. For a buffered response up to 65,536 bytes, it allocates the destination array once and copies each block supplied by `HttpContent.CopyTo` directly into it. The client owns the resulting memory window. Each block still uses a managed element-copy loop. The prototype removes the intermediate growable stream and the full read-back pass. Requests, streaming responses and oversized responses follow the existing bounded copy path.

## Results

A fresh macOS ARM64 process ran the prebuilt Shipping worker for each observation. The final comparison ran serially in control JIT, prototype JIT, prototype interpreter, control interpreter order. All four passed the same 23 POSTs. “Snapshot” sums only the 23 response copies in a separate instrumented process. The snapshot probe preceded an explicit pre-cancellation guard in the final build and exercised successful copies.

| Engine and policy | Test seconds | Process elapsed seconds | Process CPU seconds | Snapshot seconds |
| --- | ---: | ---: | ---: | ---: |
| JIT, control | 17.936 | 23.14 | 22.66 | 7.077 |
| JIT, prototype | 12.685 | 17.95 | 17.46 | 0.647 |
| Interpreter, control | 17.912 | 25.47 | 25.07 | 6.866 |
| Interpreter, prototype | 12.100 | 19.79 | 19.26 | 0.565 |

Use the [prebuilt worker invocation](README.md#prebuilt-worker-control) from the Shipping folder with `--id shipping.forms`. Build the same test project with the same SDK and assets for each version, and save the complete worker output directory. For the snapshot measurement, start `System.Diagnostics.Stopwatch.StartNew()` just before the awaited response snapshot in `InProcessClientHandler.Send`. Read `ElapsedTicks` on return, before constructing the client response. The [per-request measurements](response-copy.csv) use 100 ns ticks. The control was built from `c3abeefd1`; both workers used the authored Shipping test project, runner and live discovery generator.

The preliminary alternating series also favored direct writes. JIT suite times were 16.38 and 27.11 s for the control, 10.73 and 11.34 s for the prototype. Interpreter suite times were 16.64 and 16.48 s for the control, 10.76 and 10.55 s for the prototype. The slower JIT control used 27.12 s of process CPU. The final table reports the separate paired runs. These short series establish the direction on this Mac; load varied between runs.

The focused regression copies a 2,050-byte slice across multiple writes, mutates and disposes its source, and verifies all three sentinel bytes. It also checks parsed, absent and invalid content types, an empty body, a disposed body and pre-cancellation taking precedence over disposal. The focused case and Shipping passed on both engines with the test CLI instruction budget of 2,000,000,000. Launching the focused fixture directly with the lower standalone interpreter default exhausted its instruction budget. The initial aggregate build exposed four compilation errors in the localization fixture. Explicitly declaring the supported cultures and languages as arrays preserves the test's mutation-after-registration check. The complete Neo Web suite then passed on macOS ARM64 using the same managed DLL on both engines. Each reported 30 passed, zero failed and zero skipped, including the response snapshot and overlapping-request localization cases. Process elapsed time was 76.54 s on JIT and 73.95 s on the interpreter.
