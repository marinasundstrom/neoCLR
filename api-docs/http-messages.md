# HTTP message roles (development)

System.Web.Http separates client and server messages. The names describe ownership;
these types have independent contracts and implementations, without a common message
base. The client configures a request and receives a response. The server receives
a request and configures a response.

| Type | Role | Headers |
| --- | --- | --- |
| [HttpClientRequest](api/System/Web/Http/HttpClientRequest/index.html) | Outgoing client request | MutableHttpHeaderCollection |
| [HttpClientResponse](api/System/Web/Http/HttpClientResponse/index.html) | Incoming client response | HttpHeaderCollection |
| [HttpServerRequest](api/System/Web/Http/HttpServerRequest/index.html) | Incoming server request | HttpHeaderCollection |
| [HttpServerResponse](api/System/Web/Http/HttpServerResponse/index.html) | Outgoing server response | MutableHttpHeaderCollection |

Read-only received data can still be parsed, materialized or cached lazily. It also
permits body consumption and disposal. Read-only does not imply eager construction,
deep immutability of caller-supplied inputs, or thread safety. Outgoing mutation is
currently provided through header operations and role-specific configuration methods;
not every property has a setter.

## Client contracts

`HttpClientRequest.Create(method, urlOrUri[, content])` constructs a validated
request, returning Result with HttpError. Get, Head and Delete are method-specific
factories; Post, Put and Patch additionally accept content. Method, Host, Port,
Target and IsSecure describe the selected request destination; Version currently
reports HTTP/1.1. Content retains the selected HttpContent instance.

Headers supports validated Set, Append and Remove. Client-owned collections reject
transport/content-controlled fields. `WithHeader(name, value)` returns a separate
request with the replacement field; it shares content ownership with the original.
Disposing either content-sharing request affects that content for every alias.

`HttpClientResponse` exposes StatusCode, IsSuccessStatusCode (200–299), Version,
ReasonPhrase, Headers, Content and its optional associated Request. Non-success
status responses remain available to inspect. Its `(intOrStatusCode, headers,
content)` constructors support custom client handlers. It has no Respond or
SetHeader API. Body completion/disposal follows the selected client completion
option; see [body streams](http-body-streams.html).

## Server contracts

HttpServerRequest is supplied by HttpServer; it has no client URL factories,
WithHeader or request-encoding API. Method, Host, Port, Target, IsSecure and Version
describe the accepted request. Headers exposes received fields and Content owns the
request body. Read-only access does not prevent consuming or disposing the body.

HttpServerResponse has an empty OK constructor and `(intOrStatusCode, content)` and
`(intOrStatusCode, headers, content)` overloads. StatusCode, Version and Content expose
the response configuration. Respond selects status and optionally content; SetHeader
returns `Result<unit, HttpError>` and uses the mutable Headers contract. A previously
obtained header view stays attached across these changes. No client Request association
or received ReasonPhrase is carried on the server response. See [server lifetimes](http-server.html)
for commitment, cancellation, completion and shutdown rules.

All four types provide Dispose, GetHeaderValues and GetContentType. Dispose releases
owned content without draining it and is safe to repeat. GetHeaderValues returns an
independent case-insensitive multiple-value snapshot. GetContentType returns
`Result<Optional<MediaType>, HttpError>`: absent, one parsed value, or Protocol for
malformed/duplicate fields. These operations do not read the body. See the
[header reference](http-headers.html) for validation and allocation behavior.

## Migration and scope

Replace the provisional HttpRequest/HttpResponse names according to the caller's
role and rebuild dependent libraries together. HttpClient and HttpHandler use the
client pair; HttpServer, its HttpContext and Neo.Web use the server pair. Replace
concrete header constructors with HttpHeaderCollection.Empty, Snapshot(headers), or
MutableHttpHeaderCollection.Create(). The native API reference covers the full
surface; MediaType-returning methods remain absent from the legacy CLI facade only.

.NET separates [client request messages](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httprequestmessage?view=net-10.0)
from [ASP.NET Core request/response surfaces](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/use-http-context?view=aspnetcore-10.0).
ASP.NET Core permits middleware to modify incoming request values. neoCLR's
read-only received-message contract is a deliberate author-directed difference:
it protects the received view, but middleware rewriting will need an explicit
future adaptation contract rather than direct header mutation.
neoCLR deliberately names both pairs by role and separates read-only/mutable header
interfaces. Benefits are explicit ownership and room for specialized storage; costs
are additional public types and a breaking migration. HttpContent remains shared in
this slice, with server-specific body APIs open for later work. Deferred wrappers
can reduce allocations, but throughput improvements must be measured against direct
HttpServer handling; the API split alone establishes no speedup.

