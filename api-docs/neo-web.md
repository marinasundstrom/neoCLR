---
title: Experimental Neo.Web hosting
---
# Experimental Neo.Web hosting

Neo.Web is an experimental web framework built on top of
`System.Web.Http.HttpServer`, available as an optional development extension.
It is not part of published Preview 19.
Its API is provisional. It composes the existing extension services and HttpServer;
generic handlers use the structural `func` contract. The follow-on implementation
is under qualification; matching runtime and metadata-library changes are required; the stable Raven-main
compiler source is unchanged. Hosting types are in `Neo.Web`; response contracts and outcomes are in
`Neo.Web.Http`. Both modules belong to the `Neo.Web.dll` assembly.

## Static files (development)

`WebApplication.UseStaticFiles(directory: string) -> Result<WebApplication, WebError>` registers middleware at the current position in the pipeline. For example, `app.UseStaticFiles("public")!` serves `public/images/logo.png` at `/images/logo.png`. Relative directories resolve against the process working directory. An empty directory argument returns `InvalidOptions`. Registration after startup or disposal returns `InvalidState`.

GET returns the file bytes. HEAD sends the same content type and byte length with an empty body. A query string does not affect the lookup. Supported extensions are HTML/HTM, CSS, JS, TXT, JSON, SVG, PNG, JPG/JPEG and GIF, matched case-insensitively. Missing files, directories, unknown extensions and other HTTP methods pass to the next stage. This follows the middleware ordering and known-content-type approach of [ASP.NET Core static files](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/static-files).

Supply a directory whose **entire contents are public**, including any symbolic-link targets. Use a publisher-controlled tree. Paths may contain ASCII letters, digits, hyphens, underscores and interior periods. Empty segments, leading or trailing periods and percent escapes fall through. GET streams the file once using its byte length at open. HEAD reads metadata only. Both return a weak ETag derived from length and modification time, and a Last-Modified date in GMT. A matching If-None-Match (including a wildcard) returns 304 with both validators and no body. In the absence of If-None-Match, a valid If-Modified-Since can also return 304. Oversized files and failures before the response starts produce 500. Publish edits by replacing the file atomically so an in-flight response can finish reading its open version. Range requests receive the complete representation. Directory indexes are unsupported.

## Request localization (development after Preview 20)

`WebApplication.UseRequestLocalization(defaultCulture: Culture, defaultUILanguage: Language, supportedCultures: Culture[], supportedUILanguages: Language[]) -> Result<WebApplication, WebError>` registers a stage before handlers or middleware that need the selection. Registration after startup or disposal returns `WebError.InvalidState`. The stage snapshots both arrays. Each default is itself supported, so an empty array selects just that default.

| HttpContext member | Value |
| --- | --- |
| `Culture: System.Globalization.Culture` | Formatting conventions for this request. Initially invariant. |
| `UILanguage: System.Globalization.Language` | Language for application messages. Initially undetermined. |

The stage reads every `Accept-Language` field in wire order and selects the two values independently. For a given candidate, an exact tag takes precedence over a language prefix and then a wildcard. A positive regional preference can also match its configured parent language. Among eligible candidates, higher quality wins, followed by match specificity, wire order, and registration order (default first). A zero weight excludes the matching candidate from negotiation. If nothing qualifies, the application serves its default. Missing headers have the same default. Malformed members are skipped. Beyond 128 comma-separated members or 32768 field-value bytes, the stage uses both defaults.

Localized responses include `Accept-Language` in `Vary`, preserving existing tokens and `*`. Endpoints can set `Content-Language` when they know their response's intended audience. Pass `context.Culture` to a formatter and use `context.UILanguage` for message selection. The sample formats the same `HumanizedInstant` and `HumanizedDuration` with that culture and the selected catalogue’s template. At `/inbox?count=1`, the handler takes the integer query parameter and the selected catalogue supplies both the file noun forms and the `digits` or `words` placeholder for a `HumanizedQuantity`. At `/inbox.json?count=1`, the JSON formatter writes the integer `count` and string `label`. The selected language changes only the label in the response body. [Working sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/localization)

## Middleware

`Middleware` is an interface with one member:

```raven
func InvokeAsync(context: HttpContext,
    next: RequestDelegate) -> Task<Result<unit, WebError>>
```

Await `next(context)` at most once, or return to short-circuit. Register the
implementation with `builder.Services` before `Build()`, then call
`app.UseMiddleware<Implementation>()`. Registration adds an adapter without
creating the service. Each reached request resolves it through `context.Services`;
DI controls singleton/scoped/transient lifetime and ownership. The scope remains
alive until the outermost middleware settles. Missing services or recoverable
activation errors become the existing sanitized HTTP 500 response. Constructor
activation requires a publicly visible implementation and public constructor, and
needs constructor reflection retention in native/JIT deployments, as
shown by WebDemo's project retention file. There is no implicit service registration
or separate middleware factory service. Function middleware passed to `Use` keeps
its caller-owned captures and uses the same pipeline contract.

## WebApplicationBuilder

Create with `WebApplication.CreateBuilder(environmentName: string? = null)` or the matching constructor.

| Member | Contract |
| --- | --- |
| `Formatting: HttpFormattingOptions` | Output representation registration; Build freezes it. See negotiated output formatting below. |
| `Services: ServiceCollection` | Mutable registrations, snapshotted at Build. Supplied instances stay caller-owned. |
| `Configuration: ConfigurationBuilder` | Default TOML/environment sources plus explicit overrides; Build creates an owned root. |
| `Logging: LoggerFactory` | Builder-owned default factory, Information threshold and no providers. Use AddConsole from Neo.Logging. |
| `Build() -> Result<WebApplication, WebError>` | Consumes the builder on the first attempt, validates options, builds configuration and services, and transfers owned resources on success. Opens no socket. |
| `Dispose()` | Idempotent; releases default logging unless transferred to an application. |

Configuration and LoggerFactory DI registrations preserve explicit overrides. An
externally supplied factory remains externally owned; the default builder factory
is still owned and disposed by the builder/application. Configuration provider Load
faults retain their terminal behavior; they are not converted to WebError. After
Build fails, use another builder. Options mutation after Build does not change the
application's listener options or service registry.

## WebServerOptions

Development (2026-11-14): the builder registers `Options<WebServerOptions>` and
binds the `Server` configuration section through Neo.Options.Configuration. JSON,
environment variables and other registered providers use the normal configuration
precedence. Defaults are `Address: string = "127.0.0.1"`, `Port: int = 5000`, and
`Backlog: int = 128`. Port zero requests an ephemeral port.

```json
{
  "Server": { "Address": "127.0.0.1", "Port": 8080, "Backlog": 128 }
}
```

`ServiceCollection.ConfigureWebServer(configure: (WebServerOptions) -> Void)` returns
`Result<unit, InvalidServiceRegistrationError>` and appends an options callback. Call it through the
existing builder's Services before Build. Callbacks run in registration order after
configuration binding, so code can override settings. This is the same options/DI
mechanism as application features, with no separate web-host or startup abstraction.
The tested WebDemo uses it for an explicit port argument:

```raven
_ = builder.Services.ConfigureWebServer(options => { options.Port = port })!
```

Build resolves the selected `WebServer` and calls Validate. The default HttpWebServer
adapter resolves `Options<WebServerOptions>`, validates and captures its three primitives. It returns `WebError.InvalidOptions` for malformed
integers, overflow, empty/NUL addresses, a port outside 0–65535 or nonpositive backlog.
A malformed configured integer is rejected even if a subsequent callback assigns
that field. Callback terminal faults retain their existing contract. Resolution
failures become `WebError.Services`. Registration and build failures retain their original causes in `WebError.ServiceRegistration` and `WebError.ServiceBuild`; owned resources are released on failure.
Other address/listener failures are reported by RunAsync. HttpServer's other transport
settings remain at their current defaults.

The running listener is a startup snapshot: later configuration reloads or options
object mutations do not change its address, port or backlog. An explicitly resolved
OptionsMonitor can expose current configuration for inspection, but does not rebind
the listener or imply every reloaded combination is a valid running-server setting.
Changing the listener requires a new application. Endpoints continue to be mapped
through WebApplication and served by this transport; no ASP.NET Core legacy hosting
pipeline is introduced.

Breaking migration: replace `builder.Server.Port = value` with
`builder.Services.ConfigureWebServer(options => { options.Port = value })!`.
The mutable `WebApplicationBuilder.Server` property is removed. Inspect startup
settings through `app.Services.GetRequiredService<Options<WebServerOptions>>()!.Value`.
This requires Neo.Options and its Configuration adapter in the development bundle.

## Server providers (development, 2026-11-14)

`WebServer` is the DI-selected provider of HTTP requests to Neo.Web's endpoint pipeline.
It extends Disposable and exposes:

| Member | Contract |
| --- | --- |
| `Validate() -> Result<unit, WebError>` | Called during Build. Validate captured startup settings without starting transport or dispatching requests. |
| `Serve(endpoint, cancellationToken = default) -> Task<Result<unit, WebError>>` | Invoke the endpoint pipeline for requests and return a joined server lifetime. The callback type is `(HttpServerRequest, HttpServerResponse, CancellationToken) -> Task<Result<unit, HttpError>>`. |
| `Stop()` | Immediately signal shutdown, stop new dispatch and request cancellation of active requests. Await Serve to join all callbacks. Idempotent; no effect before serving. |
| `Dispose()` | Release provider resources after the lifetime completes. Active disposal is outside the supported contract and faults in the default provider. |

Each callback borrows request, response and request-abort token until its task settles.
The provider owns protocol parsing, transport, message cleanup and response delivery.
Neo.Web owns routing, middleware, endpoint invocation, scoped DI and sanitized error
responses. Normal completion does not cancel a request token. Caller cancellation
cancels Serve only after every started callback settles. Stop without caller cancellation
completes normally. Each provider instance serves one application; access is serialized.

