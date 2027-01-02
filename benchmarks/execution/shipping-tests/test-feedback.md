# Time to first test result with build reuse and incremental reporting

Local macOS ARM64 development SDK, default JIT, fresh serial processes. Each cell gives seconds from command invocation to **first PASS / final suite summary**. The baseline [developer workflow profile](developer-workflow.md) used the same Mac, tests and framework inputs with the earlier build driver and reporter. The current qualification adds the CLI, compiler and Neo.Testing changes.

| Suite | Clean | Unchanged | Small test edit | Prebuilt DLL | Unchanged again |
| --- | ---: | ---: | ---: | ---: | ---: |
| Greeting | 16.32 / 16.32 | 4.99 / 5.00 | 10.67 / 10.68 | 3.70 / 3.70 | 5.18 / 5.18 |
| Localization | 11.10 / 11.10 | 4.77 / 4.77 | 10.97 / 10.97 | 3.69 / 3.69 | 4.75 / 4.76 |
| Shipping | 25.79 / 37.35 | 16.68 / 27.94 | 24.14 / 35.32 | 14.69 / 26.92 | 17.21 / 30.76 |

## Time to first result

- The unchanged generated Greeting test previously printed PASS at 14.45 s. It now prints at 4.99 s. The CLI reports the last build output at 1.35 s. Both the application library and worker reuse stable outputs. A change to a test can rebuild the worker independently of the application.
- The selected localization test previously took 8.61 s unchanged. It now takes 4.77 s. Its authored project already skipped emission in the baseline. The new check also avoids opening the full workspace and rerunning certified registration.
- All five Shipping results previously appeared together at 30.48 s. The first now appears at 16.68 s and the suite summary at 27.94 s. The first case exercises 23 in-process requests. Subsequent outcomes appear in registration order as the remaining tests complete.

The second unchanged Shipping run reached its first PASS at 17.21 s and its summary at 30.76 s. Both runs delivered the first result substantially earlier than the previous reporter. Total suite time varied around the historical result.

## Method and limits

The project sequence starts with empty project outputs, repeats unchanged, edits one test expression without changing its expected result, runs that exact worker directly, then repeats the edited project unchanged. Sources and project copies are isolated. Each unchanged invocation verified the same worker path and modification time. The prebuilt command uses the same working directory, SDK, execution mode and instruction budget. The project rows use `neo test`; Localization selects `-- --filter "Localizer preserves strings"` to match the previous single-test workload. For the unfiltered Localization suite the oversized-catalogue case needs the array limits used by its repository harness. All twelve tests also passed directly with those limits. The tests use the Shipping fixtures and do not require a separate PostgreSQL server.

Elapsed time starts before spawning the CLI or runtime and ends on receipt of each output line. The [raw observations](test-feedback.csv) include build output, last PASS, summary and process exit. Times were measured with redirected output. A separate terminal check confirmed the preparation, worker startup and running-case messages. Synchronous and asynchronous pass, failure and skip cases retained their ordering, exit status, summary and JUnit results on the JIT and interpreter.

These are single observations per state with a second unchanged run. Machine load, OS caches and fixture costs can vary. Clean and edited runs include the cost of certifying a successful build. Prebuilt results isolate what still happens after the build step, including runtime loading, validation and managed execution. They are an intermediate reference for further improvements. For ordinary short tests the next measured opportunity is the remaining several seconds between launching a fresh worker and its first result.

## Qualified SDK SHA-256 fingerprints

- `bin/neo` — `6a68bcc3860230f58069a068cedcfeb5e841d7d179afb1f858d10c412203f767`

- `bin/neoclr` — `46e57333083df94d755b9b6c22ec84cb443f1379bdf07323bd3ae7ea447ded5b`

- `bin/neoclr-codegen` — `c758ea06c83646791dff3e9f33acf6d85092a810ea98b26cc295ac5c844d96b2`

- `sdk/tools/rvnc/rvnc.dll` — `587a1254ba0f23e29007207628b957692a8c947e61568564001bedf5e340353b`

- `sdk/frameworks/Neo.Testing.dll` — `1e90f456508b4a1b0ed234c0da1b47bfaaf1c7e0bfd030f0412fe089d537da14`

- `sdk/frameworks/Neo.Testing.SourceGenerator.dll` — `e9281e7da8e344dc9aa67b37ffd2d41d1a850c973c75b06c7c2b48e8d52d1dd3`
