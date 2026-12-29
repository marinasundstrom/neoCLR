# Neo.Web framework tests

## Choose what the test should exercise

| Test level | Shipping example | What the test covers |
| --- | --- | --- |
| Invoke the handler directly | Pass a parcel weight, destination and a fake rate service to a quote handler. Assert the returned price or error. | Handler decisions and interactions with the supplied services. The call bypasses routing, binding, filters and response serialization. |
| Send a request through the in-process server | POST a URL-encoded weight and destination, then check the response status and rendered quote. | The configured application pipeline, including middleware, endpoint filters, DI, binding and result mapping. Use [the in-process client](#exercise-the-pipeline-with-httpclient) to exercise the client API without allocating a socket or port. |
| Run a listening web server | Start the shipping app on a loopback port and submit the form from a browser. | The client and server communicating over HTTP. Use a listener when the assertion depends on wire framing, streaming, disconnects or TLS. A browser can also verify that the form submits and the page renders. |

Choose the lowest level that includes the behavior under test. Database coverage
is a separate choice: an in-process request can use real PostgreSQL, and a
listening server can use a fake rate service.


`Neo.Web.Tests` is a separate executable test project using `NeoClr.Testing` and
referencing the matching development bundle's `Neo.Web` assembly. It verifies
public framework behavior: builder ownership, route registration, generic binding,
closed typed results, function/typed middleware ordering, lazy scoped activation,
request scopes across await, response status and shutdown.
The exhaustive `Results` match is compiled against the imported framework API.

Run it with the repository's `scripts/validate-neo-web.py` harness. HTTP integration
checks use real loopback connections; result-contract checks need no listener.
Sample application behavior belongs separately in
[`samples/web/test/WebDemo.Tests`](../../../samples/web/test/WebDemo.Tests).
No separate Neo.Web testing framework is introduced.

The binding follow-up adds registration rejection for conflicting/multiple body
sources, nonactivating service probing (including a keyed-only negative control),
framework-parameter identity, and header replacement/injection rejection. The
external WebDemo HTTP consumer additionally covers query conversion/UTF-8 errors,
JSON DTO/scalar bodies, 400/415 failures and the application response-cache example.

Result mapping added three in-process contracts to the then 15-test framework consumer:
raw/scalar/unit/null and nested standard outcomes; exact type/method mapper
precedence, domain-object response headers, scoped ownership across asynchronous
mapping/execution and outer middleware ordering; and activation/failure/cancellation
cleanup. The download object also exercises runtime-type selection when its declared
return type is Object. The live sample verifies the resulting download header.

The output-negotiation contract adds Accept quality/specificity, repeated fields,
quoted parameters, wildcard exclusions, explicit ContentType conflicts, 400/406,
manual HTML/bodyless bypass, Vary preservation, scoped formatter lifetime, missing
services, content-type mismatches and cancellation. The XML fixture only serializes
integers. [Evidence](../../../docs/validation/web-formatting-20261210/README.md).

The separate `StaticFiles` loopback fixture runs a server followed by a fallback
middleware. Build its project against the development bundle, then invoke
`python3 StaticFiles/verify.py <neoCLR run command ending in -->`. The driver
creates a disposable public directory and checks exact binary bytes, HEAD,
content types, missing files, unsupported methods and path handling.

[FormBinding](FormBinding/Main.rvn) is an in-process consumer of the public
endpoint binder. Its upload handler accepts a parsed form, a named file, all
uploaded files and a named integer field. The fixture checks the resulting
response, registration conflicts, 400 and 415 responses, and the OpenAPI
request body. Pass `--reflection-roots FormBinding/reflection.json` when
running the compiled fixture on the JIT.

The `Authentication` executable runs an in-process app with a deterministic
handler registered through DI. It checks all three authentication outcomes
across successive requests, including that an earlier user does not leak.

The same fixture explicitly registers a test-only HTTP Basic handler on a second
in-process app. It verifies the 401 challenge, malformed and duplicate headers,
wrong credentials, and a valid UTF-8 password containing a colon. Only the test
verifier knows the fixture credentials. No listener or shipping endpoint uses
them. A network deployment of Basic requires HTTPS because Base64 credentials
are reversible. [HTTP Basic specification](https://www.rfc-editor.org/rfc/rfc7617.html)

### Exercise the pipeline with HttpClient

Register an `InProcessServer` as `WebServer` before building the test app.
Start the app, then create a client from that same server:

```raven
let lifetime = app.RunAsync()
use client = server.CreateClient()
use response = (await client.Get("/who"))!
let text = (await HttpStringContent.Read(response.Content))!
app.Stop()
(await lifetime)!
```

The client resolves relative URLs against `http://test.local/`. Its terminal
`HttpHandler` dispatches directly to the running application's middleware,
routing, binding and result mapping. The authentication fixture exercises 401
challenges, repeated headers, UTF-8 JSON content and a query value this way.
Caller cancellation reaches `HttpContext.RequestAborted` on an in-flight request.
The fixture also disposes one client and uses a second client against the same
app. The app owns the server lifetime.

This is a buffered test transport. Request and response bodies each fit in the
64 KiB memory stream. Keep socket tests for HTTP wire framing, TLS, disconnects,
streaming backpressure and real network timings. Direct `server.Send` remains
available for tests that need server-side request objects. [ASP.NET Core TestServer](https://learn.microsoft.com/en-us/aspnet/core/test/middleware)
