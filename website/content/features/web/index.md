---
title: Web and HTTP
---
# Web and HTTP

For application composition, see [experimental Neo.Web hosting](/features/neo-web/)
and its [reference app](/cases/neo-web/). The HTTP APIs below remain independently usable.

Raven client and server applications exchange UTF-8 content through neoCLR TCP sockets,
with DNS on the client. HttpClient, HttpServer, request/response types, content and
handlers live in System.Web.Http. Use async functions and `await` for application
control flow; handlers and completion adapters can still use callbacks.

> **Preview availability** — Use a matching development toolchain.

[Native compilation](../native-compilation/)
explains supported hosts and execution modes.

## Serve a Markdown page

Field Notes serves `pages/index.md` at `/`. Here is its home page source:

```markdown
{{FIELD_NOTES_INDEX}}
```

The title appears in the browser tab and as the page’s main heading. Under
**Recent posts**, the visitor sees a bulleted link to **A walk before breakfast**.
Following it opens `/field-notes`, which renders `pages/field-notes.md`.
Neo.Web serves the stylesheet from `pages/public`. A missing page returns 404.

> **Preview availability** — This example requires a development SDK with `System.Web.Markdown` and `System.Data.Yaml`.

The renderer writes the page body
through `HtmlWriter`, which escapes text and attributes.
[Open the Field Notes sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/html)
or see the [Markdown rendering API](/docs/neo-web.html#rendering-markdown-development).

## Retrying an outbound request

> **Preview availability** — Client retries require a build newer than Preview 20.

HttpClient can retry bodyless GET and HEAD requests.
Set `client.MaxRetries = 2` before sending to allow up to three attempts.
On a 429 or 503, the client waits between attempts and honors Retry-After within
its budget. The [client retry reference](/docs/http-messages.html#httpclient-retries-development-after-preview-20)
covers cancellation and the final response.

In the [paired Neo.Web and HttpClient sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/retries),
the first GET to `/report` returns 503 with `Retry-After: 1`. The client waits
one second and sends a second GET. The endpoint returns 200 with the report.

## HttpServer: serve concurrent requests

Use `HttpServer.Serve(handler)` as the main API for HTTP web applications. After
listening, pass a context callback that configures the response:

```raven
{{HTTP_SERVE_CONTEXT_SAMPLE}}
```

The callback runs after request headers, before the body is read in full. Read
`context.Request.Content` asynchronously only when needed; unread bodies are
abandoned when the exchange closes.

Its signature is `(HttpContext) -> Task<Result<unit, HttpError>>`. Serve sends the
configured response after the handler succeeds, and owns completion and cleanup.
The handler must not call Complete or retain the context after returning.
The response-returning variant,
`(HttpServerRequest) -> Task<Result<HttpServerResponse, HttpError>>`, remains available.
The server admits up to 16 exchanges. While one handler awaits I/O, another request can advance.

> **Preview availability** — Accept recovery requires a build newer than Preview 20.

A peer that disconnects during accept leaves the
listener available to other clients. When socket capacity runs out, the server
pauses acceptance while existing requests continue. A queued client can receive
its response on the original connection once capacity returns. See the
[accept recovery policy](/docs/http-server.html#server-managed-callbacks).

Awaiting the task returned by `Serve` in async Main waits for **server lifetime**;
it does not serialize requests. Alternatively, retain that task while coordinating
shutdown, call `Close`, then await it and handle its Result. Shutdown closes
connections and joins started handlers; handlers must settle cooperatively.

Concurrency does not imply a thread per request. Blocking synchronous handler code
blocks the cooperative dispatcher, and omitting `await` does not offload work to a
thread. `Accept`/`AcceptHeaders` and `ServeOne` remain lower-level options: callers
must manage bounded concurrency and cleanup if they use them to build a server.
Awaiting context acquisition is fine; awaiting all processing before accepting the
next context makes a loop sequential.

[Download the context callback sample](/samples/http-context-serve.zip).
See the [server lifetime reference](/docs/http-server.html) and
[server application walkthrough](/cases/http-server/) for ownership and examples.

## HttpClient: call an HTTP service

Use HttpClient on its own to call a service. This example sets a base address and
an Accept header, then fetches a UTF-8 greeting with cancellation support:

```raven
{{HTTP_CLIENT_OVERVIEW_SAMPLE}}
```

Calling `GreetingClient().Read("http://localhost:8080/", token)` requests
`http://localhost:8080/greeting`. It returns a Task containing either the response
text or a structured HttpError. `GetString` rejects non-success statuses and
invalid UTF-8. Acknowledged cancellation cancels the task instead of returning an
HTTP error. Use `CancellationToken.None` when no cancellation is needed.

An async entry point awaits the operation and handles its Result:

```raven
{{HTTP_CLIENT_MAIN_SAMPLE}}
```

### What the client offers

| Need | API and behavior |
| --- | --- |
| Send a request | Get, Head, Post, Put, Patch and Delete; Send accepts a prepared HttpClientRequest |
| Inspect a response | Get returns HttpClientResponse with status, headers, content and its associated request; non-2xx responses remain available to inspect |
| Read text | GetString checks the status and decodes a buffered UTF-8 body |
| Exchange JSON | `GetFromJson<T>` reads a successful JSON response; `PostAsJson` serializes a model and returns the response for explicit status/body handling |
| Set addresses and headers | String or Uri addresses, optional BaseUri, DefaultRequestHeaders and per-request WithHeader |
| Cancel work | Token overloads cover lookup, connection and transfer |
| Customize sending | HttpHandler supports forwarding behavior and replacement transports for tests |
| Upload content | Buffered bytes/text or a known-length InputStream source with explicit ownership |
| Stream incoming content | Send with ResponseHeadersRead; read Content.TryGetStream and dispose the response |

Import `System.Web.Http.Json.*` for JSON helpers. These are bounded experimental
HTTP/1.1 APIs. HTTPS uses explicit trust/credentials and managed SslStream; connection pooling and HTTP/2/3 remain unsupported. See the [TLS reference](/docs/ssl-streams.html) and limits below.

[Download the general client example and verifier](/samples/http-client.zip).
`Overview.rvn` contains the full program. With a matching runtime bundle and SDK,
run the verifier from the extracted directory:

```sh
python3 verify.py --overview --case "fragmented UTF-8" \
  --toolchain-root /absolute/path/to/runtime-with-raven-sdk \
  --runner /absolute/path/to/runtime-with-raven-sdk/tools/http-runner
```

It starts an independent local service, verifies the Accept header and runs the
client against a fragmented response. The program prints `HTTP 200` and `Café 🌍`.

## Case: Building a Http server app

A report service accepts a station report and returns `{"accepted":true}`. Its
server reads the model and constructs an acknowledgement:

```raven
{{HTTP_NESTED_READ_SAMPLE}}
```

The client fetches a report from the service, submits it, and reads the reply:

```raven
{{HTTP_MAPPED_CLIENT_SAMPLE}}
```

The server's POST handler uses the first operation to respond with 201; malformed
reports receive 400. `ReadReply` checks the response status and reads its JSON.
The full case includes the nested station model.

[Case: Building a Http server app →](/cases/http-server/)
The walkthrough includes the shared models, routing, client connection setup,
complete projects, run instructions and expected responses.

<a id="streaming-bodies--development"></a>

## Streaming bodies

`Send(request, HttpCompletionOption.ResponseHeadersRead)` returns after final
response headers. `HttpServer.AcceptHeaders()` does the same for incoming requests.
Use `Content.TryGetStream()` to consume their bytes on demand. The shared reader
retains a bounded transport block, including read-ahead from header parsing.
> **Preview availability** — The following transfer behavior applies to builds newer than Preview 16.

The server reduces response copying and uses larger
bounded transfers; buffered responses still preserve their snapshot semantics.

Both client uploads and server responses accept known-length `HttpStreamContent.Create`
sources. Default client Get/Send buffer incoming bodies; server Serve/Accept/ServeOne dispatch after headers, so the JSON showcase
continues to use its existing content helpers. Incoming streaming works with fixed
and chunked framing, plus close-delimited client responses; unknown-length outgoing
bodies are still unsupported.

[Body ownership, cancellation and limits](/docs/http-body-streams.html)

> **Preview availability** — Streaming requires a build newer than Preview 14. It has been verified locally on the macOS interpreter, JIT and AOT. Windows and TLS streaming checks remain open.

## Customize requests

Use `HttpClientRequest`, headers and content when a convenience method is not enough.
`Send` returns the response even for non-success status codes; `GetString` and
`GetFromJson<T>` check success before decoding. Method values allow custom names.

Derive from `DelegatingHandler` to observe or modify an exchange, then await
`base.Send(request, cancellationToken)`. The handler pipeline can also replace
transport for tests. It owns its inner handlers and freezes after sending begins.

[HTTP API and handler contracts](/docs/api/System/Web/Http/index.html) ·
[HttpClient](xref:System.Web.Http.HttpClient)

<a id="own-an-http-exchange"></a>

## Own the exchange

Dispose clients when finished. Default calls buffer responses; headers-first calls
transfer a body stream that the response owns. Dispose streaming responses as well. On the server,
`Serve` owns response and connection cleanup. When using `Accept` directly,
complete or dispose each request context so its connection is closed. Use async `InputStream`/`OutputStream`
operations for transfer and explicit encoding when converting bytes to text.

`HttpClient.Timeout` sets one cooperative budget across the handler pipeline,
lookup, connection and response completion. It defaults to 100 seconds. Expiry
requests cancellation and waits for cleanup; handlers that ignore cancellation
cannot be forcibly interrupted. Transport phases have their own bounds.

## HTTPS and current limits

HTTPS uses explicit certificate credentials and trust through managed
`SslStream`. Supported HTTPS/JSON workloads include certificate rejection,
deadlines and cancellation on macOS ARM64 and Windows x64. Backend coverage
depends on the matching build kit. See the
[TLS guide](/docs/ssl-streams.html) for setup and
[release availability](/try/#development) for matching tools.
SQL transport has separate limitations; HTTP TLS support does not imply SQL TLS.

HTTP/1.1 responses support fixed-length, chunked and connection-close framing.
The server buffers a request and closes its connection after the exchange. Connection
pooling, redirects, HTTP/2/3 and WebSocket upgrades are not implemented.

Bodies, headers, URLs and JSON documents have separate size limits. Supported
admission bounds are not a throughput guarantee; use the [HTTP API reference](/docs/api/System/Web/Http/index.html)
for exact limits and error behavior.

<a id="json-dom"></a>

JSON can be represented as typed models or explicit JsonValue nodes. Serialization also supports public nongeneric record structs and nested class/record
properties, with matching interpreter, JIT and AOT behavior. Record deserialization
remains unsupported. See the
[JSON guide](/docs/json.html) for nested values, collection mapping and limits.

## Read further

- [Build the HTTP server case](/cases/http-server/) — models, routes and client calls.
- [SQL databases](/features/sql/) — query and map application data.
- [TCP networking](/features/networking/) — lower-level socket operations.
- [HTTP benchmarks](/benchmarks/http/) — workload matrix and measurement status.


<a id="memory-view-integration-in-development"></a>

## Copy a response body

Use `HttpContent.CopyTo` to transfer a buffered or streaming body into an
`OutputStream`. It waits for each destination write before reading more data.
Dispose the response after the copy completes.
[Body ownership and streaming limits](/docs/http-body-streams.html).

<a id="message-version-and-ownership-development"></a>

### Message version and ownership

Requests and responses expose `Version.Major` and `Version.Minor` without creating
version strings. The current transport supports HTTP/1.1 only. Both messages are
disposable: client callers own their messages, while the server context owns its
request and response. Disposal does not read an unread body; borrowed streams
honor `leaveOpen`. See [content ownership](/docs/http-body-streams.html).

Client responses expose `StatusCode`, `IsSuccessStatusCode`, `Version` and
`ReasonPhrase`. The reason text is descriptive; success uses the numeric status.
Custom HTTP/1.1 phrases are decoded only when read, without consuming body data.

`HttpVersion` now implements `EquatableTo<HttpVersion>` and matching
Object equality/hash overrides. Typed and boxed values compare both protocol
components, and ToString consistently formats major.minor. This also applies to
versions obtained from requests and responses; supported transport protocols remain
unchanged. Hashes are execution-local and do not indicate protocol support.

<a id="media-types-development"></a>

## Media types

HTTP content accepts a structured `MediaType`, with predefined values such as
`MediaTypes.Application.Json` and `MediaTypes.Text.Plain`. Custom types and quoted
parameters can be parsed with `MediaType.Parse`; `WithParameter` returns a modified
value without mutating the original. Presets, formatted strings and hashes are
cached, and parameter views do not copy their contents on access.

`HttpClientRequest.GetContentType()` and `HttpClientResponse.GetContentType()` distinguish absent
headers from malformed or duplicate Content-Type fields. Typed content retains its
media type; string content still encodes UTF-8 and rejects a conflicting charset.
Media types describe content; they do not select serializers or add multipart or
Accept negotiation support. Outbound legacy string metadata now receives full media
type syntax validation before sending. The parser allows up to 32 KiB and 100
parameters; existing transport ASCII-header limits still apply.

The executable fixtures in
[media type validation](https://github.com/marinasundstrom/neoCLR/tree/main/docs/experiments/media-types)
exercise typed content against independent HTTP peers. Browse the
[HTTP API reference](/docs/api/System/Web/Http/index.html) for type/member contracts.

<a id="header-collections-development"></a>

## Header collections

`request.Headers` and `response.Headers` expose `HttpHeaderCollection`. Read all
values with `headers[HttpHeaderNames.ContentType]`, check presence with `Contains`,
or use `GetSingle` and `GetContentType` to distinguish missing fields from invalid
or duplicate values. The existing canonical name catalog is public.
Stable collections with at least 12 fields index repeated name lookups while
preserving wire order. A view over caller-owned headers continues to observe edits.

The read-only domain view hides compact parsed name/value storage. Named lookup
reads it directly, while positional access or iteration materializes `HttpHeader`
entries on demand. Message mutation and ownership contracts remain unchanged.
WebDemo's cache middleware uses this API for its credential and cache-control checks.
See the [API contract](/docs/http-headers.html) for errors, snapshots and allocation tradeoffs.

<a id="independent-client-and-server-messages-development"></a>

### Independent client and server messages

The client uses `HttpClientRequest` and `HttpClientResponse`; the server uses
`HttpServerRequest` and `HttpServerResponse`. They have independent contracts and
implementations. Incoming headers expose the read-only `HttpHeaderCollection`
interface; outgoing headers expose `MutableHttpHeaderCollection`. Both share the
existing `HttpHeaderNames` catalog. Use `HttpHeaderCollection.Empty` for no fields.

This separation permits role-specific body storage and allocation work without
requiring matching client/server APIs. Both currently retain `HttpContent`; a
server-specific body API remains future work. The split alone is not a measured
performance gain. See the [header contract](/docs/http-headers.html).

<a id="client-cookies-development-after-preview-20"></a>

## Client cookies

> **Preview availability** — Client cookies require a build newer than Preview 20.

HttpClient keeps server-issued cookies between requests. Each default client has
its own store. Configure HttpSocketHandler before use to disable automatic cookies
or share a CookieContainer with another client. See the [cookie reference](/docs/http-messages.html#automatic-cookies-development-after-preview-20).
