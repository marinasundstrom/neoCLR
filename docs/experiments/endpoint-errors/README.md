# Endpoint setup errors

The consumer imports Neo.Web and registers a GET handler. Its configuration
helper chains naming, summary and description calls and returns `Result<EndpointBuilder, WebApplicationError>`. After disposal both text setters report `EndpointRegistrationClosedError`. A failed summary skips evaluation of the description argument. A duplicate
route skips the naming argument. A duplicate name preserves the registered
endpoint and carries the name to the caller. The program also checks group
registration and the registration boundary after disposal. POST and PUT can share a path with GET. Registering the same method again reports the conflicting path, including the group prefix.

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

* `WithTags` also rejects blank tags. Its contract needs both that input
  failure and the closed-registration failure.

These are candidates for separate API changes.

The JIT runner resolves the retention manifest against the compiled consumer.
The retained module supplies ownership and parameter attributes for the GET
handler, using the same policy as WebDemo.
