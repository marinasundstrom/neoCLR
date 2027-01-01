# Publishing the same quote endpoint on neoCLR and .NET

This benchmark takes the two-route [ASP.NET Core quote application](../../../../docs/validation/shipping-warm-requests-20261229/coreclr-quote/Program.cs) and implements its form and database query in [Neo Web](Main.rvn). Both register the database service as a singleton, open a fresh connection per quote and use a parameterized query against the same local PostgreSQL database. The submitted country and weight are bound from a URL-encoded POST. Neither application loads Shipping’s translated templates, accounts or shipment endpoints.

Each published executable had to pass these checks on its own loopback port:

| Request | Expected response |
| --- | --- |
| `GET /` | HTTP 200 and the same HTML form bytes |
| `POST /quote` with `country=SE&weight=2.5` | HTTP 200 and exactly `<p>120.00 SEK</p>` |
| `POST /quote` with `country=ZZ&weight=2.5` | HTTP 404 and an empty body |

## Results on Apple silicon

| Measurement | neoCLR 1 | neoCLR 2 | .NET 1 | .NET 2 |
| --- | ---: | ---: | ---: | ---: |
| Publish elapsed | 525.37 s | 566.67 s | 29.50 s | 55.07 s |
| Process CPU | 407.47 s | 414.86 s | 49.72 s | 71.54 s |
| Native compiler elapsed | 516.11 s | 553.76 s | 22.54 s | 41.10 s |
| Final host compilation/link (neoCLR) or native link target (.NET) | 3.25 s | 6.57 s | 2.58 s | 4.16 s |
| Executable size (decimal MB) | 66.35 | 66.35 | 19.13 | 19.13 |

The neoCLR timer starts from a compiled assembly. Before its second run, a separate clean Raven build took 13.24 s and reproduced the exact assembly. The .NET publish includes 1.68 and 3.89 s in its managed compile target. NuGet restore took 3.28 and 7.33 s outside the publish interval.

**Where neoCLR spent its time.** Work before entering the backend took 262.48 and 261.49 s. Setup within the backend took another 91.42 and 127.41 s. Together those operations accounted for 67–69% of publish elapsed time. The method loop lowered and defined 10,067 bodies in 158.21 and 159.30 s. The remaining 10.01 and 11.90 s outside these operations and the final link include object and report handling. Both runs emitted the same selection report.

**Where .NET spent its time.** On the second publish, the first ILC scanning message preceded the first compilation message by 16.73 s. Another 14.90 s elapsed before the object-writing message. ILC itself reported 8.93 s writing the object, including debug information. These are progress boundaries inside the 41.10 s MSBuild native compiler target, not exclusive CPU timers. neoCLR and ILC perform different work within their respective boundaries. [Raw timings and selection fingerprints](measurements.json)

**Next investigation.** The final native link took seconds on both platforms. Even removing the whole neoCLR method loop would leave several minutes. The neoCLR selection report lists 3,393 types, 5,323 function clones and 218 host roots. Only 42 of its 8,795 selected function rows have a definition in the application module. The 10,067 bodies in the later backend loop also include generated helpers. Trace which route, host or reflection dependency first brings each large family into the selection, and compare the same program with only the form route. This would distinguish work required by PostgreSQL and form binding from preparation already incurred by a basic Neo Web host. The counts alone do not establish that any family is safe to remove.

## Measurement boundaries

The runs used macOS ARM64 on an Apple M1, empty publish directories and warm filesystem caches. Only one measured publish ran at a time. Server launch and HTTP verification followed each timed publish. The runs used the order .NET, neoCLR, neoCLR, .NET. Process CPU includes the driver and its children. The host was shared.

- **neoCLR.** Start from the Raven-built `Quote.dll`. Use the production compiler at `27a1ef9f6` with [three timing boundaries](phase-timers.patch), the standard HTTP host, a 16 MiB heap and the framework and PostgreSQL libraries used by the [full Shipping comparison](../README.md). Omit Neo.Units. Use a fresh native object and link an executable each time. Resolve the project's [retention declaration](Quote.retention.json) before the timed publish. It retains module ownership for parameter attributes inspected during HTTP handler registration. An exploratory publish without it failed before listening and is excluded.
- **.NET.** Use SDK 11.0.100, runtime 11.0.0, Npgsql 10.0.3 and the original `Quote.csproj`. In the benchmark copy change the fixed listener URL to `app.Run()` and pass the loopback address using `--urls`. Restore packages separately for each run. Publish from source using `dotnet publish --no-restore -c Release -r osx-arm64 -p:PublishAot=true -p:RuntimeFrameworkVersion=11.0.0 --disable-build-servers -p:IlcVerboseLogging=true -clp:PerformanceSummary`. The timer includes C# compilation. Executable sizes exclude separate debug symbols.

To replay the neoCLR counters, apply the patch with `git apply --unidiff-zero` at the revision above and build `neoclr-codegen` in release mode. The `QUOTE_BENCH` lines are in the native compiler command’s stderr in `build.json`. The first timer ends on entry to the native backend and includes loading, linking, selection, verification and related preparation. A second timer measures setup inside the backend up to the method loop. The third times the whole loop, including instruction lowering and backend function definition. The publish driver independently measures host compilation and linking. Reading and writing reports, object emission and other uninstrumented work remain in the residual.