`HttpWebServer(options: Options<WebServerOptions>)` is the default implementation.
It captures settings at construction, validates at Build, opens HttpServer only on
Serve, and closes/releases its listener on all completion paths. Build registers its
factory with TryAdd only if WebServer is unregistered. A replacement therefore does
not resolve or validate HttpWebServer's options. Factory-created providers are owned
by DI; instance registrations remain caller-owned.

The tested in-process provider is registered through the ordinary DI API:

```raven
_ = builder.Services.AddSingleton<WebServer>(provider => Ok(server))!
```

There is no transport-specific context in this boundary. Implementations can construct
requests with [HttpServerRequest.Create](http-messages.md#server-adapter-request-construction),
provide an HttpServerResponse and cancellation token, and invoke the supplied pipeline
without sockets. The [test provider](https://github.com/marinasundstrom/neoCLR/blob/main/extensions/Neo.Web/test/Neo.Web.Tests/ServerProviderTests.rvn)
exercises the same routing and request scopes as real HTTP.

`WebServerPort.GetLocalPort() -> Result<int, WebError>` is an optional capability.
HttpWebServer supports it while serving; WebApplication.GetLocalPort returns
InvalidState when the selected provider does not expose a local port or is not running.
Other servers need not implement a meaningless TCP-port member. Richer addressing,
readiness, additional protocols and IIS/external-host implementations remain future work.

## WebApplication

| Member | Contract |
| --- | --- |
| `CreateBuilder() -> WebApplicationBuilder` | Static factory with the defaults above. |
| `Services: ServiceProvider` | Root provider; resolve scoped services through request context instead. |
| `Configuration: ConfigurationRoot` | Application-owned live root. |
| `MapGroup(prefix: string) -> Result<RouteGroup, RouteGroupRegistrationError>` | Validate a shared absolute prefix and create a [registration group](#route-groups-development). |
| `MapOpenApi(pattern: string = "/openapi/v1.json", apiVersion: string? = null) -> Result<EndpointBuilder, WebError>` | [Serve a document](#openapi-development) after AddOpenApi. |
| `GenerateOpenApi(title: string, version: string, apiVersion: string? = null) -> Result<string, WebError>` | [Export the current document](#openapi-development) without starting the listener. |
| `GetEndpoints() -> Sequence<EndpointDescriptor>` | [Snapshot of mapped endpoints and their handler contracts](#endpoint-discovery-development), in registration order. |
| `MapContext(method: string, pattern: string, handler: RequestDelegate) -> Result<EndpointBuilder, WebError>` | Registers one callback atomically; invalid method/pattern, ambiguous overlap or frozen/disposed state returns failure. |
| `RunAsync(cancellationToken: CancellationToken = default) -> Task<Result<unit, WebError>>` | Freezes registration, opens a listener and returns its joined lifetime. A listen attempt consumes the single-run application. |
| `Use(handler: (HttpContext, RequestDelegate) -> Task<Result<unit, WebError>>) -> Result<WebApplication, WebError>` | Adds middleware around routing and terminal handling, in registration order. Await next(context) to continue, or return to short-circuit. Frozen/disposed registration returns InvalidState. |
| `UseMiddleware<T: Middleware>() -> Result<WebApplication, WebError>` | Adds a typed middleware stage; resolves its explicit DI registration from each request scope. Frozen/disposed registration returns InvalidState. |
| `Map(pattern: string, handler: RequestDelegate) -> Result<EndpointBuilder, WebError>` | Registers a fixed context handler for all HTTP methods at a route pattern. |
| `Run(handler: RequestDelegate) -> Result<unit, WebError>` | Installs the single terminal handler for requests left unmatched by routing; does not start the server. Duplicate/frozen/disposed registration returns InvalidState. |
| `Map<T: func>(method: HttpMethod, pattern: string, handler: T) -> Result<EndpointBuilder, EndpointRegistrationError>` | Register a typed handler for the supplied HTTP method. |
| `MapGet<T: func>(pattern: string, handler: T) -> Result<EndpointBuilder, EndpointRegistrationError>` | Registers a GET function value after inspecting its bound signature and caching its binding plan. |
| `MapPost<T: func>(pattern: string, handler: T) -> Result<EndpointBuilder, EndpointRegistrationError>` | Registers a POST function value under the same binding/result contract. |
| `GetLocalPort() -> Result<int, WebError>` | Actual listener port while running; otherwise InvalidState. |
| `Stop()` | Requests application cancellation and closes connections; no effect before running or after completion. |
| `Dispose()` | Idempotent outside a run. Disposes root services, default logging and configuration. Active disposal is terminal misuse: Stop and await the lifetime first. |

`Use` and `UseMiddleware` return `Ok(self)` for composition. Typed route registration returns an endpoint builder. Chain `?.WithName(name)` to name the endpoint, then use a trailing `?` to propagate a failure. A naming failure leaves the successful route registration in place. See [endpoint metadata](#endpoint-metadata-development).

Pre-cancelled RunAsync opens no socket, returns a cancelled Task and leaves
registration available. Caller cancellation cancels the lifetime task; ordinary
Stop completes it successfully after started handlers settle. Listener failures
return Transport with the original HttpError. Stop closes connections immediately;
it does not gracefully finish in-flight responses. Handlers must settle
cooperatively. Runtime Panic remains terminal.

Routes reuse RoutePattern's UTF-8 decoding, limits, case-sensitive literals and
slash semantics. Literal segments outrank captures at the first differing segment.
Same-method, equal-precedence overlapping registrations fail; registration order
never resolves ambiguity. Methods use HttpMethod's existing comparison contract.
Malformed targets produce 400, unmatched paths 404, and unmatched methods on a
matching path 405 with Allow. HEAD and OPTIONS require explicit registration.

## Pipeline foundation

`Neo.Web.RequestDelegate` names the request pipeline signature.

```raven
public type RequestDelegate = (context: HttpContext) -> Task<Result<unit, WebError>>
```

A middleware continuation, a fixed endpoint and the unmatched-request handler each receive the active context and complete when their downstream work finishes. Generic route registration adapts the application handler to this signature.
`Map` registers an all-method route; `Run` installs an unpatterned terminal handler.
`RunAsync` remains the application lifetime operation. Registration freezes when
listening begins. Middleware is composed once when RunAsync starts. The first registered middleware
runs first and resumes last after `await next(context)`. The innermost continuation
performs target validation, routing, then terminal handling. Middleware may respond
and return without calling next. `Result` failures propagate through the same
sanitized 400/500 response policy; cancellation closes the exchange.

One request scope covers all middleware and the selected handler, including work
after awaiting next, and is disposed after the outermost task settles. The same
context flows through every stage. RouteValues is empty before routing and contains
the selected captures after next returns. Pass the supplied context to next; call
and await it at most once. Retaining the continuation or context after completion,
fire-and-forget next calls, and reentrant execution are unsupported.

Literal route precedence applies across method-specific and all-method routes.
At equal route precedence, a matching method-specific endpoint wins over an
all-method endpoint. Equal-precedence overlapping all-method registrations reject.
The terminal handler receives empty route values and the same request scope,
awaited lifetime and buffered-response contract as a routed handler. It runs when
no route matches; requests reaching routing with malformed targets receive 400 and route method mismatches receive
405 with Allow. Without a terminal handler, unmatched paths remain 404.

Unlike ASP.NET Core's path-prefix `Map` middleware branch, this `Map` performs
full route-pattern matching. Unlike an ordered middleware builder, registering
`Run` before routes does not make them unreachable: it configures the fixed final
stage. Middleware ordering applies to both Use and UseMiddleware registrations; explicit routing-stage insertion
and path-prefix branches remain future work.

## Neo.Web.HttpContext

This is distinct from `System.Web.Http.HttpContext`. Applications normally import
only `Neo.Web.*`; add `import Neo.Web.HttpContext` when also importing
`System.Web.Http.*`. The transport
context and direct completion are not exposed. Response exposes the underlying
configuration object; this slice supports buffered, independently owned content.
Service-dependent streaming responses are not yet qualified.

| Member | Contract |
| --- | --- |
| `Response: System.Web.Http.HttpServerResponse` | The response being configured; borrowed for the pipeline lifetime. |
| `Request: System.Web.Http.HttpServerRequest` | Incoming request/body, borrowed for this handler's lifetime. |
| `Services: ServiceProvider` | Per-request scope. The application owns disposal; handlers must not dispose it. |
| `GetEndpoint() -> EndpointDescriptor?` | Detached snapshot of the matched endpoint or null before routing, without a match or in the terminal callback. Only valid while the request is active. |
| `RouteValues: System.Web.Http.RouteMatch` | Decoded captures; use Get/GetInt32 for explicit binding. |
| `RequestAborted: CancellationToken` | Transport-owned cancellation, observed peer closure/error, explicit context closure or server shutdown. Normal completion does not cancel it; unread socket bytes delay EOF detection. |
| `ApplicationStopping: CancellationToken` | Application shutdown signal, not client-disconnect cancellation. |
| `RespondText(text: string)` | Sets status 200 and independent UTF-8 text/plain content. |
| `RespondText(statusCode: int, text: string)` | Sets explicit status and buffered text. |
| `Respond(statusCode: int)` | Sets explicit status and empty content. |

Explicit status must be 100–599; invalid values and response mutation after handler
completion call Panic. Transport-specific status/body validation still applies
when sending. There is no public constructor: Neo.Web creates the view per matched
request. Request values must not escape the pipeline lifetime.

The request scope survives handler and middleware awaits, then is disposed on success, typed
failure or cancellation. Responses own buffered data independently of services.
A successful callback sends its configured response (default 200 empty). BadRequest
returns sanitized 400; UnsupportedMediaType returns sanitized 415; other WebError values produce a logged sanitized 500.
Cancelled handlers close their exchange. Terminal target faults are not HTTP error
results and have no additional cleanup guarantee. Returned error messages are not
included in client responses.

## WebError

A standard Raven union: `InvalidState`, `InvalidOptions(message: string)`,
`Routing(message: string)`, `BadRequest(message: string)`, `UnsupportedMediaType`,
`ServiceRegistration(error: InvalidServiceRegistrationError)`, `ServiceBuild(error: ServiceBuildError)`,
`Services(error: RequiredServiceError)` and `Transport(error: HttpError)`.
Builder and lifecycle operations preserve recoverable service/transport causes.
Use BadRequest for explicit recoverable input failures in a context handler.
Adding UnsupportedMediaType requires exhaustive WebError matches to handle the new case.

## Example and limits

The [reference app](/cases/neo-web/) demonstrates DI factories, configuration,
logging, awaited handlers and shutdown. See the
[feature guide](/features/neo-web/) for the supported slice.

General hosting, arbitrary result serialization, streaming,
authentication, automatic HTTPS, configuration binding and process signal
integration remain future work. Existing libraries stay independently usable.
The generic handler layer requires matching development compiler/runtime support.
See the [follow-on validation record](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/neo-web-generic-20261031/README.md)
for execution-mode evidence and limitations. The earlier context-only foundation
has [separate historical evidence](https://github.com/marinasundstrom/neoCLR/blob/main/docs/validation/neo-web-20261031/README.md).

## Generic handler contract

`T: func` supplies a structural member contract, including the read-only `Function`
property. It does not require a nominal delegate or invent a callable signature.
Neo.Web reads `handler.Function` once during registration. Parameter metadata,
binding attributes, route-name matching and result adaptation are retained in the
endpoint descriptor. Its parsed route and executable callback are published only
after validation succeeds. Generic registration parses the pattern once.
Each request supplies its own argument array and uses checked dynamic invocation;
boxing, argument validation and ordinary DI resolution still occur per request.
No runtime code generation is required.

Parameters bind in this order:

1. `FromRoute`, `FromQuery`, `FromForm`, `FromBody` or `FromServices` explicitly selects the source.
2. `CancellationToken` receives `context.RequestAborted`. `Neo.Web.HttpContext`, `System.Web.Http.HttpServerRequest` and `HttpServerResponse` receive
   the active request's framework values. Form parameters can receive the parsed `FormCollection`, one named `HttpFormFile`, or all files as a read-only `List<HttpFormFile>`.
3. Required `string`, `int` and `bool` parameters use matching route captures,
   otherwise query values. Missing values and invalid conversions return 400.
4. Registered reference services use the request scope. `ServiceProvider.IsService`
   probes the immutable catalog without activation, including scoped registrations.
5. Other POST parameters infer a request body. GET requires explicit `FromBody`.

Migration: reference parameters previously defaulted to DI even when unregistered.
They now infer DI only when the catalog reports a service; otherwise POST infers
body and GET rejects implicit body binding. Use FromServices to force service
resolution (and retain request-time missing-service failure).

Form parameters on a POST share one call to [ReadForm](api/System/Web/Http/HttpServerRequest/method_ReadForm.html). An individual file binds to the first upload whose field name matches the parameter name (case-insensitive). A file list includes every upload in submission order. Use `[FromForm(Name: "copies")] count: int` to require one named field and convert its text. Supported scalar types are string, int and bool. Multiple form parameters can share a handler. GET and HEAD require an explicit form attribute.

A missing file or an invalid field produces 400, an unsupported media type produces 415, and a form exceeding the reader’s limits produces 413. OpenAPI describes named fields and files in the request body. Endpoints with files advertise multipart encoding. Form binding handles input decoding. Applications that need anti-forgery validation must supply it separately.

Only one formatted body parameter is allowed, and it cannot be combined with a form parameter. [Request formatters](#request-formatters-development)
use Content-Type to select JSON by default or another enabled reader. Missing or
unsupported media types return 415. Invalid input returns 400 before
handler invocation. Explicit services are resolved even when not registered; a
missing explicit service produces 500. Unsupported signatures and conflicting
sources fail registration before publishing the endpoint.

Query keys ignore case. Values decode UTF-8 percent escapes and `+` as space once;
malformed escapes/UTF-8 return 400. Repeated scalar keys join with commas, so a
repeated integer/boolean generally fails conversion. Empty strings are valid;
missing values are not. Query parsing is lazy and request-owned.

JSON body plans cache constructors, writable-property descriptors and nested type
plans at registration. They support string, int, bool and nongeneric reference
DTOs with public parameterless constructors. Property matching ignores case;
unknown fields are ignored and omitted fields retain constructor defaults. Input
is validated before constructing the DTO graph. DTO types require constructor and
property retention for native/JIT deployment. The existing JSON reader limits
apply (1024 UTF-8 bytes, four container levels); recursive models, arrays, nullable
values, custom converters, default/optional parameter substitution and arbitrary
result serialization remain unsupported. These are development gaps, not claimed
ASP.NET Core parity. CancellationToken binds the transport-owned RequestAborted signal; unread socket bytes can delay disconnect detection.

## Route groups (development)

`WebApplication.MapGroup(prefix: string) -> Result<RouteGroup, RouteGroupRegistrationError>` creates
a `Neo.Web.RouteGroup` for registering endpoints in this application. The prefix
must start with `/`. Creating a group registers no endpoint. The group has no
separate lifetime, middleware pipeline or service scope. In WebDemo's Configure
function, `?` propagates registration errors.

```raven
let teams = app.MapGroup("/teams/{team}")?
let items = teams.MapGroup("/items")?
items.MapGet("/{id}", TeamItem)?
```

Both `app.GetEndpoints()` and `context.GetEndpoint()` describe the resulting
`GET /teams/{team}/items/{id}` endpoint. Group and child captures participate
in the same handler binding plan. A capture named `apiVersion` is an ordinary
route parameter. It does not activate version selection.

| RouteGroup member | Contract |
| --- | --- |
| `ApiVersion: string?` | Exact version required by the group and descendants, or null. |
| `WithApiVersion(version: string) -> Result<RouteGroup, WebError>` | Return a new [versioned scope](#route-versions-development) using the existing prefix. |
| `Prefix: string` | Complete encoded prefix, including all parent segments. |
| `MapGroup(prefix: string) -> Result<RouteGroup, RouteGroupRegistrationError>` | Validate the combined prefix and return a nested group. The parent stays unchanged. |
| `MapGet<T: func>(pattern: string, handler: T) -> Result<EndpointBuilder, EndpointRegistrationError>` | Register a typed GET endpoint. |
| `MapPost<T: func>(pattern: string, handler: T) -> Result<EndpointBuilder, EndpointRegistrationError>` | Register a typed POST endpoint. |
| `Map<T: func>(method: HttpMethod, pattern: string, handler: T) -> Result<EndpointBuilder, EndpointRegistrationError>` | Register a typed endpoint for a specific method. |
| `Map(pattern: string, handler: RequestDelegate) -> Result<EndpointBuilder, WebError>` | Register a context handler for every method at this path. |
| `MapContext(method: string, pattern: string, handler: RequestDelegate) -> Result<EndpointBuilder, WebError>` | Parse the method and register a method-specific context handler. |

Both `MapGroup` methods check registration before validating the prefix. After startup or disposal they return `EndpointRegistrationClosedError`. An invalid prefix returns `InvalidRouteGroupPrefixError`. Its `Prefix` is the exact argument supplied to that call, and its `Message` explains the validation failure. For example, nesting `"/{team}"` under `"/teams/{team}"` reports `Prefix == "/{team}"` because the combined route repeats a capture. Both failures implement the sealed `RouteGroupRegistrationError` interface and can propagate through `WebApplicationError`.

A child template or nested prefix must be empty or begin with `/`. Empty
selects the exact prefix. When both sides supply the boundary slash, one is
removed. A prefix of `/items` with child `/` maps `/items/`. All other separators
and escapes retain their meaning. The full template must fit 16 segments and
1,024 UTF-8 bytes and have unique capture names.

For typed handlers, an invalid child or combined template returns `EndpointRegistrationError.InvalidPattern`. A conflicting registration returns `AmbiguousRoute` with the full route. After startup or disposal, typed registration returns `RegistrationClosed` before validating the child. Group creation and context-handler registration report `WebError`. A failed registration leaves earlier endpoints intact. Groups add no precedence over direct routes.

## Route versions (development)

Use a whole segment named `{apiVersion}` in the group prefix. Call
`WithApiVersion` on the original group once per supported value. Each call
returns an independent group. Nested groups inherit that value. Typed and
context handlers can still read the decoded capture.

```raven
let api = app.MapGroup("/api/{apiVersion}")?
let first = api.WithApiVersion("1")?
let second = api.WithApiVersion("2")?
first.MapGet("/items/{id}", Item)?
second.MapGet("/items/{id}", VersionedItem)?
second.MapPost("/items/{id}", VersionedItem)?
```

The version is an exact, case-sensitive ASCII token of 1–64 bytes. Start
with a letter or digit. Later characters can also include dots, underscores
and hyphens. For example, `1` and `1.0` select different endpoints.
A missing capture, invalid token or second constraint on a versioned scope
returns `WebError.Routing`. Startup and disposal freeze the scope. A subsequent `WithApiVersion` call returns `WebError.InvalidState`.

Overlapping registrations for the same method and route precedence need
distinct versions on the same segment. Selection uses the decoded segment
before collecting allowed methods or binding arguments. A version miss
follows ordinary routing, including other matching endpoints, the terminal
handler or a default 404. A matching version with the wrong method can yield
405. No version is inferred from headers, query parameters or registration order.

## Endpoint metadata (development)

A setup function can use `WebApplicationError` to propagate failures from route registration, naming, and descriptive metadata. Import `Neo.Web.*` for the builder and error types. The following example returns the named builder.

```raven
func Item(id: int) -> int => id

func Configure(app: WebApplication) -> Result<EndpointBuilder, WebApplicationError> {
    let endpoint = app.MapGet("/items/{id}", Item)?
        .WithName("ReadItem")?
        .WithSummary("Read an item")?
        .WithDescription("Return the requested item")?
        .WithTags(["Items", "Public"])
    return endpoint
}
```

On both the application and a route group, `MapGet`, `MapPost`, and typed `Map(method, pattern, handler)` report `EndpointRegistrationError` for closed registration, an invalid pattern, an ambiguous route, an invalid handler or a service resolution failure. `WithName` reports `EndpointNameError` for closed registration, a blank name or a duplicate name. `WithSummary` and `WithDescription` share one failure type, `EndpointRegistrationClosedError`. The tag setter reports either the same closed-registration error or a blank tag through the sealed interface `EndpointTagError`. These setup errors implement `WebApplicationError : Error`. Inspect the individual result to match every case, or read `Message` at the configuration boundary. A duplicate route skips the naming call and its arguments. A duplicate name leaves the newly registered endpoint unnamed.

At the process boundary, a trailing `?` propagates a setup failure through `System.Error`.

```raven
func Main() -> Result<(), Error> {
    use builder = WebApplication.CreateBuilder()
    use app = builder.Build()?
    Configure(app)?
    return Ok(())
}
```

WebDemo adds more metadata to its versioned route.

```raven
second.MapGet("/items/{id}", VersionedItem)?
    .WithName("ReadItemV2")?
    .WithSummary("Read an item")?
    .WithDescription("Return the item identifier and API version.")?
    .WithTags(["Items"])?
```

Raven treats a `?` followed by a line break and a dot as `?.`.
It calls each member on the successful builder. The whole chain, including `WithTags`, can propagate through `WebApplicationError`. A failure skips later calls and
their arguments. Successful registration and earlier metadata remain
in place. The former `EndpointBuilderExtensions` forwarding methods
have been removed. Migrate ordinary dots on mapping results to this
syntax or unwrap the builder first.

Only the standalone final `?` propagates to the enclosing function.
Assign the chain to `let endpoint` with that suffix to keep the builder.
Omit the suffix to inspect the Result or use `!` to terminate on failure.

| EndpointBuilder member | Contract |
| --- | --- |
| `WithName(name: string) -> Result<EndpointBuilder, EndpointNameError>` | Set a nonblank name unique within this application across methods, groups and versions. Comparison is ordinal and case-sensitive. Renaming releases the previous name. |
| `WithSummary(summary: string) -> Result<EndpointBuilder, EndpointRegistrationClosedError>` | Replace the short operation summary. |
| `WithDescription(description: string) -> Result<EndpointBuilder, EndpointRegistrationClosedError>` | Replace the detailed description. |
| `WithTags(tags: string[]) -> Result<EndpointBuilder, EndpointTagError>` | Replace the ordered tags with a frozen copy. Duplicates are preserved. An empty array clears tags. Every tag must be nonblank. |

Each operation returns the same builder on success. After startup or disposal, the summary and description setters return `EndpointRegistrationClosedError`, even when the supplied text matches the current value. The tag setter checks registration first and returns the same `EndpointRegistrationClosedError` when closed. While registration is open, `BlankEndpointTagError.Index` identifies the first empty or whitespace-only tag by its zero-based position. Failure leaves the existing registration and
previous metadata intact. Changes appear in subsequent descriptors. Earlier
snapshots retain their tags and text. Descriptors share a read-only tag list
until the next successful replacement. Call ToArrayList() for a mutable copy. These methods do not change routing,
argument binding or serialization. Terminal Run callbacks have no builder.

## Endpoint discovery (development)

An application may use a single Run callback with no mapped endpoints. Mapping
a handler associates it with a route. The descriptor describes this registration
without exposing a callable handler. A single function mapped twice produces two
descriptors, each with its own resolved bindings.

Call `WebApplication.GetEndpoints() -> Sequence<EndpointDescriptor>` after mapping
routes to inspect them without starting a listener. Reads share a frozen list in
registration order. Adding a route or changing its metadata invalidates the list.
The next read rebuilds it and reuses descriptors for unchanged routes. Parameters,
responses and tags are read-only even when shared between snapshots.
Registration errors add nothing. The terminal Run callback is outside the route
table. Disposal clears the table, and earlier snapshots remain usable.

```raven
for endpoint in app.GetEndpoints() {
    Console.WriteLine(endpoint.Pattern)
}
```

`HttpContext.GetEndpoint() -> EndpointDescriptor?` reads the route selected
by dispatch. Selection and captures become available together before binding.
Middleware can inspect the selected descriptor after awaiting next. A short
circuit before routing, a routing miss, a method mismatch or a terminal Run
handler leaves it null. Repeated reads share the selected descriptor. Access after
the pipeline finishes is terminal misuse.

All descriptor types belong to Neo.Web. Construction is framework-owned.
Inspection uses the existing binding plan. It does not activate handlers, mappers,
formatters or scoped services. Treat the returned sequences as read-only.
Finish mapping before concurrent inspection.

| EndpointDescriptor member | Meaning |
| --- | --- |
| `Method: HttpMethod?` | Parsed HTTP method. Null means the route accepts every method. |
| `ApiVersion: string?` | Required decoded `{apiVersion}` value for this registration, or null. Available in both application and request snapshots. |
| `Name: string?` | Application-wide endpoint name, or null. |
| `Summary: string?` | Configured operation summary, or null. |
| `Description: string?` | Configured operation description, or null. |
| `Tags: Sequence<string>` | Detached snapshot in supplied order, empty by default. |
| `Pattern: string` | Original route template including literal segments and capture names. |
| `IsAsync: bool` | True for typed handlers returning Task of a result. False for direct results and opaque context callbacks. |
| `ResultType: TypeInfo?` | Declared type after unwrapping Task. Null for context callbacks. |
| `Parameters: Sequence<EndpointParameter>` | Typed handler arguments in signature order, empty for context callbacks. |
| `Responses: Sequence<EndpointResponse>` | Declared alternatives in order. Context callbacks have no typed alternatives. |

`EndpointParameter.Name: string` is the declared parameter name.
`BindingName: string` includes the resolved route or query alias.
`ParameterType: TypeInfo` is the declared argument type.
`Source: EndpointParameterSource` is the binder's decision. Route, Query and Body
represent required client inputs. Service, Context, Request, Response and
CancellationToken represent injected arguments.

`EndpointResponse.ResultType: TypeInfo` describes a single alternative after
expanding closed Results unions. `StatusCode: Optional<int>` is Some(200) for Ok,
Some(201) for Created, Some(400) for BadRequest and Some(404) for NotFound.
`PayloadType: TypeInfo?` carries the Ok or Created type argument. Empty and
unknown outcomes have null payload metadata. Runtime-mapped values, custom
results and dynamic status codes keep their declared type and report None.
The snapshot makes no predictions about middleware errors, media types
or actual response values. See WebDemo's `--list-endpoints` example.

## OpenAPI (development)

Import `Neo.Web.*`. WebDemo registers metadata before Build and maps a GET
endpoint during route setup. Only map it when clients may inspect the API.

```raven
use builder = WebApplication.CreateBuilder()
_ = builder.Services.AddOpenApi("WebDemo", "1.0")!
use app = builder.Build()!
_ = app.MapOpenApi()!
```

- `OpenApiServiceCollectionExtensions.AddOpenApi(title: string = "API", version: string = "v1") -> Result<unit, InvalidServiceRegistrationError>`
  stores application metadata. Service registration errors propagate to the caller.
  The version labels the document independently of the route and API version groups.
- `app.MapOpenApi()` registers `GET /openapi/v1.json`. Pass a pattern such as
  `"/spec"` to change the URL. The returned builder supports ordinary endpoint
  metadata. Missing registration gives a services error. Blank metadata, invalid
  routes, duplicates and frozen registration fail before publication. The first
  request generates JSON after routing freezes and subsequent requests reuse it.
  The endpoint writes UTF-8 application/json directly. Generation errors follow
  the normal request error path.
- `app.GenerateOpenApi("WebDemo", "1.0")` regenerates JSON from the current descriptor snapshot with explicit
  metadata. This works without AddOpenApi and resolves the configured HTTP JSON options for schema discovery.
  WebDemo's `--openapi` prints this JSON and exits. Blank metadata, encoded JSON
  strings over 1,024 bytes or documents over 65,536 UTF-8 bytes return
  `WebError.InvalidOptions`. Duplicate operations, equivalent path templates
  with different capture names and duplicate query names return `WebError.Routing`.

Map a separate document with `app.MapOpenApi("/openapi/items-v2.json", apiVersion: "2")`.
It includes shared endpoints and endpoints whose route version equals `"2"`.
The mapped document uses the selected token for info.version. Offline export
accepts an independent label, for example `app.GenerateOpenApi("WebDemo", "2.0", "2")`.
Both accept the same case-sensitive tokens as WithApiVersion. Invalid tokens
return a routing error. A valid version with no matching group yields only
shared endpoints. Omitting the selector includes every group.

The OpenAPI 3.1.1 document groups standard methods by path. Constrained
`{apiVersion}` segments become literal values in one document. Endpoint names
supply operationId. Summary, description, tags, required route and query
parameters (including aliases), body bindings and declared response statuses
come from descriptors. Service and context parameters stay private. All-method
routes, unsupported verbs, the terminal fallback and document endpoints are
omitted. Document endpoints still appear in GetEndpoints.

Object schemas are derived from public instance properties on declared,
nongeneric DTO types. Each document keeps single-use objects inline and
places repeated objects in `components.schemas`. A recursive reference
uses the same component key as its parent. Keys start with the type name,
with numeric suffixes for collisions. Unusable names fall back to Schema.
Strings, booleans, Int32 and arrays have inline schemas. Getter-only and
setter-only properties carry readOnly and writeOnly respectively. Static
properties and indexers are omitted. Retain property metadata for input,
output and nested DTOs in JIT and native builds.

WebDemo's `POST /greetings/echo` references
`#/components/schemas/GreetingInput` in its request body and its 200
response. The same definition describes the body of `POST /greetings`.
Typed HTTP result alternatives sharing a status use anyOf. System.Result
and System.Optional handlers use default when DI determines the outcome.
Enums, generic collections, unregistered unions and custom converter representations
need additional schema support. Media types reflect registered formatter
candidates, with built-in plain text limited to strings.

Registered JSON union contracts expose an `anyOf` with the declared payload
alternatives. Shared DTOs retain their ordinary component references. WebDemo
configures the two closed contracts through ConfigureHttpJsonOptions and
round-trips an OutcomeMessage at `POST /outcomes/echo`. For example,
`{"Outcome":"missing","Note":null}` carries Failure("missing") and None.
Typed HTTP result mapping still controls the outer status code. The built-in
body binder consults HTTP JSON options during registration. The document
advertises JSON for DTOs containing these unions. Custom classifiers and
converters may narrow or change accepted values beyond the schema.
[JSON contract API](json.md#json-union-contracts-development).

## Request formatters (development)

The `Neo.Web.Http` input registry belongs to `builder.Formatting`. JSON input
starts enabled. To read XML, register the reader in DI and advertise its
media type before Build. WebDemo passes an explicit object mapping.

```raven
_ = builder.Services.AddSingleton<XmlHttpInputFormatter>(XmlHttpInputFormatter([typeof(GreetingInput)]))!
_ = builder.Formatting.AddInput<XmlHttpInputFormatter>("application/xml")!
```

| Member | Contract |
| --- | --- |
| `HttpFormattingOptions.AddInput<TFormatter: HttpInputFormatter>(contentType: string) -> Result<unit, WebError>` | Register a concrete type/subtype without parameters. Duplicates, invalid values and more than 32 entries return InvalidOptions. After Build returns InvalidState. Register the corresponding service separately. |
| `HttpFormattingOptions.GetInputFormats() -> Sequence<HttpInputFormat>` | Before Build, return an independent snapshot. After Build, share one frozen sequence in registration order without activating readers. |
| `HttpInputFormat.ContentType: MediaType`, `FormatterType: TypeInfo` | Framework-created descriptor for the registered request representation and service type. |
| `HttpBodyBinding.BodyType: TypeInfo` | Declared parameter type from the framework-created endpoint binding. Binding metadata is shared across requests. |
| `HttpInputFormatter.Read(context: HttpContext, binding: HttpBodyBinding) -> Task<Result<Object, WebError>>` | Read the borrowed request content once and return the exact declared type. Honor RequestAborted. Return BadRequest for invalid input or UnsupportedMediaType for unsupported bindings. Do not retain context or dispose request content. |
| `JsonHttpInputFormatter.init()`, `Read` | UTF-8 JSON reader using the cached endpoint mapping described above. An explicit DI service registration survives Build. Output settings do not affect input. |
| `XmlHttpInputFormatter.init()`, `Read` | UTF-8 XML reader for string, int and bool. Copy at most 1,024 bytes into a bounded buffer and decode strictly. |
| `XmlHttpInputFormatter.init(objectTypes: TypeInfo[])` | Also enable registered DTO and collection types. Use explicit typeof tokens and retain properties, custom attributes and public parameterless constructors in native builds. Missing metadata can fault. |

One request Content-Type selects one service from the request scope before
consuming content. Exact type/subtype matches take precedence over
`application/*+json` and `application/*+xml` fallback to the corresponding
registered application type. There is no content sniffing or reader retry.
Built-in readers require an absent or UTF-8 charset. Custom services may inspect
parameters through `context.Request.GetContentType()`.

Missing, duplicate, malformed or unsupported Content-Type, unsupported charsets
and unregistered XML target types return 415. A bad document or invalid UTF-8
returns 400 before the handler runs. Activation errors, incorrect result types
and failed object construction return a sanitized 500. Accept only governs the
response. Endpoints without a body parameter bypass the input registry.

Endpoint registration still validates the shared body shape using the existing
JSON plan. Custom formats can change the wire representation within that set of
types. [XML](xml.md) has stricter rules, including case-sensitive element names,
required properties and no nested objects. Invalid request XML receives HTTP 400. A server mapping failure, including a
reflected constructor or setter failure returned by the serializer, receives a
generic HTTP 500 response. Enabling XML input does not enable XML output.

## Binding attributes (development)

All four attributes target handler parameters and are read through the function's
parameter metadata once, at registration. They do not alter direct function calls.
Native/JIT generic endpoints must retain custom-attribute metadata for the handler's
declaring type or declared module, even if that handler has no binding attributes:
otherwise the planner cannot establish whether an override exists. Missing retention
is an explicit runtime capability fault, not a silently ignored annotation. The
sample's project policy demonstrates [module attribute retention](https://github.com/marinasundstrom/neoCLR/blob/main/docs/native-retention.md);
this is a development tooling requirement, not intended final application ceremony.
Two binding-source attributes on one parameter fail registration with InvalidOptions.
Unrelated attributes do not affect binding.

| Type/member | Contract |
| --- | --- |
| `FromRouteAttribute()` | Binds string/int/bool from a route capture. `[FromRoute]` uses the parameter name. |
| `var FromRouteAttribute.Name: string?` | Defaults to null; `[FromRoute(Name: "id")]` selects that capture instead. Empty or missing capture names reject registration. |
| `FromServicesAttribute()` | `[FromServices]` resolves the declared reference type from the request scope, even if the parameter name matches a capture. Explicit string services are supported. |
| `FromQueryAttribute()` | Selects a required query string/int/bool value even when a route capture has the same name. |
| `var FromQueryAttribute.Name: string?` | Null uses the handler parameter name; otherwise uses the external query key. |
| `FromFormAttribute()` | Selects a required field, file or parsed form. Set `Name` to override the field name. |
| `FromBodyAttribute()` | Selects the endpoint's required request body, including explicitly on GET. No options in this slice. |

Route names follow HttpServer's current case-sensitive capture contract. Open,
ref/out, pointer, function and value-type service parameters remain unsupported.
Services are activated per request; absence/activation errors produce the existing
sanitized 500 response. Route conversion errors produce 400 before the handler runs.

WebDemo's imported `Greeting` handler uses `FromRoute(Name: "name")` on its `visitor`
parameter; its service remains inferred. Its unit tests still call it with ordinary
arguments. Query, header and body source attributes remain unimplemented rather
than being accepted without a matching binder.

## Typed buffered results

Development (2026-12-10) defines HTTP outcomes in `Neo.Web.Http`. The contract is
`HttpResult`, with `Results<TResult1, TResult2>` through
`Results<TResult1, …, TResult6>` for two through six alternatives. Each parameter
is constrained to `HttpResult`. The old `Neo.Web.HttpResult<T>` API is removed;
there are no compatibility aliases.

| Type | Members and response |
| --- | --- |
| `HttpResult` | `val StatusCode: int`; `ExecuteAsync(context: Neo.Web.HttpContext) -> Task<Result<unit, Neo.Web.WebError>>`. |
| `Ok<TValue>` | `init(value: TValue, contentType: MediaType? = null)`, retained `val Value: TValue`, `val ContentType: MediaType?`, `Deconstruct(out value: TValue)`, status 200. |
| `Created<TValue>` | `init(value: TValue, contentType: MediaType? = null)`, retained `val Value: TValue`, `val ContentType: MediaType?`, `Deconstruct(out value: TValue)`, status 201. |
| `BadRequest` | `init()`, status 400, empty body. |
| `NotFound` | `init()`, status 404, empty body. |
| `Results<TResult1, …>` | Implicit construction from a declared outcome; `val Result: HttpResult`, `val StatusCode: int`, and `ExecuteAsync`. |
| `TypedResults` | `Ok<TValue>(value, contentType: MediaType? = null)`, `Created<TValue>(value, contentType: MediaType? = null)`, `BadRequest()` and `NotFound()` return concrete outcomes. |

Every concrete outcome implements `HttpResult`. A result union preserves the active
outcome's value and concrete type, projects its status, and delegates execution once.
Reference-valued alternatives retain object identity through `Result`. Value-valued
alternatives retain their value semantics and may be boxed when projected to `HttpResult`.
These are standard Raven parenthesized unions: ordinary type/deconstruction
patterns match directly against the union, with inferred generic payload types.
The declared alternatives provide exhaustive-match checking. Use a concrete return
type for one outcome and `Results<…>` for multiple alternatives:

```raven
public func Item(id: int) -> Results<Neo.Web.Http.Ok<string>, BadRequest, NotFound> {
    if id < 0 { return TypedResults.BadRequest() }
    if id == 42 { return TypedResults.Ok("The answer") }
    return TypedResults.NotFound()
}

func Describe(result: Results<Neo.Web.Http.Ok<string>, BadRequest, NotFound>) -> string => match result {
    Neo.Web.Http.Ok(let value) => value
    BadRequest => "400"
    NotFound => "404"
}
```

The qualified `Neo.Web.Http.Ok` pattern (or `Http.Ok` after
`alias Http = Neo.Web.Http`) avoids collision with the prelude or an
explicit `System.Result.*` import, while still inferring `string`. Reading `.Result`,
`.StatusCode` or a concrete outcome's `.Value` needs no server, serialization, or DI.
The union's standard generated `Value`, conversions and inspection members follow
[Raven union semantics](unions.md); prefer patterns for typed extraction.

The handler adapter accepts closed owned values and `Task<T>`, including concrete
HttpResult implementations and result unions. It preserves task cancellation
through TaskCompletion; the built-in result mapping stage handles ordinary payloads
and standard Result/Optional values. A null output is valid except for a declared
HttpResult. The task callback only bridges erased completion; application handlers
continue to use ordinary await.

`Ok<TValue>` and `Created<TValue>` retain typed values and delegate payload writing to
negotiated output formatters (below), with text/JSON defaults. Unsupported serialization returns WebError.InvalidOptions.
Custom results own their serialization contract. OpenAPI uses a default response for
unknown outcomes. See result mapping below for normalization and DI policy.

Framework behavior is tested in `extensions/Neo.Web/test`. WebDemo's separate test
project references the sample and calls its ordinary handler functions directly,
providing configuration/services as arguments and matching the returned results.
It needs no test server or separate web testing framework.

## Default application settings (development, 2026-11-13)

`WebApplication.CreateBuilder(environmentName: string? = null)` and
`WebApplicationBuilder(environmentName: string? = null)` expose the selected
`EnvironmentName: string`. An explicit argument wins; otherwise
DOTNET_ENVIRONMENT precedes ASPNETCORE_ENVIRONMENT, with Production as the
fallback (also for an empty selected name). Names containing a slash, backslash
or NUL fault. The default provider order is optional `appsettings.toml`, optional
`appsettings.{ENVIRONMENT}.toml`, then unprefixed environment variables. Later
sources override earlier keys; caller-added sources follow these defaults.
Files are relative to the working directory and are not watched implicitly.
Malformed existing JSON still faults. `Logging__File__Path` addresses
`Logging:File:Path`; dots in category names remain literal.

Build applies the root's Logging section to its owned default logging factory.
Providers remain explicit (AddConsole/AddFile); caller-supplied factory overrides
keep their own configuration policy. This changes the previous empty-source
builder default. Command-line configuration, user secrets, content-root resolution,
and options binding are outside this foundation. Logging filters now update
automatically when the configuration reloads; the default files still do not
watch for edits unless reloadOnChange is explicitly enabled.
The [reference sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web)
loads both JSON layers, logs to console and file, and reads its Greeting through
injected configuration. Environment selection follows the WebApplication ordering
in the [.NET hosting guide](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/environments?view=aspnetcore-10.0).

## Result mapping middleware (development)

Generic endpoint handlers now accept any closed owned return value or `Task<T>`.
`app.Map<T: func>(method: HttpMethod, pattern: string, handler: T)` also exposes the
same typed registration path for custom HTTP methods. Ref/pointer/open signatures
are rejected during registration. Existing parameter binding contracts still apply.

All following types are in `Neo.Web.Http`:

| Type/member | Contract |
| --- | --- |
| `HttpResultMappingKind` | `Value`, `Missing`, `Error`; keeps null distinct from absence. |
| `HttpResultMapping(value: Object?, valueType: TypeInfo)` | Present value with declared type. |
| `HttpResultMapping(value: Object?, valueType: TypeInfo, kind: HttpResultMappingKind)` | Explicit outcome. Read-only `Value`, `ValueType`, `Kind`. |
| `HttpResultMapper.Map(context: HttpContext, result: HttpResultMapping)` | Returns `Task<Result<HttpResult, WebError>>`; runs in the current request scope. |
| `HttpResultMapperKey(valueType: TypeInfo, method: HttpMethod? = null)` | Exact-type DI key. Read-only `ValueType`, `Method`; Equals/GetHashCode use type equality and case-insensitive method equality. Null method means any method. |
| `DefaultHttpResultMapper(valueStatus: int = 200, unitStatus: int = 204, missingStatus: int = 404, errorStatus: int = 500)` | Implements Map with the selected statuses. Status values outside 100–599 fault during construction. Missing/errors are bodyless. |
| `ResultMappingMiddleware()` | Built-in Middleware implementation; `InvokeAsync(context, next)` awaits the endpoint, maps its pending result and executes the response. Automatically installed; do not add a second instance. |
| `StatusCodeResult(statusCode: int)` | Bodyless HttpResult with read-only `StatusCode` and `ExecuteAsync(context)`. Codes outside 100–599 fault. |

Register a type mapper with `AddKeyedScoped<HttpResultMapper>(HttpResultMapperKey(typeof(MyError)), factory)`.
Register a method default with `AddKeyedSingleton<HttpResultMapper>(HttpMethod.Post, DefaultHttpResultMapper(201))`.
Register an unkeyed HttpResultMapper to replace the shared fallback. Normal DI
last-registration and ownership rules apply; instance registrations remain caller-owned.
Build preserves application registrations and never activates a mapper.

Precedence is existing HttpResult; runtime-type/method key; runtime-type key;
declared-type/method key; declared-type key; standard-union normalization;
method key; unkeyed fallback. Runtime keys are considered only for a non-null value
whose runtime type differs. No assignability search is performed. Type mappers
receive Kind and must handle the outcomes for which they register.

`System.Result<T,E>.Ok` and `System.Optional<T>.Some` unwrap recursively;
Failure exposes E with Error, None exposes T with Missing. At most 16 mapping
iterations are allowed. A whole-carrier registration precedes unwrapping. Errors
which themselves implement HttpResult preserve that response. Unsupported errors
produce an empty 500. Null and Some(null) produce JSON null; unit produces 204.
Strings use text/plain and other supported values use JSON through the existing
bounded serializer. Explicit `Ok<T>`/`Created<T>` use this same writer. Reflection
retention is required for DTO serialization. Serialization/DI failures become
WebError and the existing pipeline returns sanitized responses. Null mapper output
is invalid. Body-forbidden statuses skip serialization; 201 does not add Location.

The mapper and its response execute before outer middleware resumes, and before
request-scope disposal. Awaited work and cancellation retain existing task/pipeline
ownership. Manual responses and routes without a handler outcome skip mapping.
See the [tested sample](../samples/web/src/WebDemo.Logic/ResultMapping.rvn) and
[selection design](../docs/design/neo-web.md#built-in-result-mapping-author-selected-implementation-2026-12-10).

## Negotiated output formatting (development)

`Ok<TValue>` and `Created<TValue>` now accept
`init(value: TValue, contentType: MediaType? = null)` and expose
`val ContentType: MediaType?`. The corresponding `TypedResults.Ok` and `Created`
factories accept the same optional argument. A non-null content type constrains
formatter selection; it does not relabel an already serialized body or override
Accept. Existing value/status/deconstruction behavior is unchanged.

`WebApplicationBuilder.Formatting: HttpFormattingOptions` configures output
representations before Build. These types belong to `Neo.Web.Http`:

| Type/member | Contract |
| --- | --- |
| `HttpFormattingOptions.AddOutput<TFormatter: HttpOutputFormatter>(contentType: string) -> Result<unit, WebError>` | Adds a concrete media type and service type. Register TFormatter separately in Services. Returns InvalidState after Build; InvalidOptions for malformed/duplicate media types, unsupported built-in charset, or more than 32 formats. |
| `HttpFormattingOptions.GetOutputFormats() -> Sequence<HttpOutputFormat>` | Returns static registrations in selection order without resolving formatter services. Each pre-build call captures an independent snapshot. After Build, calls share the same read-only FrozenList. |
| `HttpOutputFormat.ContentType: MediaType` | Concrete registered representation, including parameters. |
| `HttpOutputFormat.FormatterType: TypeInfo` | Service type resolved from the current request scope. Descriptor construction is framework-owned. |
| `HttpOutputFormatter.CanWrite(type: TypeInfo) -> bool` | Tests type support for a candidate representation. It must not write response content. Non-null values use their runtime type; null retains its declared type. |
| `HttpOutputFormatter.Write(context: HttpContext, value: Object?, contentType: MediaType) -> Task<Result<HttpContent, WebError>>` | Produces the selected representation. Honor RequestAborted. Successful content transfers to the response; do not dispose it afterward or retain context. The framework awaits completion within the request scope. |
| `JsonHttpOutputFormatter.init()`, `CanWrite`, `Write` | Built-in bounded JSON serializer; null becomes JSON null. CanWrite admits types for serialization; unsupported values return InvalidOptions. Native DTO properties need reflection retention. UTF-8 only. |
| `XmlHttpOutputFormatter.init()` | Enable string, int and bool mappings. Register the formatter and a media type before Build. |
| `XmlHttpOutputFormatter.init(objectTypes: TypeInfo[])` | Also enable exact object types passing XmlSerializer.CanSerialize at construction. Supply explicit typeof tokens with retained public properties. Unsupported mappings are skipped. |
| `XmlHttpOutputFormatter.init(objectTypes: TypeInfo[], options: XmlSerializerOptions)` | Use these XML converter registrations when checking the allowlist and writing response bodies. |
| `XmlHttpOutputFormatter.CanWrite`, `Write` | CanWrite checks scalars and the captured mappings. After selection Write returns buffered UTF-8 HttpMemoryContent with the negotiated media type. Nulls and serialization errors return InvalidOptions and a sanitized 500. |
| `TextHttpOutputFormatter.init()`, `CanWrite`, `Write` | Built-in UTF-8 formatter for strings; other types reject capability selection. |
| `WebError.NotAcceptable` | No enabled, supported representation satisfies Accept and the explicit result constraint; the pipeline returns 406. |

JSON (`application/json; charset=utf-8`) and text
(`text/plain; charset=utf-8`) start enabled. With no Accept, strings retain their
text default and other values prefer JSON. With Accept, JSON can serialize a string
as a JSON string. XML and other formats are enabled by registering a formatter
service and adding its concrete media type. WebDemo enables XML before Build.

```raven
_ = builder.Services.AddSingleton<XmlHttpOutputFormatter>(XmlHttpOutputFormatter())!
_ = builder.Formatting.AddOutput<XmlHttpOutputFormatter>("application/xml; charset=utf-8")!
```

To add a DTO or supported collection, supply its type to the registered instance, for example
`XmlHttpOutputFormatter([typeof(XmlMessage)])`. Native builds must retain its
public properties and custom attributes. Root and member annotations follow the
[XML DTO mapping contract](xml.md#dto-mapping-attributes). Missing metadata can cause a runtime fault at registration.
The [XML serializer](xml.md) checks the declared mapping once during registration.
Negotiation skips unlisted objects without inspecting their properties. An acceptable JSON range can
still win, otherwise the response is 406. Once selected, XML must fit the 1,024-byte
document limit including escaped text and markup. A write failure never retries in
another format. Register additional XML media types explicitly if needed.

Matching uses the most specific applicable media range and parameters to determine
each representation's quality; then the highest positive quality wins. Exact q=0
can exclude a representation even when a wildcard permits others. Equal quality
uses server registration order; equally specific duplicate ranges use the first
occurrence. Type/subtype and charset ignore case, other parameter values do not.
No format is inferred from route suffixes or query parameters. Empty Accept accepts
nothing. Malformed Accept produces 400; valid but unsatisfiable Accept produces
406. Limits: 32768 total Accept bytes, 128 nonempty ranges and MediaType's existing
parameter limits. Repeated Accept fields and quoted commas are supported.

An explicit result type must match an enabled type/subtype and its supplied
parameters. Unsupported explicit types also yield 406. Bodyless statuses skip
selection. Selected content must declare exactly the registered Content-Type;
omissions/mismatches are disposed and return a sanitized 500. DI activation and
serialization failures also follow the existing sanitized 500 path. Cancellation
propagates through the pipeline. Vary includes Accept while retaining existing
fields and honoring `*`.

Manual HttpResult and context handlers can write HTML, files or other representations
directly. They own their negotiation and cache headers. Request binding uses a separate registry.
[OpenAPI](#openapi-development) uses formatter metadata. This
is a capability catalog, not a claim that every endpoint produces every format.

## Application JSON settings (development)

Import `Neo.Web.*` and configure the service collection before Build, following
the same pattern as ConfigureWebServer.

```raven
use builder = WebApplication.CreateBuilder()
_ = builder.Services.ConfigureHttpJsonOptions(options => {
    options.SerializerOptions.WriteIndented = true
})!
```

`Neo.Web.HttpJsonOptions.init()` creates fresh, compact defaults. Its read-only
`SerializerOptions: System.Data.Json.JsonSerializerOptions` property exposes mutable
settings. Use `options.SerializerOptions.Converters.Add(converter)` to register a
converter and handle its Result. The first matching converter wins.

`HttpJsonOptionsExtensions.ConfigureHttpJsonOptions(configure: (HttpJsonOptions) -> Void) -> Result<unit, InvalidServiceRegistrationError>`
appends a configuration callback to ServiceCollection. An invalid registration identifies its service type. Build captures the service registrations. Callbacks run in order on
first access to `Options<HttpJsonOptions>.Value`. Avoid resolving the same options
recursively. Each app has its own default options and singleton JSON formatter.
The formatter copies settings on activation. Configure options through callbacks
before Build, since later mutations cannot update an active formatter.

`JsonHttpOutputFormatter.init()` creates independent defaults.
`JsonHttpOutputFormatter.init(settings: JsonSerializerOptions)` copies settings
at construction. The serializer freezes that private copy on first use. Both
constructors use the same negotiated output path and existing error handling.
An explicit formatter service registration controls its own settings.

These settings apply when JSON wins negotiation for mapped payloads, Ok and
Created. Request binding, manual results and other formatters keep their own rules.

[Native application isolation tests](../docs/validation/web-json-options-20261212/README.md)

## The HTML DOM (development)

`HtmlNode` represents an item in the document tree. A document exposes its root element, an element contains ordered elements and text, and a text node holds decoded character data. Use `ParentElement` for the containing element and `ParentNode` to navigate from the root element to its owning document. Both properties return `None` on a detached root. Use `Nodes()` when mixed content matters and `Elements()` when you only need child elements.

`System.Web.Html.HtmlParser.Parse(source)` returns an `HtmlSyntaxTree` for inspecting tag names, attributes and text. `System.Web.Dom.HtmlDocument.FromSyntax(tree)` projects it into the DOM without reparsing. For direct DOM access, `System.Web.Dom.HtmlDocument.Parse(source)` returns a document or an `HtmlParseError` with a UTF-8 byte offset and diagnostic message. The read-only tree follows the XML node API. Use `Root`, `Nodes()`, `Element(name)`, `Elements(name)`, `Attributes()`, `AttributeValue(name)` and `Value`. Child sequences preserve document order. An absent attribute returns `None`. A boolean attribute returns an empty string. Use `HasAttribute(name)` to check its presence.

`HtmlNode` and `HtmlElement` expose read-only views. The parser stores a single tree. The root, child navigation and selector matches resolve to their tag-specific element types when returned. Import `System.Web.Dom.Elements.*` when you need a named type. A select’s `Options` sequence returns its direct options and the options in its immediate option groups in document order. Its lazy `DefaultSelectedOptions` sequence visits the same scope and yields the options marked `selected`. Each `HtmlOptionElement.IsDefaultSelected` reports whether the markup contains `selected`, including `selected="false"`. Custom and unknown tags produce an `HtmlUnknownElement` with their normalized name. The named types cover the standard HTML tags in the [HTML element index](https://html.spec.whatwg.org/multipage/indices.html#elements-3).

Call `element.Detach()` to retain that element and its contents independently of the source tree. The copy preserves the concrete element types and mixed child order. Use `HtmlElement.Create(name, attributes, children)` to build a tree from decoded values. It rejects invalid names, duplicate attributes, children on a void element, and a document supplied as a child. Use `HtmlWriter.WriteNode(node)` to stream a document root, element or text node into an open page. The writer validates its supported names and content before writing, escapes decoded values once and reports output errors.

`document.GetElementById(id)` searches the root and its descendants for the first exact, case-sensitive ID. An empty or missing ID returns `None`. Use `element.Descendants()` to visit all nested elements in document order or `element.Descendants("option")` to select by tag name. Both forms exclude the starting element.

Use `element.Element<HtmlSelectElement>()` to find the first direct child of that type. `Elements<T>()` visits direct children and `Descendants<T>()` visits the whole subtree below the receiver. Both return lazy iterables in document order. Each iteration starts a fresh traversal. All three methods accept types assignable to `HtmlElement`.


Use `QuerySelector(".result strong")` for the first matching element and `QuerySelectorAll("select option[selected]")` for a snapshot of all matches in document order. A valid query with no matches returns `Ok(None)` or an empty sequence. An invalid or unsupported query returns `HtmlSelectorError` with its UTF-8 byte offset and a diagnostic message.

For repeated queries, `HtmlSelector.Parse("option[value='lb'][selected]")` validates the text once. Pass the resulting `HtmlSelector` to `QuerySelector` or `QuerySelectorAll` on any document or element, or to `Matches` or `Closest` on an element. These overloads return the optional match, sequence, or boolean directly. Each call searches its current tree. The selector holds only the parsed pattern.

When you already hold an element, `option.Matches("select option[value='lb'][selected]")` checks the option itself and uses its ancestors to satisfy the earlier `select` step. A valid selector returns `Ok(true)` or `Ok(false)`. A malformed selector returns `HtmlSelectorError` with its UTF-8 byte offset.

Use `option.Closest("select")` to find the enclosing select, even through an `optgroup`, or `option.Closest("form")` for the enclosing form. The search starts at the receiver and walks its parent chain. A compound query such as `option.Closest("form select")` returns the nearest select with a form ancestor. The result is `Ok(None)` when the chain contains no match. Invalid selectors return `HtmlSelectorError`.


Selectors support tag names, `*`, `#id`, `.class`, `[attribute]`, `[attribute="value"]`, combinations on one element, and descendant steps separated by ASCII whitespace. Identifiers start with an ASCII letter or underscore and can also contain digits and hyphens after the first character. Attribute names are case-insensitive. An equality test compares the entire decoded attribute value case-sensitively. For example, `option[value="lb"][selected]` requires both attributes, and `[title=""]` requires a present, empty title. Use single or double quotes for values with spaces, punctuation or Unicode. Unquoted values follow the identifier grammar above. Selector escapes and comparison flags are unsupported. Class and ID values are case-sensitive. Document queries include the root. Element queries search within the receiver’s subtree. The receiver can satisfy an ancestor step, and only its descendants are returned.

The reader accepts one explicitly nested root, an optional HTML doctype, void elements, comments inside elements, and quoted, unquoted or boolean attributes. It decodes amp, lt, gt, quot, apos, nbsp and &#39; references. Other references are retained literally. The supported depth is 64 elements. Browser tree repair, implied end tags and raw-text processing are outside the supported grammar.

## Writing HTML fragments (development)

`System.Web.Html.HtmlWriter(output)` writes UTF-8 to a borrowed destination.
The default buffers each open root and indents structural children by two spaces
per level. Pass `indentSize: 4` for four spaces. Pass `indent: false` for compact
output that streams directly to the destination. It keeps the names of open elements so that `EndElement()`
can close the innermost one. The caller flushes or closes the destination.

| Member | Contract |
| --- | --- |
| `StartElement(name: string)` | Begins a start tag. Supply a trusted lowercase ASCII name starting with a letter. Subsequent characters may also include digits, hyphens, underscores and colons. |
| `WriteAttribute(name: string, value: string)` | Writes a double-quoted attribute while the start tag is open. Uses the same name grammar and escapes ampersand, angle brackets and the double quote. |
| `WriteText(text: string)` | Finishes any open start tag and writes character data. Escapes ampersand and angle brackets, preserving quotes and Unicode text. |
| `WriteNode(node: HtmlNode)` | Writes the subtree at the current content position. `HtmlWriteError.InvalidNode` leaves the writer usable. `HtmlWriteError.Stream` carries the underlying stream error and may leave partial output. |
| `EndElement()` | Emits the matching end tag. For a void element such as `br` or `img`, finishes the start tag only. |

Each operation returns `Result<unit, StreamError>`. A failed destination may
have accepted a prefix. Discard the writer and that partial rendering after
failure. Invalid names, misplaced attributes, content inside a void element,
and unmatched ends are programming errors. Balance all starts before handing
off the output. The writer handles ordinary HTML fragments. Raw-text elements
including `script` and `style` are outside this contract. The renderer chooses
valid nesting, distinct attribute names, and permitted URL schemes.

The [HTML sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/html)
serves the fragment as known-length stream content with `text/html; charset=utf-8`.

The .NET comparison is ASP.NET Core's writer-based HTML content contract.
neoCLR takes a byte destination because its strings already expose UTF-8. Void
elements follow HTML syntax. [IHtmlContent.WriteTo](https://learn.microsoft.com/en-us/dotnet/api/microsoft.aspnetcore.html.ihtmlcontent.writeto)
and [HTML syntax](https://html.spec.whatwg.org/multipage/syntax.html#void-elements).

## Rendering Markdown (development)

Use `System.Web.Markdown.MarkdownDocument.Parse(source)` to read a page with optional YAML front matter. An exact opening `---` line at the beginning and the next exact `---` line enclose one YAML document. The parser accepts LF, CRLF and CR and preserves the remaining body text. `FrontMatter` is an `Optional<YamlDocument>`. With no opening fence, `Body` is the original source. Parsing returns `MarkdownParseError.UnclosedFrontMatter` for a missing closing fence or `InvalidYaml(error)` with the YAML reader's line relative to the header. [YAML reader contract](yaml.md)

The sample reads a string `title` from the mapping, writes it into the head’s `<title>` and the body’s `<h1>`, and escapes both. The Markdown body supplies `##` subheadings and subsequent content. Without a string title, the route page name supplies the browser title and the body can supply its own `#` heading. Other fields remain available to the application. An invalid page produces HTTP 500 before any HTML is sent.

`System.Web.Markdown.MarkdownRenderer.Render(source: string, html: HtmlWriter) -> Result<unit, StreamError>`
writes a fragment into an existing writer. The caller can open an enclosing element
before rendering and continue writing after success. A stream failure can leave a
partial fragment. Publish a cache entry only after the complete render succeeds.

```raven
func Render(output: SyncOutputStream) -> Result<unit, StreamError> {
    let page = "# Café & 茶\n\nRead [the <guide>](/read?q=茶&page=1)\non this page."
    return MarkdownRenderer.Render(page, HtmlWriter(output, indent: false))
}
```

One to six leading hashes followed by a space, tab or end of line introduce a
heading. Blank lines separate paragraphs. Adjacent paragraph lines join with one
space. LF, CRLF and CR are accepted. Leading and trailing spaces and tabs are
trimmed per line. A line starting with `-`, `+` or `*` followed by a space,
tab or end of line introduces a list item. Consecutive items with the same marker
share one `<ul>`. A blank line, a different marker or another block ends the list.
Each item occupies one line. Indented bullets stay at the same level.

A single-line `[label](destination)` can appear in a heading, paragraph or list item. HtmlWriter escapes both the label and the attribute value.

Link destinations may be relative references (including fragments) or use HTTP
or HTTPS. Empty destinations, scheme-relative URLs, backslashes, ASCII spaces
and control characters, and other schemes are rendered as text. Raw HTML is
escaped. The grammar covers plain link labels and destinations without nested
brackets or parentheses. Formatting such as emphasis, code blocks and ordered lists
is outside this first slice.

The [Neo.Web sample](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web/html)
maps `GET /about` to `about.md` and serves the rendered UTF-8 HTML. A missing page returns 404.

## Keyed storage and output caching (development)

`System.Caching.KeyedCache<TKey, TValue>` has three operations. `Find(key)` returns
`Optional<TValue>`, so a stored default value is a hit. `Set(key, value)` adds or
replaces that key. `Invalidate(key)` returns true only when it removes a stored
value. `MemoryCache<TKey, TValue>()` uses default equality, or accepts an explicit
`EqualityComparer<TKey>`. It holds shallow values until invalidation or replacement.
The owner coordinates concurrent access and bounds the keys it admits.
`HashMap.Remove(key)` removes one entry and keeps previously returned key snapshots valid.

```raven
let titles: KeyedCache<string, string> = MemoryCache<string, string>(StringComparer.Ordinal)
titles.Set("/about", "About")
let cached = titles.Find("/about")   // Some("About")
let removed = titles.Invalidate("/about")
```

`Neo.Web.OutputCacheMiddleware(maxBodyBytes: int = 4096, emitCacheStatus: bool = false)`
owns a cache for one application on its cooperative dispatcher. Register public
representations with `Include(path, contentType)`, then add the middleware to the
pipeline after any authorization stage. Paths use ordinal equality.

```raven
let cache = OutputCacheMiddleware(4096, true)
cache.Include("/cached", MediaType.Parse("text/html; charset=utf-8")!)
app.Use((context, next) => cache.InvokeAsync(context, next))!
```

- **Lookup.** Only a bodyless GET for an exact registered path is eligible. A query
  produces a different target. Requests may carry Host, Connection, User-Agent and
  Content-Length. Other fields, including Accept, Authorization, Cookie, Range and
  Cache-Control, bypass both lookup and storage. Register only pages whose public
  representation is independent of the user agent. A hit also requires the same
  host, port and transport scheme.
- **Storage.** A successful 200 response must have the configured Content-Type and
  exactly `Vary: Accept` as its only other field. The middleware copies a buffered
  `HttpMemoryContent` window or UTF-8 `HttpStringContent` within the byte limit.
  It retains at most one body per registered path. Each hit creates fresh HTTP
  content over the owned bytes and replays the two fields.
- **Editing.** After changing the source, call `cache.Invalidate(path)`. The return
  value reports whether a body was removed. Even when it returns false, a render
  already in flight cannot publish its old output. Registering the same path again
  also invalidates it. Other keys stay warm. Entries have no timed expiry.
- **Observation.** `Hits` and `Misses` count eligible requests. With diagnostics
  enabled, a hit or successfully stored miss also emits Cache-Status. Concurrent
  misses can render independently.

The [ASP.NET Core output cache](https://learn.microsoft.com/en-us/aspnet/core/performance/caching/output)
also separates middleware policy from storage. This first neoCLR policy uses explicit
paths and per-key invalidation. The optional diagnostic field follows [RFC 9211](https://www.rfc-editor.org/rfc/rfc9211.html).

## Endpoint filters

Call `EndpointBuilder.AddEndpointFilter(filter)` on a mapped route before startup. The first registered filter runs first and resumes last. Filters run after argument binding. A failed binding skips the filters and handler. Endpoints without filters use their usual dispatch path.

An `EndpointFilter` receives an `EndpointFilterInvocationContext` and an `EndpointFilterDelegate`. The invocation exposes `HttpContext` and a request-owned `Arguments: Object?[]` in handler declaration order. Replace an argument with a compatible value before continuing. For a route mapped with a fixed request delegate, the sole argument is the HTTP context.

Await `next(invocation)` once to run the rest of the chain. Its `Result<HttpResultMapping?, WebError>` carries the handler value and declared type for result mapping, or null when the response was configured directly. Return a different mapping to replace the value, or return one without calling next to short-circuit. Propagate a failure to retain the normal web error handling. The [shipping sample](../samples/web/shipping/src/ShipmentSubmissions.rvn) uses a filter to require an idempotency key before the handler writes a shipment.

## Request authentication

Register an `AuthenticationHandler` in the builder's services and call `app.UseAuthentication()` before middleware that consumes the identity. Each request resolves the handler from its own service scope. A missing registration follows the normal DI failure path. Authentication is opt-in.

`Authenticate(context)` returns a `Task<AuthenticationResult>`. Return `Authenticated(user)` for a verified identity, `NoResult` for absent or inapplicable credentials, or `Rejected` for invalid credentials. Only the authenticated outcome exposes `HttpContext.User`. Its `Subject` identifies the user within the issuer. Applications can implement `AuthenticatedUser` with additional identity data.

All three outcomes continue down the pipeline. An endpoint or middleware can inspect `HttpContext.Authentication` to decide access. The application supplies one handler and its HTTP challenge string. [ASP.NET Core authentication model](https://learn.microsoft.com/en-us/aspnet/core/security/authentication/)

## Endpoint authorization

`RequireAuthorization()` requires a verified user for the matched endpoint.
`RequireAuthorization(policy)` also runs an application-defined
`AuthorizationPolicy.Allows(context, user)`. Register policies before startup.
They run in registration order, and all must allow access. Policy instances are
shared, and the context provides request-scoped services and captured route values.
The endpoint descriptor exposes `RequiresAuthorization`.

Missing or rejected credentials receive HTTP 401 with the handler's
`WWW-Authenticate` challenge. An authenticated user denied by a policy receives
403. Both checks run before binding handler arguments or invoking the handler.
A protected endpoint reached without authentication middleware reports a server
configuration failure and never invokes its handler.

Public endpoints are the default. The built-in public output cache bypasses apps
that enable authentication or declare protected routes, including when registered
before authentication. Named policies, group or fallback policies, and explicit
anonymous overrides can be layered onto the endpoint contract in future slices.
