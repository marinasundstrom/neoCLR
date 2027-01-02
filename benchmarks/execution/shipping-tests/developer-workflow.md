# How long does a developer wait for one passing test?

The comparison below selects one test per command. PASS is the first result a developer can act on. Exit also includes the summary, flushing output and process teardown. All measurements start before spawning the CLI or runtime host. The uninstrumented build includes both linked-resolution changes.

| Default JIT, seconds to PASS | Clean project | Unchanged | Small test edit | Prebuilt DLL | Unchanged again |
| --- | ---: | ---: | ---: | ---: | ---: |
| Greeting | 16.25 | 14.45 | 14.62 | 3.50 | 14.24 |
| Localization | 10.25 | 8.61 | 10.39 | 3.63 | 8.49 |
| Shipping | 22.75 | 19.70 | 22.71 | 14.41 | 20.03 |

## Where the unchanged command spends its time

Separate diagnostic invocations on the same Mac used the same compiler and libraries with timing probes and fixture markers. Entries are seconds of elapsed time. The table covers the complete command, including exit.

| Work on an unchanged project | Greeting | Localization | Shipping |
| --- | ---: | ---: | ---: |
| CLI, project selection and staging | 0.080 | 0.066 | 0.077 |
| Determine project dependency order | 0.936 | 0.509 | 0.606 |
| Open and evaluate project | 6.203 | 3.068 | 3.219 |
| Identify tests and assemble registrations | 0.402 | 0.511 | 0.891 |
| Generate registry source text | <0.001 | <0.001 | <0.001 |
| Prepare compilation outside the generator | 0.073 | 0.085 | 0.112 |
| Compute and validate build receipts | 0.390 | 0.197 | 0.324 |
| Validate, emit and stage changed outputs | 2.085 | 0.000 | 0.000 |
| Compiler process startup and other build work | 0.629 | 0.344 | 0.392 |
| Runtime loading and decoding | 0.214 | 0.215 | 0.219 |
| Module assembly and binding | 0.460 | 0.436 | 0.479 |
| Linked structural validation | 0.896 | 0.918 | 0.937 |
| Source and reference checks | 0.918 | 0.943 | 0.974 |
| Typed verification | 0.985 | 1.007 | 1.030 |
| Other launch work and compiler-to-host handoff | 0.032 | 0.033 | 0.035 |
| Managed entry, registration, selection and invocation | 0.010 | 0.022 | 0.022 |
| Fixture setup | 0.000 | 0.009 | 3.315 |
| Test body | <0.001 | 0.002 | 7.440 |
| Fixture teardown | 0.000 | 0.000 | 0.023 |
| Finish report, print result and exit | 0.062 | 0.058 | 0.066 |

## Where to shorten the feedback loop

1. **Start with convention-based `neo test`.** The generated Greeting app and worker got new build paths on every invocation. Two project opens consumed 6.20 s, followed by 2.08 s in emission and staging. Give the CLI-generated projects and suite entry stable paths and deterministic contents. Then measure a cheap freshness check before opening the full workspace. Stable paths alone can remove redundant emission while leaving project evaluation on the critical path. Compare command-to-PASS after a no-op, source addition, edit, deletion and a failed dependency build.
2. **Use authored suites as the control for build reuse.** Both Localization and Shipping kept their existing DLL and emitted nothing on the unchanged run. Opening their projects still consumed 3.07 s and 3.22 s. Building their test registrations took 0.51 s and 0.89 s. Reuse an existing successful build only when source membership and contents, evaluated project settings, references, compiler, generator and its inputs, and staged outputs still match. Run live discovery whenever those inputs cannot be established. A failed edit must stop before launching an older DLL.
3. **Treat launching a prebuilt worker as its own target.** Even Greeting needs about 3.5 s before it can report the result of a 2 ms suite. Keep original-scope errors, invalid unused code, caller visibility and diagnostic order as gates when investigating which framework facts survive relaunch. The command measurements do not establish that a persistent verification cache would pay for itself.
4. **For Shipping, keep setup and assertions visible.** Its unchanged diagnostic run spent 3.31 s creating the fixture and 7.44 s in the 23-request test body. Measure template loading and in-process request execution separately before changing either. Keeping every response assertion allows a transport or rendering improvement to be qualified on observable behavior. Immediate per-test console output can independently shorten the wait to learn what already passed.

