# What does the PostgreSQL quote route add to native publishing?

Both macOS ARM64 executables serve the same HTML form at `GET /`. The second also registers the PostgreSQL database service and maps `POST /quote` to an asynchronous handler. The comparison measures the combined cost of enabling that feature, including its service registration.

## Preparation and publish time

The form alone accounted for 274.0 seconds of preparation and 9,334 of the 10,067 bodies lowered with the quote route. The combined executable prepared for 303.1 seconds and returned the expected PostgreSQL quote. All HTTP checks passed for both variants.

| Measurement | Form | Form and quote | Difference |
| --- | ---: | ---: | ---: |
| Before backend | 183.89 | 217.95 | +34.06 |
| Backend setup | 90.10 | 85.15 | -4.95 |
| Preparation subtotal | 273.99 | 303.10 | +29.11 |
| Body lowering and definition | 139.06 | 146.82 | +7.76 |
| Host compile and link | 2.25 | 4.39 | +2.14 |
| End-to-end publish | 442.53 | 460.22 | +17.69 |
| Process CPU | 414.81 | 394.81 | -20.00 |
| Executable size, MB | 61.66 | 66.35 | +4.68 |

Times are seconds. Preparation is elapsed time before the backend plus setup inside the backend, ending immediately before the method loop. The subtotal overlaps the first two rows. Time outside preparation, lowering and host compilation/linking was 27.23 s for the form and 5.90 s for the combined publish. Each variant ran once on the same shared Mac. Total process CPU was lower on the second run, while the two earlier combined publishes took 525–567 s elapsed. Treat the 17.69 s end-to-end difference as an observation from this pair. The method counts give a more reproducible measure of additional work. [Raw timers and input fingerprints](route-measurements.json)

## Where the bodies come from

The closed-program selector grows from 8,175 to 8,795 methods and from 3,264 to 3,393 types. Within the unchanged framework assemblies, 299 additional source method definitions become reachable. The generic specializer reports 289 additional function clones. Those two figures describe different stages and should not be added together.

| Defining module or generated family | Form | Form and quote | Additional selected rows |
| --- | ---: | ---: | ---: |
| System.Runtime | 5,491 | 5,882 | 391 |
| System.Data.PostgreSql | 0 | 71 | 71 |
| System.Data | 714 | 771 | 57 |
| System.Networking | 133 | 179 | 46 |
| Generated value defaults and function snapshots | 550 | 589 | 39 |
| Quote application | 30 | 42 | 12 |
| Neo.Web | 320 | 323 | 3 |
| Neo.DependencyInjection.Abstractions | 144 | 145 | 1 |
| System.Web | 481 | 481 | 0 |

All other modules have the same row counts. The native backend receives 733 additional bodies. Of these, 620 are additional selector rows, leaving a net increase of 113 bodies introduced between selection and backend lowering.

The following paths are visible in the disassembly of the actual DLLs. The interface targets were checked against the native selector's dispatch report. Multiple roots can reach the same body.

- **Registering and calling the database.** The entry closure constructs `PostgresDatabase`, registers the instance as `SqlDatabase`, and maps `Calculate` as a POST handler. Its compiled closure calls the contracts `SqlDatabase.Open` and `SqlConnection.Execute`. The selector binds them to `PostgresDatabase.Open` and `PostgresConnection.Execute`. The former's async state machine calls DNS resolution, socket connect and PostgreSQL session startup. The latter reaches named-parameter binding and the protocol exchange loop. These branches enter the native executable even for a request using a numeric loopback address and a positional SQL parameter. [Handler](Main.rvn) · [Open](../../../../runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System/Data/PostgreSql/PostgresDatabase.rvn) · [Execute](../../../../runtime/System.Data.PostgreSql/src/System.Data.PostgreSql/System/Data/PostgreSql/PostgresConnection.rvn)
- **Returning asynchronous results and formatting the price.** Within System.Runtime alone, selected methods with an explicit SQL type in their owner or method arguments rise from 23 to 211. Across all argument types, the largest runtime family increases are `Result<T,E>` (+84), `Promise<T>` (+41), `Task<T>` (+31) and `AsyncTaskMethodBuilder<T>` (+21). These include the closed task/result types used by the provider. The handler also parses two decimal values and formats their product. `Decimal` adds 19 selected rows and `NumberFormat` adds 23. These family totals overlap the SQL-argument count.
- **Reading forms.** The quote handler directly calls `HttpServerRequest.ReadForm`. The form-only program already selects it through `HandlerPlan.ReadFormArgument`. Both images include `HttpFormReader.Read` and both parsers, URL-encoded and multipart. All 481 System.Web rows match by definition and closed arguments. [Handler binding](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/HandlerPlan.rvn) · [Form reader](../../../../runtime/System.Web/src/System.Web/System/Web/Http/HttpForm.rvn)
- **Serving HTML.** Even the GET-only image selects the calls from `JsonHttpOutputFormatter.Write` and `XmlHttpOutputFormatter.Write` to their serializers, plus JSON and XML request-body readers. The form executable already has 714 System.Data rows with zero selected provider methods. This makes the general HTTP binding and formatting paths worth investigating independently of PostgreSQL. The [GET-only retention trace](get-retention.md) follows these dependencies through the final native link.

## How to reproduce the comparison

1. Build the [two-route fixture](Main.rvn) and a second copy with the [form-only patch](form-only.patch) applied. The assembly name is `Quote` in both cases.
2. Follow the [native publish procedure](README.md#measurement-boundaries). Use the same compiler, all framework and private libraries (including the PostgreSQL provider), HTTP host settings and reflection retention file. Publish the form-only executable first, then the combined executable, serially into empty directories. Time native publishing from the built DLL. Server launch and HTTP checks follow each timed interval.
3. Run each executable on a separate loopback port. Check the exact home-page bytes. POST a 2.5 kg parcel to Sweden and then to an unknown destination. The form-only server must return 404 on both POSTs. The combined server must return HTTP 200 with exactly `<p>120.00 SEK</p>` and then HTTP 404 with an empty body.
4. Run `python3 compare-routes.py FORM/work/build.json QUOTE/work/build.json`. The comparison groups selected functions by defining assembly and reports the multiplicity of each source family. Framework definition identities use module, revision and definition row. Projection-specific compiled indices are used only within their own report to resolve dispatch edges.
