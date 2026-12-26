# Neo.Web hosting and minimal API design proposal

**Proposal, 2026-10-30.** Build an optional `Neo.Web` extension over
`System.Web.Http.HttpServer`, composing `Neo.DependencyInjection`,
`Neo.Configuration` and `Neo.Logging`. Expose `WebApplicationBuilder`,
`WebApplication` and generic endpoint registration. Structural function types are
sufficient for handler identity; a nominal Delegate base class is unnecessary.
Parameter binding, result adaptation and lifetime ownership are the main work.

This revisits the previously deferred hosting layer in the
[Web API plan](../web-api-plan.md). It does not replace the
[platform roadmap](../platform-roadmap.md), change release priorities, or resume
broader structural-type work. The original proposal declarations remain historical
notation. Later dated implementation sections supersede their corresponding parts;
see [current HTTP result unions](#endpoint-specific-result-unions-author-direction-2026-12-10)
and the [public API contract](../../api-docs/neo-web.md) for executable shapes.

## Author-directed server options (2026-11-14)

The author requested framework options from appsettings.json, DI-backed configuration
and registration lambdas, using ASP.NET Core as inspiration but requiring Neo.Web's
endpoint-centered model without legacy hosting machinery. The development implementation
uses the existing WebApplicationBuilder.Services, Neo.Options and a ConfigureWebServer
callback. The Server section binds the current single listener's Address, Port and
Backlog. Build validates and captures primitives; existing endpoint mapping and
transport ownership remain unchanged. Broader endpoint/listener configuration is
not implied by this bounded change. The older proposal signatures below remain history;
the [current API](../../api-docs/neo-web.md#webserveroptions) replaces builder.Server.

[ASP.NET Core's Kestrel endpoint configuration](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/servers/kestrel/endpoints?view=aspnetcore-10.0)
provides the source baseline for combining configuration and code callbacks. Kestrel
also supports multiple listeners, protocol/TLS settings and endpoint reload, which
Neo.Web does not claim. Keeping only supported single-listener settings avoids
promising transport capabilities that do not exist. The cost is a smaller API and
restart requirement for listener changes. Bind/configure/DI lifetimes follow the
[Options foundation](options-foundation.md); malformed server settings are recovered
at Build as WebError.InvalidOptions rather than becoming terminal binding errors.

## First experimental implementation

Neo.Web is an experimental web framework built on top of
`System.Web.Http.HttpServer`. The author selected the context-handler hosting
slice on 2026-10-31. Its concrete
contract is documented in [Neo.Web API](../../api-docs/neo-web.md), with an evolving
[reference application](../../samples/web/README.md). The author clarified that the
web-facing context should be named `Neo.Web.HttpContext`, normal applications
should not need `System.Web.Http` imports, and Neo.Web remains experimental.

Long-term direction (author clarification, 2026-10-31): improve the underlying
primitives, especially HttpServer, and let WebApplication benefit through composition.
Keep connection ownership, transport scheduling and server completion policy below
Neo.Web; do not duplicate them in the application layer.

The intended experience is ASP.NET Core-like minimal APIs with services injected
into handler parameters. Explicit `context.Services` lookup in this first slice
establishes request-scope lifetime; it is not the final handler-binding experience.
The next handler slice should qualify mixed route/service parameters and preserve
scoped dependencies across awaited work before expanding binding convenience.

The first implementation uses a single optional Neo.Web assembly, a default owned
LoggerFactory, explicit listener options, MapContext returning Result<unit, WebError>,
and a shared WebError union. It does not introduce the proposed abstraction split,
WebLoggingBuilder, RouteHandlerBuilder or configuration-to-listener binding yet.
Internally it uses HttpServer's response callback so 405 responses can carry Allow
through existing public APIs; no transport extension or friend grant is needed.
The remaining sketches below preserve the broader proposal, not the implemented API.

## Implemented follow-on (2026-10-31 development)

The bounded follow-on now includes generic MapGet/MapPost with cached route,
context and service binding, the closed HttpResult<T> union, all-method Map,
terminal Run, and fixed-shape Use middleware. A single scope spans the outermost
middleware task, including work after next returns. The host and direct handler
tests share WebDemo.Logic. See the [implemented contract](../../api-docs/neo-web.md)
and [execution evidence](../validation/neo-web-generic-20261031/README.md);
query/body binding, general serialization and broader hosting remain future work.
The proposal sketches below retain their exploratory status.

## Baseline and deliberate differences

ASP.NET Core's [WebApplication and WebApplicationBuilder](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/webapplication?view=aspnetcore-10.0)
provide the composition and application model. Adopt that separation and familiar
MapGet/MapPost naming. General hosting, background services and host-environment
abstractions can be extracted later when a second concrete host needs them.

ASP.NET Core's [RequestDelegateFactory implementation](https://source.dot.net/Microsoft.AspNetCore.Http.Extensions/RequestDelegateFactory.cs.html)
inspects a handler's method and creates a uniform HTTP callback. Neo.Web follows
that adaptation model with a structural function parameter F. Its first invocation
path uses the existing checked boxed-call facility, rather than assuming an
expression compiler or runtime code generation service exists. Boxing and argument
arrays are costs; this is not a performance improvement claim.

[ASP.NET Core parameter binding](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/parameter-binding?view=aspnetcore-10.0)
is the semantic baseline for route, query, service and body inputs. Neo.Web starts
with fewer sources and result shapes. Unsupported shapes are gaps diagnosed at
startup, not new permanent platform restrictions. Retain neoCLR's documented
UTF-8 route semantics and typed recoverable errors; explicitly document their
differences from ASP.NET rather than implying full compatibility.

## Assembly and ownership boundaries

Place implementation in
`extensions/Neo.Web/src/Neo.Web/Neo.Web.rvnproj`, contracts in a sibling
`Neo.Web.Abstractions` project and tests under `test/Neo.Web.Tests`.
`Neo.Web.Abstractions` contains request context, endpoint binding/result contracts
and web errors; it references System.Runtime, System.Web and the DI/configuration/
logging abstractions as needed. `Neo.Web` owns builders, routing, invocation plans
and default integration, referencing the default extension implementations.
Keep JSON integration optional in `Neo.Web.Json`; it can depend on System.Data
without forcing every web application to carry JSON mapping.

The runtime remains independently usable. No dependency from System.Web to Neo.Web,
no new friend-assembly grant and no hosting-specific compiler primitive are proposed.
Do not introduce `Neo.Hosting` merely to hold a single implementation's lifecycle.

## Public API shape

The essential proposed surface is:

```raven
public class WebApplicationBuilder : Disposable {
    val Services: ServiceCollection
    val Configuration: ConfigurationBuilder
    val Logging: WebLoggingBuilder
    val Server: WebServerOptions
    func Build() -> Result<WebApplication, WebBuildError>
    func Dispose()
}

public class WebApplication : Disposable {
    static func CreateBuilder() -> WebApplicationBuilder
    val Services: ServiceProvider
    val Configuration: ConfigurationRoot

    func MapGet<F>(pattern: string, handler: F)
        -> Result<RouteHandlerBuilder, WebRegistrationError> where F: func
    func MapPost<F>(pattern: string, handler: F)
        -> Result<RouteHandlerBuilder, WebRegistrationError> where F: func
    func MapContext(method: string, pattern: string,
        handler: (WebContext) -> Task<Result<unit, WebError>>)
        -> Result<RouteHandlerBuilder, WebRegistrationError>

    func RunAsync(cancellationToken: CancellationToken = default)
        -> Task<Result<unit, WebRunError>>
    func Stop()
    func Dispose()
}
```

`WebLoggingBuilder` collects minimum level and provider registrations; its initial
`AddConsole()` convention is applied to the DI-owned LoggerFactory at Build.
`WebServerOptions` holds one validated address, port, backlog and HttpServerOptions.
Default to loopback port 5000 and backlog 128; default transport limits remain those
of HttpServerOptions. Explicit options override optional configuration keys
`Web:Address`, `Web:Port` and `Web:Backlog`. Invalid settings fail Build.
Multi-listener hosting and automatic HTTPS certificates are later work.

CreateBuilder initializes optional base/environment JSON and environment overrides
as of the author-directed 2026-11-13 followup below, superseding the initial empty
configuration design. It retains Information logging with no output provider.
An args-taking overload waits for a command-line provider and precedence contract.

Build constructs the configuration root, registers it as a borrowed DI instance,
adds the logging defaults, then builds the provider. It transfers owned resources
to the application only on success. It does not open a socket. A successful builder
is consumed; further Build returns an invalid-state error. Disposal before success
releases any builder-owned resources. Failure cleans up partial owned resources
and leaves the builder terminal; create another builder to retry. Existing
configuration providers that terminate on Load failure still terminate: WebBuildError
does not promise recovery from those faults.

Service registration is snapshotted by the provider. Configuration values remain
live through the root, but listener options, endpoint binding and DI registrations
are fixed for a run. Configuration reload must not silently restart listeners or
reclassify handler parameters. Caller-supplied service instances remain caller-owned.

Use standard Raven unions for recoverable web errors, preserving underlying causes:

| Error contract | Proposed cases |
| --- | --- |
| `WebBuildError` | InvalidState, InvalidOptions, Services(ServiceError). Configuration failures remain governed by the existing provider contract. |
| `WebRegistrationError` | InvalidState, InvalidPattern, InvalidBinding, DuplicateName. |
| `WebRunError` | Preparation(endpoint diagnostics), Listen(HttpError), Server(HttpError), InvalidState. |
| `WebError` | BadRequest, ServiceFailure(ServiceError), InvocationFailure(ReflectionError), InvalidResult, Transport(HttpError). |

Diagnostic cases carry a useful message and endpoint/parameter identity where
available. Preparation collects endpoint diagnostics before listening. These unions
describe supported recovery paths; terminal runtime faults remain outside them.

## Minimal application example

```raven
async func Main() -> int {
    use builder = WebApplication.CreateBuilder()
    builder.Server.Port = 8080
    builder.Logging.AddConsole()

    let Ok(app) = builder.Build() else { return 1 }
    use owned = app

    let Ok(_) = app.MapGet("/", () => "Hello from neoCLR") else {
        return 1
    }
    let Ok(route) = app.MapGet("/items/{id}", (id: int) => {
        return id.ToString()
    }) else {
        return 1
    }
    let Ok(_) = route.FromRoute(0, "id") else { return 1 }

    let Ok(_) = await app.RunAsync() else { return 1 }
    return 0
}
```

The annotation on `id` is needed to establish the lambda's signature: a generic F
alone provides no contextual parameter type. Locals otherwise use inference.
Explicit position-based binding makes this example independent of lambda parameter
name retention. Inference from a fully typed lambda or named function into F must
still be qualified through a separately compiled Neo.Web assembly. An explicitly
typed function local/type argument is an acceptable initial fallback.

## Registration and routing

**Historical proposal:** the position-based From* operations below are superseded
by the author's 2026-10-31 direction toward parameter binding attributes. See
[endpoint binding and ambiguity](#endpoint-binding-and-ambiguity-2026-10-31).
They are not implemented APIs.

MapGet/MapPost validate the route pattern and retain the handler. They return a
RouteHandlerBuilder with the following proposed configuration operations, each
returning `Result<unit, WebRegistrationError>`:

| Operation | Meaning |
| --- | --- |
| `FromRoute(position, name)` | Bind a parameter from a named route capture. |
| `FromQuery(position, name)` | Bind from a query key in the later query slice. |
| `FromServices(position)` | Resolve the parameter type from the request scope. |
| `WithName(name)` | Set a diagnostic endpoint name, unique within the app. |

Zero-based positions refer to public function parameters, excluding receivers and
captures. Reject out-of-range positions and conflicting source declarations.
Immediately invalid patterns return registration errors without adding an endpoint.
Final binding checks run when RunAsync freezes the registry, before listening;
late registration/configuration returns an invalid-state error. Fixable preparation
errors leave the application configurable. Once serving has started the application
is single-run, including after a listener failure; recreation is the restart path.

During normal serving, HttpServer owns recovery before dispatch. Like Kestrel's
[socket listener](https://github.com/dotnet/aspnetcore/blob/main/src/Servers/Kestrel/Transport.Sockets/src/SocketConnectionListener.cs),
it accepts again after a peer abandons a pending connection. neoCLR distinguishes
resource pressure because its providers bound socket, operation and timer slots.
A single delayed accept gives active exchanges time to release capacity. The
tradeoff is extra latency for queued clients during pressure. Exhaustion preserves
the typed transport cause on the server lifetime. The policy and loopback case are
documented in the [HTTP server reference](../../api-docs/http-server.md).

Reuse [RoutePattern](../route-parsing.md): compile patterns once, preserve its
case-sensitive literals, slash distinctions, percent-decoding and limits. There is
no new `{id:int}` syntax in the initial slice. For each method, literal segments
outrank parameter segments at the first differing segment. Equal-precedence
overlapping patterns are rejected before listening, including `/items/{id}` and
`/items/{name}`. Registration order does not break ambiguity. Implement comparison
from the parsed route structure; if no public segment inspection is available, add
a suitable routing contract or a validated library parser, not internal access.

A malformed request target produces 400. No path match produces 404. A matching
path without a matching method produces 405 with Allow derived from registrations.
Do not implement automatic HEAD-to-GET dispatch or OPTIONS in the first slice;
explicit method registration can follow. These routing policies are new framework
work; the existing routed sample's choice of 404 for unsupported methods remains
its own policy.

## Generic handlers and endpoint adaptation

`where F: func` accepts structural function types and retains their exact signature.
It does not allow an open generic body to write `handler(a, b)` for every F.
Neo.Web creates an endpoint-specific plan containing:

1. The retained bound function, including its receiver/captures.
2. Ordered parameter types, sources and conversion operations.
3. A supported result adapter selected from the closed return type.
4. A uniform `(WebContext) -> Task<Result<unit, WebError>>` callback.

The heterogeneous endpoint registry stores uniform callbacks and route plans. An
internal `Endpoint<F>` may retain F, or the checked invocation path may retain its
Object view; both preserve binding identity. Neither requires a Delegate base.
Wrap the dispatcher once in HttpServer's existing
`(HttpContext) -> Task<Result<unit, HttpError>>` callback.

Use the **Result-returning Object overload** of FunctionReflection.Invoke for the
initial boxed adapter. Argument binders produce exact supported boxes/references;
reflection errors remain explicit adapter failures. The development generic
`Invoke<F>` returns `ReturnType<F>` but panics on validation failure. It is useful
for typed forwarding, not required for the first endpoint dispatcher. A future
typed adapter can use it only after establishing the invocation contract.

Whole-signature declarations such as `func Invoke: F with args` solve a different
problem: exposing a callable method whose signature follows F. A route dispatcher
starts with an HTTP context and constructs arguments; it does not need to expose
that projected method. Neither parameter packs nor projected async methods are
prerequisites for the first Neo.Web implementation.

Build plans once per endpoint. Signature-only conversion helpers may be shared by
type, but a complete plan cannot be keyed solely by F: `(int) -> string` could bind
`id` on one endpoint and `page` on another. Include target/binding policy in cache
identity, and do not globally cache arbitrary request input.

## Parameter metadata and binding

Existing FunctionTypeInfo exposes ordered types and modes; its synthetic parameter
names are empty and attributes are absent. A function value's `Function` property
describes the actual bound target. That distinction is essential: structural type
identity must not depend on source parameter names.

Use explicit RouteHandlerBuilder metadata first. Otherwise infer special request
types, named route captures, registered services, then supported named query
scalars, in that order. In the first slice only route string/Int32, request context
and explicit service binding are enabled; later inference must preserve this
documented precedence. Never probe service availability by constructing services.
Use the build-time descriptor snapshot, or add a provider-neutral service-availability
query before offering inference with replaceable providers.

| Input | Initial policy and remaining work |
| --- | --- |
| Route `string` / `int` | Use Get/GetInt32; missing or invalid values produce 400 and do not invoke the handler. |
| `WebContext` / `HttpRequest` | Supply request-owned values; callers must not retain them past the request. |
| Reference service type | Resolve by TypeInfo from a per-request scope; missing explicit registration is a startup error, activation failure is a logged 500. |
| Query scalar | Follow-up library binder: define duplicate keys, decoding, empty/missing values and byte/count limits before enabling. |
| JSON body | Follow-up Neo.Web.Json binder; one body consumer, explicit body source initially, supported mapper types only, bounded input and media-type validation. |
| Nullable/default/Optional | Follow-up binding policy; function signatures alone cannot supply declaration defaults. Do not equate Optional with missing input without a specified rule. |
| CancellationToken | Later typed adapter or value-marshalling support; initially expose application-stopping cancellation through WebContext. Do not call it per-request disconnect cancellation. |
| ref/out, arbitrary value aggregates | Reject during preparation until explicitly supported by invocation and binding. |

Convenient name/attribute inference requires probes for named module functions,
instance methods, captured/noncaptured lambdas and compiler-generated adapters.
Verify names, defaults, annotations and closed generic types after import and native
retention. Target metadata currently has limitations for module-function attributes
and generated adapters. If a name is unavailable, return a useful preparation
diagnostic requiring explicit position binding; never guess by route order.
If compiler changes preserve declaration metadata through an adapter, keep that
metadata separate from structural signature equality and record its provenance.

## Results and asynchronous handlers

**Author direction, 2026-10-31:** Typed handler results are next-slice work toward
the C# minimal API experience. The representation may be either a sealed hierarchy
or a union; neither is selected by this first slice. Preserve the declared response
alternatives and their payload types through registration and result adaptation,
rather than requiring applications to erase them to an untyped response object.
HTTP result objects should themselves be typed at construction, including their
payload and response contract. A handler's sealed hierarchy or union describes the
alternatives among those already-typed results; registration does not retrospectively
add types to an untyped result object. Keep concrete result types through factories
and handler returns, even if execution eventually uses a uniform internal adapter.
The context-handler `Result<unit, WebError>` below remains the implemented contract;
it does not implement this richer response model.

The next result-adapter slice should qualify a concrete multi-result handler and its
awaited counterpart, define each alternative's status/body policy, and diagnose
unsupported alternatives at registration. Exhaustive handling and response metadata
must follow the chosen representation's actual compiler/runtime capabilities.
Nominal sealed result classes can use the existing reference invocation path;
union carriers or generalized closed result families need separate invocation and
async-adapter qualification. Do not equate an existing union declaration with
support for arbitrary union payloads through boxed reflection. This direction
supersedes treating the initial WebResult reference sketch as the final result model.

Return-shape adaptation is library policy. Inspecting a return type does not make
an open F's result statically awaitable or provide an existential `Task<T>` await.
Start with a finite set of concrete result adapters:

| Handler result | Proposed HTTP behavior |
| --- | --- |
| Non-null `string` | 200, UTF-8 text/plain, buffered owned content. Null is an invalid result and becomes a logged 500. |
| `WebResult` | Execute the explicit status/header/body policy. Initially framework-owned buffered results only. |
| `Task<string>` / `Task<WebResult>` | Cast to that exact supported Task shape, await, then use the same result policy. |
| `unit` / `Task<unit>` | Later 204 convention, gated on unit invocation qualification in all supported modes. |
| `T` / `Task<T>` arbitrary DTO | Later explicit JSON result adapters/codecs, not automatic reflection-based generic Task construction. |
| `Result<T,E>` | Explicit adapter with an application-selected error-to-response mapping; no universal E-to-status rule. |

`WebResult` is a proposed reference contract implemented initially by sealed
framework result classes returned by `Results.Text`, `Results.Empty(status)` and
`Results.Status(status, text)`. Their content is independent of request-scoped
services when execution completes. JSON adds `Results.Json<T>` only for qualified
mapper types. Arbitrary custom streaming result implementations are deferred.

The normalized context callback can return `Result<unit, WebError>` directly,
without sending that union through boxed handler reflection. Transport errors,
binding errors and application error results remain distinct. A bad client input
can become 400, an internal service/adapter failure a sanitized 500, and a configured
application error its selected status. Do not send reflection or service diagnostic
details to clients. Target Panic remains terminal and is not caught as a 500.

For a valid configured error response the HttpServer callback returns Ok so Serve
sends it. Returning HttpError from that callback closes the exchange instead of
generating an HTTP error response. Awaited handler cancellation must settle the
request scope through the existing Task outcome/cleanup facilities; qualify this
explicitly rather than assume exception-style finally semantics. A documented
outcome-observation adapter may use OnCompleted when cancellation bypasses ordinary
await continuation. Ordinary asynchronous handler code uses await.

## Application and request lifetimes

RunAsync prepares endpoints, opens HttpServer and awaits Serve. Stop requests the
application-stopping token and calls Close; the RunAsync task remains pending until
started handlers settle. Cancellation of RunAsync follows the existing cancelled
Task contract rather than inventing a WebRunError.Cancelled. Listener and startup
failures preserve their typed causes. Close currently ends connections immediately;
this is joined shutdown, not graceful response draining. A handler that never
settles can prevent completion. No forced managed-task abort is promised.

WebApplication.Dispose is idempotent after RunAsync has settled or before running.
It releases root services, then the application-owned configuration root. Calling
Dispose during an active run is a lifecycle misuse and must not free dependencies
under running requests: require Stop followed by awaiting the retained run task.
Async disposal and a general host's coordinated shutdown policy are later work.
Startup failure releases partial listener/run resources; the built application
retains its root services/configuration until Dispose. Caller-owned instances remain borrowed.

Each selected endpoint gets a scope and WebContext exposing Request, Services,
route values and ApplicationStopping. Keep the scope alive across awaited handler
execution and result materialization. The first slice admits only response content
that is fully materialized and independent of scoped resources before releasing
the scope. The raw transport context stays private to the dispatcher; MapContext
uses WebContext and its controlled buffered-response operations.

This restriction matters because [HttpServer.Serve](../../api-docs/http-server.md)
sends the response **after** the handler returns. Disposing a service-backed stream
at callback return would be premature. Before enabling streaming/custom content,
choose and qualify one of these ownership mechanisms:

- A general System.Web exchange-completion registration, invoked exactly once after
  content transfer/disposal or failure, retaining scope cleanup through shutdown and
  late callbacks. This is a managed HTTP-library contract unless implementation
  exposes a demonstrated runtime gap.
- A response-content ownership wrapper that releases the scope on disposal, only
  if all no-body, replacement, rejection, cancellation and late-response paths prove
  that disposal is sufficient and exactly once.
- A supervised Accept/Complete dispatcher that owns the scope until Complete settles.
  Existing APIs permit this but require reimplementing bounds, task observation and
  joined cleanup already provided by Serve; it is not the preferred first slice.

Do not retain every scope until server shutdown as a workaround. Do not promise
cleanup after terminal Panic beyond the platform's existing cleanup contract.
Logging initially uses explicit request/endpoint fields; Neo.Logging has no ambient
async scope flow. Concurrent HTTP progress remains cooperative serialized managed
execution, not a new shared-memory multithreading contract.

## Existing capabilities and required work

“Existing” below means repository development support, not a promise about every
published package or every combination of features.

| Capability | Current evidence | Neo.Web work or support gap |
| --- | --- | --- |
| HTTP dispatch and shutdown | [Serve contract](../../api-docs/http-server.md), [source](../../runtime/System.Web/src/System.Web/System/Web/Http/HttpServer.rvn) | Compose lifecycle and buffered responses in library code; completion-owned scopes for streaming need a further contract. |
| Route matching | [Route parser and executable evidence](../route-parsing.md) | Registry, precedence, ambiguity, 405 and binding plans are new library work. |
| DI scopes and runtime-type resolution | [DI contract](../../api-docs/dependency-injection.md) | Compose per-request lifetime. Native constructor retention remains required; generic implementation activation has limitations. Factories are an existing fallback. |
| Configuration and logging | [Configuration](../configuration.md), [logging](../../api-docs/logging.md) | Builder integration, options precedence and request diagnostics are new. Base/environment JSON and environment providers are present; ambient logging flow is absent. |
| Structural F constraints and retention | [Function-kind qualification](../validation/function-kind-constraint/README.md) | Generic method/class constraints exist; qualify actual Neo.Web lambda inference, separate-provider imports and callback lifetime. No nominal Delegate requirement. |
| Signature and target reflection | [Function reference](../../api-docs/functions.md) | Types/modes and bound Function metadata exist. Qualify parameter names/defaults/attributes and metadata roots; explicit binding avoids source-name dependency. |
| Checked boxed invocation | [Dynamic invocation evidence](../validation/dynamic-function-invocation/README.md) | Existing scalar/reference profile has interpreter/JIT/AOT evidence. The assembled HTTP adapter and retained return shapes still require qualification. No arbitrary aggregate marshalling. |
| ReturnType and typed Invoke | [Generic function method evidence](../validation/generic-function-methods-20261030/README.md) | Implemented development support, with interpreter consumers. Native signal execution is blocked by inhabited-unit boxing; do not infer full JIT/AOT qualification. Not required for the initial Object-overload path. |
| Async result processing | Existing ordinary Task/await and Serve | Concrete Task<string>/Task<WebResult> adapters are library work to qualify. Automatic arbitrary Task<T> adapters need generated closed code or an explicit typed adapter API; generic reflection alone does not provide this. |
| Unit and aggregate invocation | [Current projection limits](generic-function-methods.md) | Runtime/codegen unit boxing/unboxing qualification and broader value marshalling are needed for those boxed shapes. Avoid blocking the initial string/reference slice on them. |
| Automatic optimized adapters | No Neo.Web generator | Compiler/build-tool work only if selected: preserve source metadata, emit direct calls and retain specialized async/result adapters. Not required for correctness of the bounded reflection slice. |

Compiler-facing changes, if probes demonstrate a gap, belong behind the explicit
neoCLR Runtime Contract. General inference/emission fixes should be developed and
validated on Raven main and carried deliberately to `codex/neoclr`. Native-only
metadata support stays target-specific. Record semantic/emission changes in both
repositories' bridge/compiler docs and changelogs. Current projected signatures use
native format 6; CLI executable and neoIL text export are unsupported. CLI reference
documentation must use linked manual entries for unrepresentable signatures.
No new transport carrier or Runtime Contract capability is specified by this proposal.
The first hosting consumer exposed a native codegen capacity limit: type-shape
reflection duplicated equal flag-result bodies per token. Sharing those bodies
retains token checks, selector validation and the existing per-method bound; it
does not change Raven metadata or the reflection contract.

## Alternatives and tradeoffs

| Approach | Benefit | Cost and decision |
| --- | --- | --- |
| Fixed WebContext callback only | Fully known call shape, no handler reflection | Useful initial host acceptance and escape hatch, but does not deliver automatic parameter binding. |
| Generic F with checked boxed invocation | Any admitted arity through one registration API; captures retained | Per-request array/boxing and limited marshalling; chosen bounded minimal API baseline. |
| Arity-specific typed overloads | Direct calls and explicit typed binders/writers using existing generics | Overload growth and inference ambiguity; useful optional fallback, not the sole long-term public model. |
| Generated endpoint adapters | Direct binding/invocation and explicit metadata retention | Build integration, compiler/tool coupling, code size and diagnostic work; consider after measuring the baseline. |
| New Delegate base or variadic generics | Could change the expression of the problem | Neither is necessary for this design; would expand runtime/language scope without removing HTTP policy work. |

Preserve validated route/input primitives internally and create public wrappers only
where they add meaning. Reuse supplied configuration/metadata, cache endpoint plans,
and avoid reflection per request beyond the initial invocation path. Measure before
claiming typed generation or fewer wrappers improve throughput or allocation.

## Bounded implementation and validation sequence

1. **Hosting and explicit context endpoint.** Implement builder ownership, frozen
   registry, route matching and buffered MapContext responses over Serve. Test build
   failures, registration freeze, 400/404/405, stop/join and disposal ordering with a
   real HttpClient consumer. No new compiler machinery should be assumed necessary.
2. **Generic scalar/reference handlers.** Add MapGet<F>/MapPost<F>, explicit route
   positions, scoped reference services, checked invocation and string/WebResult
   output. Probe named functions, typed lambdas, captures and a separate provider
   assembly in interpreter/JIT/AOT. Reject unsupported signatures before listening.
3. **Concrete async handlers and metadata convenience.** Qualify Task<string> and
   Task<WebResult>, cancellation cleanup, service disposal after awaited use, and
   name-based binding where target metadata survives. Add startup diagnostics and
   explicit-binding fallback for missing metadata. Fix only demonstrated compiler
   or native metadata gaps.
4. **Broader binding/results and streaming.** Add query/JSON policies, explicit
   application Result adapters and unit results as their prerequisites pass. Add
   completion-owned scopes before service-dependent streaming. Keep general hosting,
   middleware/filter pipelines, auth, OpenAPI and arbitrary Task<T> generation out
   of the first acceptance slice.

Use descriptive NeoClr.Testing tests for framework behavior and thin host harnesses
only for independent HTTP peers, packaging and execution-mode orchestration. Include
negative controls: equal F with different parameter names, ambiguous patterns,
invalid scalar input without handler entry, unsupported ref/out/aggregate shapes,
missing metadata, DI activation failure, exact-once disposal and cancelled tasks.
Exercise overlapping requests to detect scope reuse and closure-rooting errors.
Use a subprocess for terminal-fault assertions; do not disguise Panic as recovery.

Before public API delivery, add RavenDoc selection, XML summaries, signatures,
errors and examples, matching reference artifacts and manual coverage for any
unrepresentable generic signatures. Publish feature content only from tested
samples, clearly marking development scope. This proposal does not require a website
build. Baseline HTTP/allocation measurements become relevant when choosing the
optimized adapter path; no benchmark is needed to establish this design document.

## Pipeline direction and bounded terminal registrations (2026-10-31)

The author requested a way to handle any request, with or without a route pattern,
and to think of Neo.Web as a pipeline with future middleware, similar to ASP.NET
Core. The [ASP.NET Core middleware contract](https://learn.microsoft.com/aspnet/core/fundamentals/middleware)
uses terminal Run handlers and wrapping middleware with a next continuation.
Its Map middleware branches by path prefix; endpoint routing is a separate concern.

Neo.Web's bounded foundation uses the existing structural context function shape:

```raven
(HttpContext) -> Task<Result<unit, WebError>>
```

`Map(pattern, handler)` registers a full route pattern for every method. `Run(handler)`
sets the one terminal, unpatterned stage; `RunAsync` still owns listening/lifetime.
Malformed targets terminate with 400, method-only mismatches with 405, and unmatched
paths reach the terminal handler (or default 404). Both terminal and endpoint
handlers use the same scope and response-completion adapter. Empty terminal route
values are obtained once through the public route matcher and reused; request
paths are not reparsed to manufacture an empty match on the hot path.

A method-specific route wins over an all-method route at equal pattern precedence.
Overlapping all-method routes of equal precedence reject. The terminal stage is
configured once and always follows routing, independent of registration order.
These are deliberate bounded differences from an ordered middleware builder and
path-prefix Map: predictable routing now, but no arbitrary pipeline insertion yet.

Future `Use` can wrap a fixed next function with the same context/result contract.
Define before/after ordering, short-circuiting, scoped lifetime across the whole
pipeline, cancellation and response completion before adding it. Generic endpoint
binding remains an adapter into this terminal contract; it is not the pipeline
contract itself. General hosting and streaming are still separate work.

The author then explicitly requested middleware implementation in this slice.
`Use(handler)` now takes `(HttpContext, next) -> Task<Result<unit, WebError>>`, where
next has the terminal function shape above. RunAsync composes immutable wrapper
steps once, reversing the registration list to make the first middleware outermost.
The innermost step performs validation/routing/terminal handling. A single request
scope and response adapter surround the complete composed pipeline; post-next work
therefore retains scoped services. RouteValues starts empty and is populated by
routing on the same context. Failure and cancellation remain observable through
the task/result contract. Middleware may short-circuit before routing.

Call next at most once with the supplied context and await it. Retained/reentrant
continuations and fire-and-forget execution are outside the contract. No general
middleware service activation, explicit UseRouting insertion or branch-builder API
is introduced. WebDemo's LogRequest function demonstrates before/after logging;
framework tests cover ordering, short-circuiting, failure, cancellation and scope
lifetime with real HTTP requests.

## Common result members (author direction, 2026-10-31)

The author clarified that unions allow members: `HttpResult<T>` can expose common
response properties, such as `StatusCode`, by projecting information from its active
case. The current union need not become a class hierarchy to provide that contract.
The status property exhaustively maps Ok to 200, Created to 201, BadRequest to
400 and NotFound to 404 while retaining typed case payloads.
The bounded follow-up now implements `val StatusCode: int` with that exhaustive
projection and uses it in the response writer. The integer follows the existing
HttpContext response methods without requiring a transport namespace import.

Keep sealed/closed class hierarchies as a future alternative, evaluated for their
own requirements rather than as a prerequisite for common result members. Unlike
nominal result interfaces/classes, union members can share the exhaustive case
model already used by direct handler tests. Additional common properties remain future design work: require information that
is meaningful for every case and preserve the typed case payloads. No mutable
status override or replacement of the union with a class hierarchy is introduced.

## Variant enforcement and ASP.NET Core familiarity (2026-10-31)

The author clarified the purpose: resemble ASP.NET Core result types while enhancing
variant enforcement. ASP.NET Core already supports typed results and
[`Results<T1, ..., Tn>`](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/responses?view=aspnetcore-10.0#resultstresult1-tresultn),
which reject return types outside the declared alternatives and retain endpoint
metadata. Neo.Web should preserve that familiar typed-response experience rather
than claim that ASP.NET Core has no compile-time variant checking.

The intended additional benefit is Raven's language-level closed variants,
typed payload patterns and exhaustiveness checking, with common members derived
from the active case. The current `HttpResult<T>` closes the four supported cases
and fixes each case's status; it does not yet let each endpoint declare a narrower
subset or different payload types per alternative. Those richer result sets remain
future design work, together with any sealed-hierarchy alternative. The tradeoff
of the present union is that adding a case affects exhaustive consumers, and every
handler returning it advertises all four alternatives. Status projection alone
must not be described as completing that broader goal.

## Middleware registration consistency (development, 2026-10-31)

The author selected `TMiddleware : Middleware`, with `Middleware` an interface,
and requested middleware consistency before endpoint signature ergonomics.
The implemented typed path is `UseMiddleware<T>()`; the existing
`Use(handlerFunc)` remains the direct function-value path. Both compose
through exactly the same `(context, next) -> Task<Result<unit, WebError>>` pipeline.
The interface's `InvokeAsync` method has those same inputs and output.

Resolve the registered concrete middleware type from the request's service scope
when its stage is reached. Constructor dependencies therefore follow DI lifetimes;
short-circuited downstream middleware is not activated. The outer pipeline already
keeps the scope alive through post-next work and cancellation. Missing registration
or activation errors should propagate as WebError.Services and use the existing
sanitized failure response. Register services explicitly; pipeline registration
should neither mutate an already built provider nor instantiate scoped middleware
at startup. No method-name reflection or convention activation is needed.

This follows ASP.NET Core's [interface-based middleware activation](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/middleware/extensibility?view=aspnetcore-10.0)
in preferring strongly typed invocation and request-scoped resolution. The bounded
Neo.Web adapter can reuse its public DI service scope without introducing a separate
middleware factory service. A factory replacement/activation policy remains a later
extension point if needed. Function captures remain caller-owned; typed middleware
lifetime/disposal follows its DI registration. Neither form gains reentrant next,
retained continuations or independent scope ownership.

After that slice, review endpoint signatures: sync versus async typed results,
explicit context versus injected parameters, route/query/body/service binding and
startup diagnostics. Preserve the cached registration plan and structural function
contract. ASP.NET Core familiarity is the target, but unsupported binding families
remain gaps rather than silently guessed semantics.

## Endpoint binding and ambiguity (2026-10-31)

The author requests request-parameter binding and DI injection, including special
parameters for HttpContext, HttpRequest, HttpResponse and CancellationToken. They
clarified that explicit overrides are **binding attributes**, named FromBody and
FromServices, with the necessary source attributes to resolve ambiguities. This
supersedes earlier helper-method wording. FromRoute and FromServices are now
implemented in the descriptor slice below; query/header/body families remain planned.

The next binding slice should preserve the familiar [ASP.NET Core ordering](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/parameter-binding?view=aspnetcore-10.0):
explicit source attributes, special framework types, supported scalar route/query
conversion, registered services, then supported body binding. The author selected the ASP.NET Core `FromServices` spelling.
Explicit attributes select a source rather than merely influencing a heuristic.
Conflicting source attributes and unsupported source/type combinations should fail
registration with parameter-specific diagnostics, never be silently ignored.

| Proposed parameter attribute | Ambiguity resolved |
| --- | --- |
| `FromRoute` | Select a route capture, with an optional external-name override. |
| `FromQuery` | Select a query value even when its name matches a route capture. |
| `FromHeader` | Select a header, including an external-name override. |
| `FromBody` | Select body deserialization rather than DI or scalar query inference. |
| `FromServices` | Select DI even when the type/name could bind from request data. |

Add form-specific attributes when form binding is actually supported; do not ship
an attribute whose binder cannot honor it. Keyed service selection, repeated query
values, optional/default parameters and null/empty-body policy require explicit
contracts and tests. Keep one consuming body binding per endpoint unless an
intentional shared-body model is introduced. Parsing/required-data failures should
produce sanitized client errors before invoking the handler; DI activation failures
remain server errors. Attribute constructors and allowed targets must be reflected
and cached at registration alongside the function signature, not reread per request.

### Existing foundations and required work

- HandlerPlan already caches function metadata, parameter names and route/service
  plans; it binds Neo.Web.HttpContext, named string/int route values and remaining
  reference-type services. There is no query/body/header inference yet.
- ParameterInfo exposes GetCustomAttributesData. Qualify parameter attributes on
  bound module functions, bound instance methods and imported function values in
  interpreter/JIT/AOT before relying on this bridge for binding attributes.
- HttpContext already retains the request. Response injection needs one stable
  response identity shared with the context: current 405 handling replaces its
  private response, so exposing that object blindly would leave stale aliases.
  Preserve the context's response-validation and lifetime rules when defining the API.
- CancellationToken should reflect request abort, as in ASP.NET Core, independently
  of ApplicationStopping. HttpServer currently exposes application/operation tokens
  but no public request-abort token on its context. Improve that primitive and
  qualify disconnect/stop/cleanup behavior before claiming equivalent injection.
- DI has no public nonactivating registered-service probe. Add an explicit provider
  capability or retain registration metadata before inferring service versus body;
  do not instantiate scoped services at startup merely to choose a binding source.
- Keep simple handlers free of transport imports. Decide how explicitly typed
  request/response parameters are presented through Neo.Web without introducing
  unnecessary duplicate request/response objects or claiming aliases already exist.

After middleware activation is qualified, the bounded endpoint implementation can
start with special parameters whose lifetime/identity is already supported and
FromServices plus route/query/header attributes. Body deserialization and request
abort need their own primitive/metadata checks. Keep sync/async handler inputs and
typed-result outputs consistent; richer result subsets and serializers remain
separate from inferring where an argument comes from.


Middleware registration returns `Result<WebApplication, WebError>` from `Use` and
`UseMiddleware`, permitting composition while preserving recoverable failures.
This does not imply all registration methods should return the application:
ASP.NET Core's [MapGet source](https://source.dot.net/Microsoft.AspNetCore.Routing/Builder/EndpointRouteBuilderExtensions.cs.html)
returns an endpoint convention/route-handler builder. Neo.Web retains unit results
for Map* in this slice; endpoint-specific configuration is future work. WebDemo
prefers separate `MapGet(...)?` statements. Conditional access (`?.`) continues to
map members into carriers; postfix `?` is the separate propagation operation.

The author subsequently selected the shorter generic name `T`: `UseMiddleware<T: Middleware>()`.


## Registration-owned descriptors and binding overrides (development, 2026-10-31)

The endpoint descriptor owns the parsed route, precedence, method and cached
execution callback. Generic handlers inspect Function, parameters, source attributes
and result shape before publication. The same parsed route feeds binding validation
and routing; it is no longer parsed independently by both paths. Failed descriptor
construction leaves the registry unchanged. Request argument arrays and services
remain request-owned, including overlapping async calls.

The bounded binding extension implements FromRoute and the author-selected
FromServices. It follows ASP.NET Core's [FromRoute Name property](https://raw.githubusercontent.com/dotnet/aspnetcore/main/src/Mvc/Mvc.Core/src/FromRouteAttribute.cs)
and [explicit service selection](https://raw.githubusercontent.com/dotnet/aspnetcore/main/src/Mvc/Mvc.Core/src/FromServicesAttribute.cs).
Name is a nullable mutable attribute property; null uses the parameter name.
Explicit selection precedes context/route/service inference. Conflicting source
attributes, missing captures and unsupported source/type combinations fail at
registration. Missing services remain a request activation error, not startup
activation. Explicit string service binding resolves a scalar/route ambiguity.

Current limitations remain visible: only parameter targets are admitted, route
names follow the existing case-sensitive HttpServer primitive (ASP.NET Core uses
case-insensitive names), and the framework does not yet expose common binding
metadata interfaces for custom providers. Query/header/body families need their own
binding plans and tests. In particular, future body inference needs a nonactivating
DI service probe and a cached serializer contract; do not activate scoped services
or inspect serializer properties on each request to infer a source.

This slice removes duplicate registration parsing and validates cached source
selection. It does not claim a throughput improvement: routing still scans endpoint
patterns, route values use named lookup, and checked dynamic invocation, argument
arrays/boxing and DI activation remain request costs. A prepared invocation adapter
and a route lookup index require separate runtime/primitive work and measurements
against direct HttpServer before claiming low-overhead parity.


Author clarification: use ASP.NET Core as a researched reference, not a mandatory
blueprint. The service/body inference requirement is a nonactivating availability
probe; a separate .NET-shaped IServiceProviderIsService interface is not required.
NeoCLR can expose the capability through an existing provider contract or a separate
capability. The former is simpler for consumers but changes provider implementations;
the latter supports optional provider capabilities but adds discovery and fallback
policy. Choose and qualify that contract with the body-inference slice. Do not infer
availability by resolving a service at registration. ASP.NET Core's
[factory implementation](https://raw.githubusercontent.com/dotnet/aspnetcore/main/src/Http/Http.Extensions/src/RequestDelegateFactory.cs)
is evidence of the separation between probing and request-time activation.

## Query/body and DI binding implementation (2026-10-31)

The author expanded the DI slice to query and request-body binding and identified
ASP.NET Core-like foundational behavior across interpreter/JIT/AOT as the goal,
including measured overhead against HttpServer. The implementation uses explicit
source overrides, framework values, scalar route/query binding, nonactivating DI
availability, then inferred POST JSON bodies. GET bodies require FromBody.

Primary comparison: [ASP.NET Core parameter binding](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/parameter-binding?view=aspnetcore-10.0)
and [IServiceProviderIsService](https://github.com/dotnet/runtime/blob/main/src/libraries/Microsoft.Extensions.DependencyInjection.Abstractions/src/IServiceProviderIsService.cs).
Neo puts IsService on the existing provider: no extra capability service or
fallback activation is needed, at the cost of requiring custom providers to
implement the probe. Availability is not an activation guarantee.

Body plans cache constructor/property descriptors rather than repeatedly using
the serializer's metadata enumeration. The bounded DTO/scalar mapper keeps
case-insensitive web property matching, ignored unknown fields and constructor
defaults for omitted fields. Existing strict UTF-8 JSON limits remain visible;
arrays, nullable/defaulted endpoint parameters and general converters remain gaps.
Prepared invocation, transport-owned request-abort notification and comparative
benchmarks remain separate completion items; no throughput improvement is claimed.

## Request-abort cancellation (2026-10-31 development)

The next bounded slice follows ASP.NET Core's special CancellationToken parameter:
registration caches a framework binding, and invocation supplies the request's
`HttpContext.RequestAborted`. It is independent of `ApplicationStopping`.
Neo.Web now uses HttpServer's context callback so the request, response and
cancellation authority all belong to the same transport exchange. JSON body reads
also receive that token. Cancellation remains cooperative; shutdown joins handlers
and cannot force a handler that ignores cancellation to finish.

The transport context lazily starts a nonconsuming
`Socket.WaitForReadClosure(CancellationToken)` observation. TCP receive EOF or an
error closes the exchange and requests cancellation. Explicit Close and server
shutdown do the same. Successful response completion stops the observation without
cancelling the request token, including when the connection is reused. The observer
shares the existing 64-operation budget, admits one observer per socket, can coexist
with send/receive, and has no implicit transfer timeout. Cancelling the observation
preserves the socket. An admission failure aborts the monitored exchange rather
than silently leaving a requested signal unmonitored.

Comparison: [ASP.NET Core HttpContext guidance](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/use-http-context?view=aspnetcore-10.0)
identifies RequestAborted as the request disconnect/abort signal and binds it to
minimal handler CancellationToken parameters. [Kestrel HttpProtocol](https://github.com/dotnet/aspnetcore/blob/main/src/Servers/Kestrel/Core/src/Internal/Http/HttpProtocol.cs)
likewise creates its cancellation source lazily and suppresses cancellation after
normal completion. neoCLR's current property is read-only: transport ownership
avoids ambiguous replacement/lifetime rules, at the cost of not supporting the
ASP.NET Core feature override yet.

This provider observes TCP receive closure with peek; unread socket bytes delay
EOF observation. It does not consume request bodies or interpret TLS close_notify.
Queued TLS records can therefore delay notification too. This is a documented
transport gap, not a claim of complete Kestrel disconnect parity. HTTP tests target
plain loopback TCP. No nominal delegates or Raven compiler changes are introduced by this
slice. Dynamic invocation now admits exact boxes of owned value records as
arguments, using the same ordinary boxing/unboxing already used for record
results. This closes the runtime marshalling gap for CancellationToken, including
its managed source reference. Borrowed views, coercion and ref/out copyback remain
excluded. Like .NET DynamicInvoke, a boxed struct preserves its declared value
type; validation occurs before target execution. neoCLR keeps its existing Result
validation contract instead of adopting DynamicInvoke's exception contract.

### Revisit platform boundaries as usage develops (author direction, 2026-10-31)

The author explicitly identified System.Web.Http and Neo.Web as boundaries to
revisit in later platform development: determine what belongs where, identify the
right primitives, and develop further abstractions at the appropriate level.
The current placement is provisional rather than a permanent layering commitment.

For this slice, socket closure observation is a transport capability, the HTTP
context owns the request lifetime, and Neo.Web binds that lifetime into endpoint
parameters. This is a working division to validate with consumers. Future review
should use concrete application needs, duplication, ownership/lifetime constraints,
.NET comparisons and measured costs to decide whether responsibilities should
move or a new abstraction is warranted. No namespace reorganization or generalized
hosting abstraction is implied by the current implementation or this direction.

The author further clarified that some abstractions belong in System.Networking.
Review should therefore span Networking, HTTP and Neo.Web, not assume every shared
capability belongs in the HTTP layer. The desired public experience follows .NET
API structure, naming and ergonomics, while permitting deliberate improvements
and adaptations to neoCLR's architecture. A proposed difference should identify
its benefit, costs and validation; incomplete parity remains a gap rather than an
improvement by definition. This extends the boundary-review direction and is
consistent with the platform's existing research-backed design convention.

## Default application settings (development, 2026-11-13)

`WebApplication.CreateBuilder(environmentName: string? = null)` and
`WebApplicationBuilder(environmentName: string? = null)` expose the selected
`EnvironmentName: string`. An explicit argument wins; otherwise
DOTNET_ENVIRONMENT precedes ASPNETCORE_ENVIRONMENT, with Production as the
fallback (also for an empty selected name). Names containing a slash, backslash
or NUL fault. The default provider order is optional `appsettings.json`, optional
`appsettings.{ENVIRONMENT}.json`, then unprefixed environment variables. Later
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


## Endpoint-specific result unions (author direction, 2026-12-10)

The author requested `Results<T1, T2>` to replace the fixed HTTP outcome union,
then selected a reasonable range of arities, descriptive result parameters,
no backward compatibility, convenient direct matching, the `Neo.Web.Http` module,
and `HttpResult` as the contract name. ASP.NET Core is the behavioral reference;
its minimal-endpoint names and structure are not mandatory.

The baseline is ASP.NET Core's [Results API](https://learn.microsoft.com/en-us/dotnet/api/microsoft.aspnetcore.http.httpresults.results-2)
and [implementation](https://github.com/dotnet/aspnetcore/blob/main/src/Http/Http.Results/src/ResultsOfT.Generated.cs):
closed alternatives, implicit concrete-result conversion, active-result inspection,
and execution delegated to that result. neoCLR uses standard Raven parenthesized
unions, arities two through six, with `TResult1` through `TResult6` constrained to
`HttpResult`. They preserve direct return syntax and add transparent exhaustive
matching. `Ok<TValue>` and `Created<TValue>` supply typed Value and Deconstruct;
qualified `Neo.Web.Http.Ok(let value)` avoids the standard Result.Ok name collision
without spelling the inferred payload type. The benefit is ordinary Raven tests
that destructure handler returns without a server or downcasting the carrier.
The cost is reliance on Raven's parenthesized-union construction and pattern contract.

`HttpResult.StatusCode` makes every supported outcome directly inspectable before
execution. ASP.NET Core instead exposes optional status metadata through a separate
interface. Requiring it here is convenient for fixed-status results but excludes
results whose status is unknown before execution; revisit it when such results
are supported. The initial union slice retained the UTF-8 text writer, leaving
JSON output as a gap against ASP.NET Core. The subsequent result-mapping slice
below adds bounded JSON output; unsupported values report InvalidOptions while
typed values remain inspectable. OpenAPI metadata remains a gap.

The task adapter uses `System.Concurrency.Tasks.TaskCompletion`, implemented by
Task<T>, to observe cancellation and read its completed value without knowing T.
An initial reflective GetResult adapter could not pass native code generation:
ReflectionInvoke is not lowered by the native backend. The completion contract
avoids that dependency and a growing list of hard-coded closed task types.
It inherits the existing completion callback contract, adding IsCancelled and
GetResultValue; custom compiler awaiters need not implement it. Ordinary application
code still awaits typed tasks. Compared with [.NET's typed awaiter result](https://learn.microsoft.com/en-us/dotnet/api/system.runtime.compilerservices.taskawaiter-1.getresult),
this is an explicit erased-value adapter contract: it boxes value results and
retains reference identity. Reading a pending or cancelled task retains neoCLR's
existing terminal GetResult behavior; the adapter checks cancellation first.
The cost is a public infrastructure interface and per-request promise/adapter,
plus boxing for value results. No allocation or throughput improvement is claimed.
Native metadata and ordinary
Raven union/interface emission are unchanged. No bootstrap compiler dependency or
new CLI bridge encoding is introduced. Importing the constrained value union required
a metadata-library correction: local and imported generic value owners now retain
the same nominal interface bounds; unrelated arguments still reject. Arity six bounds API repetition; nested
result unions can represent larger compositions.

Native qualification also exposed separate backend dependencies: zero-default
value arrays, interface retention through generic boxing, and interface-method
selection for boxes generated by dynamic function invocation. Each is qualified
and committed independently before the Web API slice; see the linked
[qualification report](../validation/web-results-20261210/README.md). They restore
existing managed semantics and introduce no HTTP-specific backend rules.

### Proposal: standard Result and Option endpoint returns (2026-12-10)

The author proposes a later adapter for handlers returning ordinary System.Result
and System.Option values, in addition to HTTP-specific results. This is exploratory
future work, not an implemented endpoint signature or a prerequisite for the
current Results union change. The current neoCLR source spells the optional carrier
System.Optional and the error case Result.Failure; the proposal uses the author's
Result.OK/Error and Option terminology and does not authorize renaming core APIs.

Requested Result mapping: success becomes HTTP Ok; an error becomes an Internal
Server Error response unless a mapping for the error payload selects a more specific
HTTP response. Default error responses should remain sanitized. The author subsequently generalized this to a pipeline conversion step, then
proposed implementing that step as built-in middleware which resolves the mapper
from DI. A registered mapper handles a handler return type when a mapping exists, with defaults
for each HTTP method and an explicit registration selecting a specific mapper.
Result and optional values become built-in mappings within that mechanism rather
than special endpoint signatures. Already-formed HttpResult values should pass
through unchanged (assistant proposal). Exact registration contracts, precedence
when several mappings apply, missing-mapper diagnostics, DI lifetimes, async
adaptation, payload serialization, and Option Some/None behavior remain design
questions. The middleware/result handoff, its placement relative to other middleware, and
whether selection uses declared or runtime return types also remain open.
Method defaults must not imply unapproved status choices for individual
verbs; those mappings still need definition and tests. Do not silently classify every recoverable failure as a
particular client error or expose its diagnostic payload. Compare the eventual
adapter with ASP.NET Core result conversion and existing neoCLR failure contracts.

### Built-in result mapping (author-selected implementation, 2026-12-10)

The author subsequently selected the above proposal for implementation and chose
200 for payloads, 204 for unit, 404 for Optional.None and an empty, sanitized 500
for unmapped errors. This supersedes its proposed status, without renaming
System.Optional or Result.Failure. These are development APIs, not a published release.

The built-in ResultMappingMiddleware wraps the route dispatcher inside user
middleware. HandlerPlan binds/invokes/awaits and stores an HttpResultMapping on the
request context. The mapping stage consumes it once, awaits the selected mapper,
then executes its HttpResult before outer middleware resumes after next. Manual
MapContext handlers, unmatched routes and short circuits do not create an outcome
and therefore do not resolve a mapper. The request scope owns factory-created
mappers through both mapping and result execution, including awaited work.

Selection at each normalization step is explicit:

1. An existing HttpResult passes through unchanged, including an error payload.
2. Look for an HttpResultMapper keyed by HttpResultMapperKey(runtimeType, method),
   then HttpResultMapperKey(runtimeType), when a non-null runtime type differs from
   the declared type. Look for the same two keys using the declared type next.
3. Unwrap standard Result success or Optional.Some and repeat; Result.Failure
   becomes Error, Optional.None becomes Missing, retaining the declared payload
   type. Error and Missing are not recursively unwrapped. A registration for the
   whole carrier takes precedence over normalization. Normalization is bounded
   to 16 iterations to reject pathological nesting.
4. Resolve HttpResultMapper keyed by HttpMethod, then the unkeyed mapper. Known
   methods have a default wrapper which resolves the unkeyed mapper in the current
   request scope. Registering a method mapper replaces only that method's policy;
   registering an unkeyed mapper replaces the shared fallback, including custom verbs.

Keys use exact type equality and HttpMethod's case-insensitive equality. There is
no base-type/interface scan. DI's existing last-registration and lifetime contracts
apply. Defaults use TryAdd, so application registrations made before Build survive.
Activation errors are propagated, not treated as missing registrations. A mapper
may return WebError; ordinary pipeline error sanitization and cancellation handling
remain in force. A null mapped HttpResult is rejected. Built-in missing/error
responses contain no diagnostic payload.

Null is a present payload and produces JSON null with 200; it does not mean None.
Strings use UTF-8 text/plain. Other supported values use the existing bounded JSON
serializer, including explicit Ok<T>/Created<T>. DTO members require the existing
native reflection retention. Unsupported serialization returns a recoverable
WebError and the pipeline sanitizes it. Status codes which forbid a body skip
serialization. A configured 201 does not invent a Location header. HEAD body
suppression remains the transport's responsibility.

The comparison is ASP.NET Core's [minimal API return contracts](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/responses?view=aspnetcore-10.0):
strings use text/plain, other supported values use JSON, and explicit results
execute their own response behavior. NeoCLR deliberately adds ordinary standard
union normalization and DI-keyed method/type policies rather than relying on CLR
reflection or implicit HttpResult conversions. Benefits are domain-handler testing
without HTTP context and application-controlled error policy. Costs include a
pending outcome object, mapper resolution, wrapper normalization, boxing, and the
public ResultValue/OptionalValue infrastructure interfaces; no throughput claim
is made. .NET [DI lifetimes](https://learn.microsoft.com/en-us/dotnet/core/extensions/dependency-injection/overview)
remain the baseline for scope ownership. Stable Raven main is the compiler baseline;
no bootstrap-only compiler support or new bridge encoding is introduced.

### Next proposal: negotiated formatting and request deserialization (2026-12-10)

After selecting result mapping, the author requested a follow-up review of content
negotiation: JSON as the default serialization format, opt-in XML or custom
formatters, consumer-selected formats when enabled, and a response when the requested
format is unsupported. The author also anticipated explicit HTML results for future
web frameworks. Their conceptual boundary is that HttpResult applies its data to
HttpContext.Response (HttpServerResponse), with serialization in between and the
reverse operation for incoming request content.

The assistant proposed keeping mapper selection separate from formatter selection:
a mapper chooses response semantics, while a payload-bearing HttpResult delegates
body serialization to a negotiated formatter. Accept would select an enabled output
formatter; no acceptable enabled representation would produce 406. Input formatters
would be selected by Content-Type, with unsupported media types producing 415.
Explicit text/HTML/custom-content results would retain their own content contracts.
These are proposed semantics for the next slice, not implemented behavior here.

The follow-up must research primary HTTP/framework contracts and define Accept
quality values, wildcards, absent headers, default selection, enabled-formatter
registration/lifetimes, response Content-Type/Vary, explicit-result precedence,
charset handling, input validation/error ownership and bounded serialization.
Current output writing supports text and the existing JSON serializer; it does not
negotiate Accept or expose XML/custom formatter registration. Current request
binding remains its existing JSON-only contract. No formatter API is promised by
the result-mapping API snapshot.

The author further proposed an explicit content type on HttpResult to select the
response format when the request specifies none, even with JSON as the default.
The assistant agreed that a payload result's explicit media type should select an
enabled formatter before the JSON fallback, not merely relabel serialized JSON.
Already-formatted HTML can supply text/html directly. The behavior of an explicit
result media type conflicting with Accept, or selecting a formatter which is not
enabled, remains part of the follow-up design rather than a shipped contract.

The author clarified that negotiation mainly applies to object serialization;
manual application logic should remain able to override it. The assistant agreed
that a custom HttpResult can apply its own status, headers, content type and body
and bypass the default serialization/negotiation path. This remains a direction
for the follow-up formatter work, not new negotiation behavior in this slice.

### Negotiated output and endpoint metadata direction (2026-12-10)

The author selected strict Accept handling: an object result's explicit media type
constrains representations but does not override an incompatible Accept header.
The author also asked for future OpenAPI support through endpoint descriptors,
and room for a Neo.Web-specific design loosely modeled on ASP.NET Core. The
assistant interpreted the author's phrase “with all the legacy from before” as
“without carrying over the legacy”; that interpretation is not a verbatim correction.

This bounded implementation selects **response formatting first**. Request body
binding retains its JSON plan and 415 behavior. General input formatter registration,
a reusable XML serializer, public endpoint metadata and OpenAPI generation remain
separate follow-up slices. The XML consumer demonstrates opt-in formatters for a
small integer vocabulary; it does not claim general XML DTO or schema support.

Research retrieved 2026-12-10:

- [RFC 9110 §§12.5.1 and 12.5.5](https://www.rfc-editor.org/rfc/rfc9110.html#name-accept)
  supplies Accept quality, specificity and Vary semantics. A specific q=0 exclusion
  overrides a positive wildcard. Output selection must not simply pick the largest
  matching weight without first determining each representation's most specific range.
- [ASP.NET Core 10 formatters](https://learn.microsoft.com/en-us/aspnet/core/web-api/advanced/formatting?view=aspnetcore-10.0)
  offer configured serializers and optional 406 responses. Neo.Web deliberately uses
  strict 406 and honors browser Accept/wildcards without a browser-specific switch.
  This makes refusal predictable but can expose overly restrictive client headers.
- [ASP.NET Core response contracts](https://learn.microsoft.com/en-us/aspnet/core/web-api/action-return-types?view=aspnetcore-10.0)
  distinguish formatter-based controller responses from HttpResults. Neo.Web puts
  negotiation behind payload HttpResult execution so mapped and explicit payload
  results share one path; manual results can still write directly.
- [Spring content types](https://docs.spring.io/spring-framework/reference/web/webmvc/mvc-config/content-negotiation.html)
  defaults to Accept-based selection. Neo.Web similarly omits extension/query-based
  format overrides; applications may implement explicit routing if needed.
- [ServiceStack formats](https://docs.servicestack.net/formats) provide a .NET library
  comparison for pluggable formats and serializer alternatives. Neo.Web retains a
  smaller explicit registry instead of introducing its format URL conventions.
- [ASP.NET Core endpoint metadata](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/openapi/include-metadata?view=aspnetcore-10.0)
  shows declaration-based parameter, request-body and response information feeding
  OpenAPI. Neo.Web should likewise avoid executing handlers to discover contracts.
  The reported [problem-details negotiation scenario](https://github.com/dotnet/aspnetcore/issues/45051)
  is a concrete reminder to qualify error paths separately, not evidence that every
  current framework response is defective.

`HttpFormattingOptions` retains concrete media types and formatter service types.
Its metadata snapshot does not instantiate services, invoke CanWrite, or claim that
all formats apply to every endpoint. Build freezes registration. The request scope
resolves candidate formatters only when their quality can improve the selection;
CanWrite checks payload-type support. Selected Write is awaited before content is
attached and before scope disposal. Activation and serialization failures stay
sanitized 500 responses. This costs bounded range parsing, descriptor iteration and
DI lookup; no throughput improvement is claimed.

Absent Accept preserves the established string/text default; other values prefer
JSON. Present Accept selects the highest quality enabled representation supported
by its formatter, after range specificity. Server registration order breaks quality
ties; duplicate equally specific ranges use the first occurrence. Concrete media
parameters constrain matches, charset comparisons ignore case, and quoted commas
are not list separators. Empty Accept accepts nothing. Invalid syntax yields 400;
no acceptable representation yields 406. Bounds are 32768 Accept bytes, 128 nonempty
ranges and 32 configured representations. Parameter parsing reuses MediaType's
existing bounds. q supports the RFC zero-to-three fractional digits, never floats.

Explicit payload ContentType restricts selection to that type/subtype and supplied
parameters. An unavailable explicit representation yields 406. It cannot merely
relabel JSON bytes. Formatter output must carry the selected Content-Type or it is
disposed and rejected as an application error. Vary includes Accept while preserving
existing fields. Bodyless statuses skip negotiation. Direct context responses and
custom results remain responsible for their own representation and cache headers.

Future endpoint descriptions should be immutable application-owned declarations
with route/method, parameter source/type/requiredness, request media types, and
response status/payload/media types. Names, summaries, descriptions, tags and stable
operation IDs can be layered onto that model. Closed Results alternatives and
standard outcomes supply partial inference; DI mappers and arbitrary handlers must
be able to declare additional outcomes. A formatter registry is a capability list,
not an endpoint's Produces contract. Unknown responses must remain explicitly unknown.
The existing internal EndpointDescriptor and cached HandlerPlan are the natural
integration points; no controller/action-descriptor hierarchy or OpenAPI dependency
is needed in core routing. Publishing this API and schema generation is not part
of the output-formatting implementation.


The author subsequently confirmed that System.Data.Xml is absent and selected it
as the next step. That library must establish XML representation/parsing/serialization
contracts before a general XML formatter is integrated. The bounded integer formatter
is only a consumer of the negotiation extension point. This explicit sequence takes
precedence over the assistant's earlier suggestion to proceed directly to input formatters.

### Application JSON output settings (2026-12-12)

The author requested per-application defaults and configurable serialization.
[ASP.NET Core 10](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/minimal-apis/responses?view=aspnetcore-10.0)
offers ConfigureHttpJsonOptions. The [.NET serializer options guidance](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/configure-options)
discusses reuse and copying (both reviewed 2026-12-12). Neo.Web follows the
[ASP.NET Core service extension](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Http.Extensions/src/HttpJsonServiceExtensions.cs)
and its own ConfigureWebServer pattern. A dedicated HttpJsonOptions wrapper isolates
HTTP settings from unrelated serializer consumers. Neo.Options already composes
ordered callbacks and caches the configured value per provider. The default singleton
formatter copies settings once on activation. This avoids mutable process globals,
repeated option copies and a second configuration path on WebApplicationBuilder.
Converter instances are shared under the serializer copy contract. There is no live
reload. Compact output remains the neoCLR default. Input binding uses its existing
cached plan. A common application builder remains a future design question.

System.Data.Json remains the canonical serializer. An application should also
be able to select another JSON implementation. The current registry rejects
duplicate media types, so registering a second application/json entry cannot
replace the built-in formatter. A future explicit replacement contract should
preserve a single advertised media type and request-scope resolution.

### Opt-in XML output (2026-12-12)

The author requested an XML formatter using System.Data.Xml and the existing
negotiator. [ASP.NET Core 10 XmlSerializerOutputFormatter](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Mvc/Mvc.Formatters.Xml/src/XmlSerializerOutputFormatter.cs)
checks type support before writing, caches serializers and advertises multiple XML
media types and encodings. Neo.Web keeps the same capability check. Its existing
registry describes concrete media types, so WebDemo explicitly adds application/xml
and UTF-8. This keeps JSON and string defaults intact and avoids implicitly claiming
text/xml or vendor-specific XML support. Each alias requires registration.

XmlSerializer.CanSerialize checks the same root and retained property rules as
serialization. Calling it for arbitrary runtime types caused a native base-type
metadata fault during validation. The formatter now accepts explicit typeof tokens
for flat objects and checks their retained mappings at construction. Selection uses
the captured list without invoking getters or probing unrelated types. Applications
must supply property retention for those tokens. This adds configuration but keeps
arbitrary payloads outside native reflection. Writing still discovers properties
again to avoid a process-wide type cache. Nulls, invalid characters and the escaped byte
limit are value checks. The formatter buffers the bounded document before handing
it to the response. A serialization failure follows the existing sanitized 500
path, with no second attempt that could invoke getters twice. Request binding
remains independent. [Registration and limits](../../api-docs/neo-web.md#negotiated-output-formatting-development).

### Request formatters (2026-12-12)

The author requested JSON by default and opt-in XML, selected by Content-Type.
ASP.NET Core 10's [BodyModelBinder](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Mvc/Mvc.Core/src/ModelBinding/Binders/BodyModelBinder.cs)
chooses a reader, handles unsupported content types and awaits the read.
[InputFormatter](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Mvc/Mvc.Core/src/Formatters/InputFormatter.cs)
considers both model type and supported media types. These sources were reviewed
on 2026-12-12. Neo.Web uses its existing request scope and recoverable WebError
contract. No controller model-state layer is required.

A separate input registry keeps request selection independent of the output
negotiator. Concrete media types make duplicate checks and future endpoint
metadata straightforward. Selection prefers exact matches, then considers JSON
and XML structured suffixes in the application family. It resolves a single
service after validating headers. The tradeoff is that competing readers for the
same media type cannot be ordered by target type. A reader can reject the
target with 415. There is no retry after consuming a single-use stream.

HttpBodyBinding carries the declared type and keeps the existing JSON plan
internal. This avoids repeating constructor and property discovery per request.
The cost is that every body parameter still needs a shape admitted by that plan.
Output JSON configuration remains separate. The XML reader shares the output
formatter's explicit type mapping policy and uses cancellable HttpContent.CopyTo
with a bounded destination. It allocates a fixed 1,024-byte buffer and a decoded
string for the runtime-type overload. This bounds staging and avoids consuming
the full body for oversized documents. Extending the serializer budget would
require revisiting this buffer. XML input and output registration are independent.
See the [request contracts](../../api-docs/neo-web.md#request-formatters-development).

### Endpoint discovery and versioning direction (2026-12-12)

The author asked to prepare for OpenAPI and to consider API versioning. The
first slice gives tooling a detached snapshot through WebApplication.GetEndpoints.
It preserves each original pattern and HTTP method, the signature's parameter
names, external aliases and resolved sources, and the declared handler result.
There is no public callback on a descriptor. The terminal Run fallback has no
route and is omitted. Failed registrations never reach the snapshot.

ASP.NET Core 10 exposes a live [EndpointDataSource](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Routing/src/EndpointDataSource.cs)
and builds API descriptions from route metadata through its
[API explorer](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Mvc/Mvc.ApiExplorer/src/EndpointMetadataApiDescriptionProvider.cs).
Neo.Web freezes routing at startup. A snapshot fits that lifetime without change
tokens or a second registration mechanism. Inspection allocates descriptors and
lists on demand. The handler plan retains declared names alongside binding names.
One source enum drives both request binding and discovery, so an explicit service
that happens to share a capture name cannot become a documented path input.

Only fixed typed results establish a status at inspection time. Results alternatives
are described individually, after removing the outer Task. Custom responses,
status values selected at runtime and DI-mapped values remain unknown. Context
callbacks expose no typed responses. A later API can attach explicit declarations
for these cases. Request and response media types depend on formatter activation,
the payload, and optional per-result constraints. Advertising every registered
format on every route would be inaccurate.

#### API versioning considerations

Literal /v1 and /v2 paths work today as separate routes. No version is inferred
from spelling, the first route registered, or a request's preferred response
format. A capture named version remains an ordinary capture. The
[Asp.Versioning query reader](https://github.com/dotnet/aspnet-api-versioning/blob/main/src/Common/src/Common/QueryStringApiVersionReader.cs)
illustrates the separation between extracting a version and selecting a contract.
Sources reviewed 2026-12-12.

A future design should keep version declarations with each registration, including
supported and deprecated versions and an explicit version-neutral option. Project
those declarations into the same descriptors used for routing and per-version
OpenAPI documents. A method and path alone would then be insufficient identity.
Permit same-pattern registrations only when version constraints are disjoint.
Version selection must precede body binding and service activation. If the reader
uses a header, cache keys and Vary must account for it. If it uses a query value,
route binding and documentation must agree on who consumes the key. Reader choice,
missing or conflicting values, defaults, unsupported-version errors and deprecation
policy remain open. The discovery slice left selection and document generation open.

The author specifically identified a route prefix such as `/{apiVersion}` and
asked to align with ASP.NET Core while evaluating each layer independently.
The separate Asp.Versioning project provides [URL segment](https://github.com/dotnet/aspnet-api-versioning/blob/main/src/Common/src/Common/UrlSegmentApiVersionReader.cs)
and [header](https://github.com/dotnet/aspnet-api-versioning/blob/main/src/Common/src/Common/HeaderApiVersionReader.cs)
readers. Its [reader composition](https://github.com/dotnet/aspnet-api-versioning/blob/main/src/Common/src/Common/ApiVersionReader.cs)
combines URL segments and query strings by default in the reviewed source.

A candidate Neo.Web approach is to opt a route group into a named version
capture, for example `/{apiVersion}/items/{id}`. Reuse the parsed capture from
routing. Keep accepted versions on the registration, with a shared application
policy for parsing and comparing values from routes, queries or headers. This
avoids reparsing the path and lets tooling project a concrete path for each
document. It requires a rule for version captures that handlers also bind.
Unversioned registrations should retain ordinary capture behavior. A policy for
multiple readers must distinguish repeated equal values from conflicts. These
are design considerations, with no change to dispatch in the discovery slice.

#### Route groups as a possible next step

The author linked version prefixes to route groups. ASP.NET Core 10's
[RouteGroupBuilder](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Routing/src/RouteGroupBuilder.cs)
combines prefixes, grouped endpoint sources and conventions. For Neo.Web,
a smaller first step could compose a prefix and child template when a child is
registered. A group with prefix `/{apiVersion}/items` and child `/{id}` would
yield `/{apiVersion}/items/{id}` in both routing and discovery. Captures from
both parts would participate in the same validation, binding and precedence
rules as a directly mapped route. Duplicate captures or collisions with a
direct route would fail before publication. No group-specific dispatch stage
or per-request path rewrite would be required.

That model trades away late changes to already registered children. Group
policies would need a clear inheritance order and a freeze point. Before adding
nested groups or conventions, test root and trailing separators, escaped literals,
capture aliases, combined segment limits, ambiguous siblings, rejected child
registration and group use after startup. Group creation alone should not
publish an endpoint. This is a proposal, separate from the current snapshot API.

#### Endpoints and handlers are the application abstraction

The author clarified the layering. At its simplest an application registers
one Run callback and listens. When it maps a route, the endpoint and its handler
are what the application runs. A descriptor describes that pair. The same handler
can be bound at several paths with different argument sources. Groups could
supply shared policy later without requiring a group for a single endpoint.

ASP.NET Core Minimal APIs use [RouteEndpoint](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Routing/src/RouteEndpoint.cs)
to associate a request delegate with route metadata and
[RouteHandlerBuilder](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Routing/src/Builder/RouteHandlerBuilder.cs)
to apply conventions. Neo.Web stores the executable callback, parsed route and
optional handler plan in a private registration. GetEndpoints projects the
catalog on demand. Dispatch records the selected registration with its captures.
HttpContext.GetEndpoint projects that same registration only when requested.
This keeps the callback private and avoids allocating descriptions for every
request. Repeated inspection allocates repeated snapshots. No new convention
builder or descriptor hierarchy is needed for this slice.

The author confirmed that OpenAPI is a later transformation of descriptors.
Keep document generation outside dispatch. A transformer can choose a version,
project the effective route, omit injected arguments and map declared status
and payload types. Explicit declarations are still needed for runtime outcomes,
content types, security requirements and other facts the signature cannot supply.
A generator must surface those gaps to the application author.

### Route groups at registration (2026-12-12)

The author described grouping as an optional convenience above mapped handlers.
The development implementation adds WebApplication.MapGroup and RouteGroup
with the same typed and context mapping operations as the application.
A group holds the application and its effective prefix. A new group validates
a prefix and does not add a route. Each successful child registration immediately
publishes one normal endpoint.

[ASP.NET Core 10 RouteGroupBuilder](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Routing/src/RouteGroupBuilder.cs)
combines route prefixes and conventions through grouped data sources.
[RoutePatternFactory.Combine](https://github.com/dotnet/aspnetcore/blob/v10.0.0/src/Http/Routing/src/Patterns/RoutePatternFactory.cs)
checks parameter names across parts and joins the raw templates after trimming
boundary slashes. Neo.Web uses its existing case-sensitive route grammar.
It shares one boundary slash and preserves any additional empty segments,
because a trailing empty segment affects matching. An empty child selects
the exact prefix. For example, grouping at /items and mapping an empty child
or a slash child gives /items and /items/ respectively.

The group combines encoded templates before parsing. This avoids decoding
escaped braces into capture syntax. A UTF-8 length check bounds the joined
string before allocation. The route parser still validates the effective
pattern, including duplicate captures and segment limits. Repeating prefix
parsing at registration keeps the ordinary route table, precedence checks,
binder, dispatcher and descriptor projection unchanged. The cost is additional
registration work. There is no request-time prefix rewrite or group lookup.

Grouping alone supplies no version policy. A prefix like `/{apiVersion}` can
bind a string today. Future version selection, group conventions, middleware
and policy inheritance require explicit contracts. The immediate registration
model would require those policies to be known when the child is mapped or
a change to publication timing. See [the API](../../api-docs/neo-web.md#route-groups-development).

### Explicit route versions (2026-12-12)

The URL segment reader discussed [above](#api-versioning-considerations)
separates extraction from selection. Neo.Web already decodes whole segments
and retains their names. The first implementation reuses that match and opts
in through [RouteGroup.WithApiVersion](../../api-docs/neo-web.md#route-versions-development).
The parent remains reusable for sibling versions. Literal paths and raw
captures keep working independently. This choice avoids a global reader
and limits the current policy to one exact token per registration. To share
a handler across versions, register it in each scope.

After structural matching, compare the decoded apiVersion value ordinally
before computing Allow, choosing a handler or binding its arguments. Other
eligible routes and the ordinary terminal handler remain available on a miss.
Handlers can still bind the capture. The constraint is stored separately so a
descriptor can report the version even when no parameter consumes it. The
OpenAPI projection substitutes the token in the template and omits that
fixed path parameter from the client arguments.

Registration can prove two otherwise ambiguous routes disjoint only when
different tokens constrain the same segment. Equal precedence implies equal
capture positions, so comparing capture ordinals is sufficient. For example,
`/{apiVersion}/{id}` for version 1 and `/{id}/{apiVersion}` for version 2
both match `/1/2` and must be rejected together for the same method.

The token grammar and exact comparison are provisional. They avoid imposing
numeric normalization or a release calendar. They also mean clients cannot
use 1 and 1.0 interchangeably. Query and header selection would need a source
on the descriptor, cache handling, and explicit rules for missing or
conflicting values. Neither is inferred from this route policy.

### Describing a mapped endpoint (2026-12-13)

[ASP.NET Core Minimal API metadata](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/openapi/include-metadata?view=aspnetcore-10.0)
connects WithName to operationId and supports summaries, descriptions and
tags. Neo.Web adopts this vocabulary on [EndpointBuilder](../../api-docs/neo-web.md#endpoint-metadata-development).
The document generator projects those fields from EndpointDescriptor.
No OpenAPI dependency or link generator is required for registration.

The earlier RouteHandlerBuilder proposal included deferred binding and
parameter positions. Typed binding already validates the signature at mapping
time. Keeping the dispatch plan fixed preserves that feedback and lets a
small builder change just the descriptive fields. The builder is optional to
use and costs one object per mapped endpoint. Each operation returns a Result
so errors remain recoverable. A failed operation leaves an already registered
route in place. Applications can propagate the error from configuration.

Name checks scan existing registrations at configuration time. This avoids
maintaining a reverse index before there is a consumer for one. Snapshots
copy tags so callers cannot change the active registration. Freeze uses
the same application lifetime as route mapping.

### Fluent registration and Raven propagation (2026-12-13)

The author asked for the direct chaining style of ASP.NET Core Minimal APIs.
The [metadata operations](#describing-a-mapped-endpoint-2026-12-13) already
share a return type. Neo.Web now provides matching extensions on
`Result<EndpointBuilder, WebError>`. This lets each ordinary member call
continue the same chain, with one propagation point at the end. Keeping
the extensions specific to this type avoids adding web operations to
unrelated results. The cost is maintaining four forwarding methods and
evaluating call arguments even after an earlier failure.

Raven's [carrier operators](https://github.com/marinasundstrom/Raven/blob/544e0ed8a0f142596aad375d36778e46787817e0/docs/lang/spec/async-and-error-propagation.md#result-and-optional-carrier-operators)
distinguish propagation from conditional access. A question mark followed
by a member-access dot, even across a newline, maps over a successful
Result. A method returning another Result adds a layer. Compatible error
types alone cannot flatten it. A single final `?` propagates through the
enclosing function. A final `!` treats failure as terminal. Applications
can also inspect the whole result before deciding what to do.

[Compiler probes and validation](../validation/web-fluent-20261213/README.md)
record the current stable target's limitations. These forwarding methods are a provisional
way to chain operations while preserving recoverable errors on stable Raven.
Revisit them if Raven supports propagating between consecutive member calls
without nesting. Validation, freeze and snapshot rules stay on EndpointBuilder.

### OpenAPI from endpoint descriptors (2026-12-20)

[ASP.NET Core's OpenAPI support](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/openapi/aspnetcore-openapi)
separates service registration from exposing a document route. Neo.Web follows
that split. AddOpenApi stores document metadata in DI. MapOpenApi resolves
it and registers a normal GET handler returning JSON. An application can
omit the mapping or put middleware in front of it. The handler generates
once after routing freezes. This lets applications map the document first
and avoids invoking business handlers. The cost is first-request work and
a retained string per document endpoint. GenerateOpenApi also supports
startup validation and offline export from a fresh snapshot.

The [OpenAPI 3.1.1 Paths Object](https://spec.openapis.org/oas/v3.1.1.html#paths-object)
identifies operations by path and method. Neo.Web substitutes constrained
version segments to preserve sibling registrations and rejects template
conflicts. The default document includes all versions. An optional apiVersion filters registrations
before descriptor projection, so conflicts in another version cannot prevent export. A static default URL keeps
the route independent of info.version and avoids a document-name resolver.
Multiple named documents and transformers remain open. No automatic route
is published by service registration.

The generator uses the existing JSON writer for each string and a bounded
UTF-8 builder for the structure. A full document exceeds the current writer's
depth and value limits. This keeps JSON escaping centralized while requiring
structural tests for the manually assembled objects and arrays. See the
[API limits](../../api-docs/neo-web.md#openapi-development) and
[validation](../validation/neo-web-openapi-20261220/README.md).

### Reusable schemas (2026-12-20)

Neo.Web follows ASP.NET Core's default object reuse policy. It inlines a
single-use DTO and gives repeated types a document-local component ID.
Arrays keep their inline shape and may reference a component for items.
Discovery follows only operations selected for this document. It records
each type identity before inspecting properties so recursive DTOs terminate.
A second pass emits the references and definitions. This adds traversal work
while preserving the generator's bounded UTF-8 output.
[ASP.NET Core schema reuse](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/openapi/customize-openapi#customize-schema-reuse).

HTTP Results alternatives supply declared payload types. System.Result and
System.Optional pass through the application's result mapper. Their precise
wire schemas require additional mapper metadata. Enum components and custom
schema ID callbacks are further gaps relative to ASP.NET Core.

### Union JSON contracts and OpenAPI (design input, 2026-12-20)

System.Text.Json in .NET 11 can write the active C# union case directly.
Reading it back requires a classifier. Serializer options can make two case
types accept the same token. Structural classification of object cases also
depends on required properties and the treatment of unknown members.
[Microsoft's union serialization guidance](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/union-types).

For Raven, a proposed starting point is a JSON contract that describes each
case's write shape and accepted input shapes. System.Data.Json would own
case selection and report ambiguous input through JsonError. The JSON
formatter could expose that contract to OpenAPI. Emit oneOf only when the
schemas express exactly-one-case validation. A custom classifier that inspects
values may need separate schema metadata. A discriminator belongs in the
document only when it appears on the wire.

Named Raven cases can carry identical payload types. For a nested
Result<string, string>, an untagged string loses the distinction between
success and failure. Optional also needs explicit semantics for None, JSON
null and an omitted object property. These are open wire-format choices.
At the endpoint boundary the HTTP mapper may consume either union before
serialization. For example, a mapped 404 can have an empty body while an
Optional property inside a 200 response needs a JSON representation.

### Configured union payloads in HTTP (2026-12-20)

The implemented contract follows the unwrapped active value and OpenAPI anyOf
model of [ASP.NET Core union support](https://devblogs.microsoft.com/dotnet/unions-and-closed-hierarchies-in-aspnetcore/).
System.Data.Json owns case types, classification and typed construction.
JsonUnionContract accepts an optional per-contract classifier returning the
selected case index. The default checks token shape and reports an error for
zero or multiple candidates. Raven registers closed typed adapters because its
declaration metadata cannot construct and inspect arbitrary active cases.
Result and Optional factories supply those adapters for the standard unions.

A union's serializer contract applies inside a JSON payload, including a DTO
property and a declared Http.Ok payload. Returning a Result directly still
enters endpoint result mapping. Body registration and document generation
resolve the configured HTTP JSON settings. Custom classification rules may
accept a subset of the values described by anyOf. Automatic structural
classification and general converter-to-schema translation remain open.
