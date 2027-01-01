# What a GET-only Neo Web host retains

The largest reproducible body-count and size reduction came from cutting a startup dependency on the general binder. For the explicit context handler, the registration-only filter prototype eliminated 2,715 lowered bodies (29%) and 19.04 MB (32%) from the native executable. The regular typed GET still uses the general binder.

| Route and framework | Preparation | Full publish | Process CPU | Lowered bodies | Bodies in executable | Executable size |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Typed GET, frozen | 274.0 s | 442.5 s | 414.8 s | 9,334 | 8,750 | 61.66 MB |
| Context GET, frozen | 463.0 s | 630.2 s | 448.3 s | 9,274 | 8,523 | 58.63 MB |
| Context GET, rebuilt control | 575.9 s | 783.6 s | 543.0 s | 9,285 | 8,539 | 58.74 MB |
| Context GET, filter prototype | 330.6 s | 484.6 s | 373.3 s | 6,570 | 5,403 | 39.69 MB |

Preparation includes work before entering the backend and backend setup up to the method loop. Each row is one serial publish on a shared Apple M1; elapsed times varied substantially with machine load. The first pair isolates the application API choice. The last pair isolates the framework edit with identical application bytes and a control built with the same compiler, sources and project settings. The rebuilt control selected 11 more methods than the frozen context build. In the matched framework pair, preparation fell by 245.3 s and the machine-code section fell from 51.85 to 34.40 MB. [Timings, identities and per-method retention](get-retention-results.json)

Each executable served byte-identical HTML when the client requested HTML, JSON or XML. A POST to the home path returned 405 with `Allow: GET`, and the missing route returned 404. The prototype eliminated the filter pipeline, form binder, both form parsers, JSON request binder and XML input reader. The default JSON and text output formatters remain dispatch targets. XML output is still selected during preparation and stripped during native linking.

The [execution comparison](native-requests.md) measures the published executables and the full Shipping button flow separately.

## Root paths in the typed GET

The [form-only application](route-delta.md) returns an explicit HTML result. It has no body parameters, endpoint filters or XML registrations. Three paths explain why its native executable contains more than the HTML handler uses.

1. **Typed registration.** `MapGet` calls `RegisterHandler`, which constructs a `HandlerPlan` and stores its `Execute` delegate. `ExecuteWithArguments` can call the general binder. Its form-argument branch calls `HttpServerRequest.ReadForm`, whose reader handles both URL-encoded and multipart data. For this handler the registration plan has no parameters. The linker follows calls in the common binder before a registration plan exists. [Registration](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/WebApplication.rvn) · [Binder](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/HandlerPlan.rvn)
2. **Filter setup from server startup.** `RunAsync` calls `PrepareFilters` on every endpoint. That method can construct a `FilteredEndpoint`, whose `Execute` method calls `HandlerPlan.Bind` when a typed plan exists. A context-only endpoint uses a different branch at request time. This second route to the binder matters even when the application bypasses typed registration. [Startup hook](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/EndpointRegistration.rvn) · [Filter invocation](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/EndpointFilter.rvn)
3. **Formatter defaults, negotiation and interface validation.** The builder registers JSON input and JSON/text output services. The built-in result-mapping middleware can return a negotiated value, eventually calling `HttpFormatting.Write`. XML is opt-in. The built-in input/output charset checks nevertheless refer to the concrete XML formatter types through `typeof`. During selection, retained concrete types can supply implementations for verifying interface conformance. The executable dispatch table uses a narrower receiver inventory. In the typed GET report, the input table targets JSON, and the output table targets JSON and text. The report records both XML types as verified implementations. Their reader and writer bodies are selected even though neither is a target in those tables. Their method bodies call the XML serializer. A selected body does not imply the request ran it. [Defaults](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/WebApplicationBuilder.rvn) · [Input](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/HttpInputFormatting.rvn) · [Output](../../../../extensions/Neo.Web/src/Neo.Web/Neo/Web/HttpFormatting.rvn) · [Selector](../../../../runtime/codegen/src/selection.rs)