## Server-adapter request construction

Development (2026-11-14): `HttpServerRequest.Create(method: HttpMethod, target: string,
authority: string, headers: Sequence<HttpHeader>, content: HttpContent, secure: bool = false)`
returns `Result<HttpServerRequest, HttpError>`. This constructs an already-decoded
HTTP/1.1 request for alternative server adapters and in-process tests.

Target must be origin-form (beginning with `/`, no fragment). Existing authority/URI
validation and limits apply. Field names/values are validated and independently copied;
subsequent collection mutation does not affect the request. Content transfers to the
request only on success and is disposed with it. On failure the caller still owns
content. No content read occurs during construction. The method does not validate wire
framing or reconcile Host/framing headers with authority/content: the protocol adapter
must perform those checks before constructing an already-decoded request. Streaming
content uses the existing HttpContent contracts; construction does not imply buffering.

## HttpClient retries (development after Preview 20)

Set `HttpClient.MaxRetries` before the first send. The default is zero. Values
from 1 through 3 specify additional attempts. For example, with `MaxRetries = 2`,
a bodyless GET receiving two 503 responses can succeed on its third send.
The property follows the client's existing timeout configuration rules.

Only uppercase GET and HEAD with zero-length buffered content qualify. A 429
or 503 starts a wait of 100, 200 or 400 ms, according to the retry number.
A single valid Retry-After can extend that wait to five seconds. Both integer
seconds and HTTP dates are accepted, including the legacy HTTP date formats.
A longer wait, insufficient timeout budget, an invalid or repeated Retry-After,
or unavailable timer capacity returns the current response to the caller.
Transport and protocol failures retain their typed causes.

Attempts share the cancellation token and timeout. Caller cancellation or client
disposal interrupts backoff. Each attempt receives a fresh copy of the prepared
headers. A discarded response is disposed even in headers-only mode. The final
response and its content belong to the caller.

For application-defined policies, pass a `DelegatingHandler` to the HttpClient
constructor and forward the cancellation token to the inner handler. With built-in
retries enabled, the pipeline runs once per attempt. Leave `MaxRetries` at zero
when the handler owns retries so there is one attempt budget.

The [paired retry sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/retries)
runs a Neo.Web endpoint and an HttpClient over loopback. It verifies the requested
delay and shows both responses produced by one call to `client.Get`.

## Automatic cookies (development after Preview 20)

A default `HttpClient()` retains server-issued cookies in memory for subsequent
requests, including retries. Each default client owns its transport and cookie
store. Set `HttpSocketHandler.UseCookies = false` before the first send to handle
cookies manually. The handler then ignores Set-Cookie and sends only application
headers. To share sessions across handlers, assign the same container before use.

```raven
let sessions = CookieContainer()
let transport = HttpSocketHandler()
transport.CookieContainer = sessions
use client = HttpClient(transport)
```

The handler processes each Set-Cookie field when the final response headers
arrive. Host-only cookies stay on the issuing host. An explicit Domain can
include subdomains on DNS label boundaries. IP addresses require an exact match.
Path matching excludes the query and respects segment boundaries. Longer matching
paths precede shorter ones. Secure cookies require HTTPS. HttpOnly cookies are
available to the HTTP transport. Explicit Cookie headers precede stored cookies
in the outgoing field. The transport leaves the request's headers intact.

Max-Age takes precedence over Expires. A zero or negative age deletes the matching
name, domain and path. Expires accepts the three HTTP-date forms documented for
Retry-After. The store accepts fields up to 4096 bytes and holds 20 cookies per
domain and 300 overall, evicting the oldest stored entry at capacity. This first
slice covers in-memory HTTP sessions. Browser SameSite context, a public-suffix
list, persistence, legacy versioned cookies and a public cookie editing API
remain outside its scope.

[.NET handler defaults](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclienthandler.usecookies)
and [cookie domain matching](https://github.com/dotnet/runtime/blob/main/src/libraries/System.Net.Primitives/src/System/Net/Cookie.cs).
