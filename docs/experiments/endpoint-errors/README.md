# Endpoint setup errors

The consumer imports Neo.Web and registers a GET handler. Its configuration
helper returns `Result<EndpointBuilder, WebApplicationError>`. A duplicate
route skips the naming argument. A duplicate name preserves the registered
endpoint and carries the name to the caller. The program also checks group
registration and the registration boundary after disposal.

Use a development SDK containing the rebuilt Neo.Web library and a Raven
compiler with native mixed-error member chaining.

```sh
dotnet "$RAVEN_COMPILER" neoclr --project Consumer.rvnproj
python3 verify.py --sdk "$NeoClrBundleRoot" --engine interpreter
python3 verify.py --sdk "$NeoClrBundleRoot" --engine jit
```

Each engine runs the program twice. On the second invocation, a duplicate
route propagates through `Main` and the process reports the route and exits
with status 1.

## Other configuration contracts to review

* Typed `MapPost` and `Map(method, ...)` call the same registration code as
  `MapGet`. They can expose the same failure cases without translating them to
  `WebError`.
* `WithSummary` and `WithDescription` each fail only when registration is
  closed. A shared, concrete closed-registration error would describe both.
* `WithTags` also rejects blank tags. Its contract needs both that input
  failure and the closed-registration failure.

These are candidates for separate API changes.

The JIT runner resolves the retention manifest against the compiled consumer.
The retained module supplies ownership and parameter attributes for the GET
handler, using the same policy as WebDemo.