## Controlled changes

The context version uses the existing public API and the same result object:

```raven
app.MapContext("GET", "/", context => Home().ExecuteAsync(context))!
```

This works for the fixture because its handler takes no arguments, writes its own status, content type and body, and has no filter or endpoint metadata consumer. A typed handler with bound arguments, mapped return values or generated endpoint descriptions has a different contract.

To isolate the filter path, a separate [experimental framework patch](registered-filter-preparation.patch) binds the preparation callback when an endpoint receives its first filter. Startup invokes that callback in the same position in the endpoint loop. The original filter list, order, close-on-start check and pipeline construction remain in place. The trade-off is an extra optional callback on each endpoint. The experiment leaves JSON service defaults, XML opt-in, charset validation and native conformance checking intact.

## What survives the system linker

The macOS host link already uses `-Wl,-dead_strip`. The managed object has Mach-O `SUBSECTIONS_VIA_SYMBOLS`. Comparing the numbered `_neoclr_value_*` symbols in the typed GET object and executable shows that the compiler lowered 9,334 bodies and the final link kept 8,750. Of the 584 discarded bodies, 573 had entries in the selector report. Avoiding their native lowering could reduce publish work; the system linker already removed their code from the delivered executable.

The XML input and output formatter entry methods are among the discarded symbols. The XML body reader and multipart parser survive. Replaying only the final link with Apple's `-why_live` gives these reference paths, shown from caller to callee:

- `AsyncTaskMethodBuilder<T>.Start → AsyncStateMachine.MoveNext → XmlHttpInputFormatter state machine → XmlBodyBuffer.Read`
- `AsyncTaskMethodBuilder<T>.Start → AsyncStateMachine.MoveNext → HttpFormReader state machine → HttpFormReader.Multipart`
- `AsyncStateMachine.MoveNext → HttpFormatting state machine → HttpOutputFormatter.Write → JsonHttpOutputFormatter.Write`

These are linker references; they don't establish that handling the HTML request invoked these functions. They explain how a shared async dispatch entry can keep code in the executable even after the linker discards the original formatter entry.

## Compiler opportunity

For an ordinary typed GET, first separate the implementations required to *prove* conformance from the implementations a live receiver can actually call. Start with an audit of `AsyncStateMachine.MoveNext`. Seed its executable receiver set from entry, host, reflection, initializer and callback roots, then grow it as executable methods construct or publish state machines. Compare against generated dispatch tables and final link witnesses. Keep original-scope validation and its diagnostics. An audit would establish which method bodies can skip native lowering and which dispatch edges can disappear from the final image. The GET verb alone is insufficient evidence to trim request binding or registered formatters.

## Reproduction and behavior checks

Use the [form-only fixture and HTTP publish procedure](route-delta.md#how-to-reproduce-the-comparison). Keep the HTTP profile, 16 MiB heap, retention policy and complete module list fixed. For the context variant, replace only the route registration shown above. Rebuild an unchanged Neo.Web control and a patched Neo.Web from the same sources with the same Raven compiler, using the library project settings in [the framework validation script](../../../../scripts/validate-neo-web.py). Apply the patch with `git apply --unidiff-zero`. Build the application against each matching library, then substitute that library for Neo.Web in the publisher's module list. Use fresh publish directories and verify the resulting executables on separate loopback ports.

Run `python3 audit-get-retention.py WORK` on each publish directory. For a live-symbol witness, read the method's compiled index from the selection report and replay the recorded host link to a scratch output with `-Wl,-why_live,_neoclr_value_INDEX`. Resolve successive indices against that same report. Private body indices can change between builds.

The [FormBinding fixture](../../../../extensions/Neo.Web/test/FormBinding/Main.rvn) passed on the interpreter against the patched library. It checks filter ordering, argument replacement, short-circuiting, direct context handlers, closed registration, malformed and multipart forms, JSON input and OpenAPI. Native qualification here covers the GET-only application.
