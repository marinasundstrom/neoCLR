# Neo.Web server providers — development slice, 2026-11-14

The author requested a replaceable, DI-selected HTTP server, with HttpServer as the
default implementation. The intended analogy is deployment-specific server selection
(such as Kestrel versus IIS), not an implementation of IIS. Subsequent clarification
requires testing the actual Neo.Web pipeline without running an HTTP listener.

## Boundary

A WebServer receives the application handler:

```raven
(HttpServerRequest, HttpServerResponse, CancellationToken) -> Task<Result<unit, HttpError>>
```

The provider receives/constructs a request, provides its response destination and
request-abort token, invokes the handler, waits for completion, and delivers the
response. It owns message/transport resources through completion. Neo.Web creates
and disposes the request scope, performs routing and middleware, invokes mapped
endpoints, and sanitizes application failures into responses. The handler is one
entry into the existing endpoint pipeline, not a second routing system.

The minimal server lifecycle comprises Validate, Serve, Stop and Dispose. Validate
checks captured startup settings at Build without opening a listener. Serve returns
the joined lifetime, preserving Neo.Web's existing lifetime model. Stop initiates
shutdown; the application awaits Serve before disposing DI. Cancellation must join
started callbacks before cancelling the lifetime task. No dispatch occurs after
completion. Providers serialize managed callbacks on the runtime owner queue.
WebServerPort is an optional capability; non-TCP/in-process providers need not expose
a port. No feature dictionary or generic host/Startup layer is introduced.

Build resolves WebServer and invokes its validation. The default factory is registered
with TryAdd after application registrations, so an explicit replacement is preserved
and the default adapter/options are not instantiated. HttpWebServer consumes
Options<WebServerOptions>, captures Address/Port/Backlog, and wraps HttpServer's
listener, Serve and Close. Custom implementations can consume their own options.
DI owns factory-created providers; supplied instances remain caller-owned.

HttpServerRequest.Create supplies a public construction boundary for already-decoded
requests. It checks target/authority and header syntax, copies headers and transfers
content ownership only on success. It does not replace wire parsing/framing or make
untrusted raw input safe without a protocol decoder. The current request model is
HTTP/1.1; new protocol capabilities require qualification independently.

## Primary-source comparison and tradeoffs

[ASP.NET Core IServer](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Hosting/Server.Abstractions/src/IServer.cs)
separates server lifetime from application processing, with a generic application
adapter and feature collection. Neo.Web retains that separation and DI selection,
using existing HTTP message types and a Raven function contract. It does not copy
the generic hosting machinery. Validate keeps recoverable startup errors at Build;
Serve/Stop preserve the existing joined task instead of .NET's separate startup and
shutdown tasks. The cost is no separate asynchronous readiness notification in this
slice. A future readiness capability should not be inferred from a returned Serve task.

[ASGI](https://asgi.readthedocs.io/en/stable/specs/main.html) similarly separates the
protocol server from the invoked application and makes request/connection lifetimes
explicit. Neo's current typed request/response boundary is intentionally narrower
than ASGI's streaming protocol event model. HTTP/2/3, WebSockets, multiple listener
addresses and production external-host adapters are gaps, not restrictions intended
for every future provider. This change promises substitution at the existing HTTP
message/lifecycle boundary, not automatic compatibility with all server technologies.

The in-process test implementation belongs to the test project. It dispatches requests
directly to Neo.Web, checking response status/headers, route values, middleware order,
scoped-service lifetime, cancellation and stop/join behavior. It also verifies that
replacing the provider bypasses invalid default-server options. Real HTTP regression
checks qualify the default adapter separately. No performance improvement is claimed.