## Workloads and controls

- **Greeting** uses the TOML-only project and suite from `neo init --tests`. It asserts a value returned by the application. It has no separate fixture.
- **Localization** selects the repository test “Localizer preserves strings and distinguishes missing from empty”. The suite includes the other localization tests and builds against the packaged Neo.Testing generator and library. Its fixture creates a localizer from an in-memory JSON catalogue.
- **Shipping** runs `neo test -- --id shipping.forms` on an isolated copy with its regular project, assets and framework dependencies. The fixture loads real templates and translations, installs fake rates and creates the in-process client. All 23 POSTs and their assertions run locally.

Each project started with empty project outputs, followed by an unchanged invocation. The edit changed a test expression while preserving its expected value. The prebuilt case invoked the newly built DLL directly with the same SDK, working directory, instruction budget and test filter. The final plain run invoked the project again with its edited sources unchanged. The OS and SDK caches remained warm across processes. These are individual observations on macOS ARM64, rather than distribution estimates or CI thresholds.

Runtime spans use a shared monotonic clock and exclusive phase boundaries through first managed entry. Separate compiler probes mark project opening, receipt checks, generator execution and emission. Generator discovery includes binding attributed methods, resolving data sources and building registration statements. Writing the generated file is timed separately. The managed entry row includes constructing the suite, executing registrations and selecting the requested case. The Shipping teardown marker follows the awaited factory stop. Output boundaries use receipt of console lines, so reporting and process scheduling contribute small measurement error. The compiler-process remainder includes startup, manifest processing, output handling and disposal outside the measured calls.

[Command-to-result and exit measurements](test-workflow.csv) · [Phase measurements for all four project states](test-workflow-phases.csv)

## The full Shipping command

An unchanged, unfiltered `neo test` took 30.54 s to exit. All five tests passed. The first PASS appeared at 30.48 s and the fifth at 30.48 s. The console reporter prints the collected results after the suite has finished. Streaming each completed result would give earlier feedback in multi-test runs. It would leave the total work to complete the suite unchanged.

The uninstrumented comparison used standalone CLI 0.3.0 and local release builds of the runtime and code generator. SHA-256 fingerprints of the local SDK executables and generator follow. The selection rule was an explicit `NeoClrBundleRoot` for each series.

- `bin/neoclr` — `46e57333083df94d755b9b6c22ec84cb443f1379bdf07323bd3ae7ea447ded5b`

- `bin/neoclr-codegen` — `c758ea06c83646791dff3e9f33acf6d85092a810ea98b26cc295ac5c844d96b2`

- `sdk/tools/rvnc/rvnc.dll` — `f0f3805837a986fc22357937241803bf0d9c630b37b0b81c219ce43e26409cf9`

- `sdk/frameworks/Neo.Testing.SourceGenerator.dll` — `e9281e7da8e344dc9aa67b37ffd2d41d1a850c973c75b06c7c2b48e8d52d1dd3`

## Repeating the elapsed-time check

Use one SDK for the complete sequence. In a disposable project copy, start with empty project outputs, retain the DLL printed by the CLI and run these commands from the same directory as the project assets.

```sh
neo test -- --id shipping.forms
neo test -- --id shipping.forms
# Edit one test expression and save the file.
neo test -- --id shipping.forms
neoclr run test/bin/neoclr/ShippingQuoteTests.dll --execution jit --instructions 2000000000 -- --id shipping.forms
neo test -- --id shipping.forms
```

Timestamp the command launch, each printed result and process exit using a monotonic clock. Record the emitted path, modification time and DLL hash at each step. For Greeting use the worker path from the latest build and omit the filter. For localization use the same test-name filter on both the project and prebuilt worker. `Finished in:` is the runner’s measured suite duration. It begins after the CLI, build driver and runtime have already done most of their startup work.
