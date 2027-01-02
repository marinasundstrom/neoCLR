# neoCLR Preview 26

The macOS ARM64, GNU/Linux x64 and Windows x64 SDKs include native console and HTTP publishing. Build a Raven project with `neo build`, start it with `neo run`, or launch its compiled assembly with `neo Trip.dll`. The interpreter is available with `neoclr run --interpreter Trip.dll`. Install the .NET 10 SDK for Raven. Existing `neoclr run` and `neoclr publish` commands continue to work.

To publish a supported web application, run `neo publish -r <RID> --profile http ShippingQuotes.dll` on the target platform. Use `osx-arm64`, `linux-x64` or `win-x64` with the platform’s native build tools. Windows requires an x64 MSVC developer shell. Distribute application assets alongside the executable.

The runtime preserves live-array limits across suspended calls and reduces repeated accounting work. Native HTTP executables use paced garbage collection. [JIT measurements](https://github.com/marinasundstrom/neoCLR/blob/42600817e/benchmarks/execution/shipping-release/warm/parked-activations.md)

## Clean-install results

Echo preserved its arguments on the default JIT, interpreter and native executable on all three platforms. Relocated apps resolved project and DLL references. The macOS MoneyRates sample passed on JIT and interpreter with an explicit two-billion-instruction budget for decimal arithmetic.

Shipping returned the verified **SEK 120.00** PostgreSQL quote 207 times per target and engine, or 1,242 times in total. The qualification included three fresh launches, one, four and eight clients, and sequential recovery. These measurements used the short qualification workload on hosted runners. [Qualification jobs](https://github.com/marinasundstrom/neoCLR/actions/runs/53233361052)

| Target | Median time to first verified quote, JIT | Native | Native publish time |
| --- | ---: | ---: | ---: |
| macOS ARM64 | 12.50 s | 0.35 s | 10 min 10 s |
| Linux x64 | 12.73 s | 0.41 s | 10 min 36 s |
| Windows x64 | 15.70 s | 1.35 s | 14 min 55 s |

The SDKs share a framework built with Raven commit `60f83073`. Use the attached SHA256SUMS to verify your archive. The release manifest records the compiler, framework, application and SDK fingerprints. The separate canonical source CI job stopped at pre-existing Rust formatting differences; the binary qualification workflow passed.
