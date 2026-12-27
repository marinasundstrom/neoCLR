# HTTP client pipeline — development experiment, 2026-09-24

**Development update 2026-10-11:** the [HTTP foundation](http-foundation.md) supersedes
older POC body/header bounds and adds shared chunked request reception, client interim
responses and content-oriented JSON APIs. Historical dated validation below records
its original bounds. Streaming, persistence, TLS and upgrades remain open.

The immediate case is a Raven application fetching a UTF-8 greeting over neoCLR TCP.
The author asks for a provisional client close to the [networking proposal](proposals/network-api.md),
with handlers attaching behavior to the request/response pipeline. The executable
[experiment](experiments/http-client/README.md) keeps HttpClient, HttpRequest,
HttpResponse and HttpContent separate from transport. They are now provisional System.Web.Http runtime-library APIs with generated reference
coverage. This is not a completed web application milestone.

## Core request contract — author direction, 2026-09-25

The integration target is:

```text
Send(request: HttpRequest, cancellationToken: CancellationToken)
    -> Task<Result<HttpResponse, HttpError>>
```

`Send` is the fundamental client operation. `Get` and later verb helpers construct
requests and delegate through it; `GetString` additionally reads/decodes the response
body. String and Uri overloads share request construction and BaseUri resolution.
The handler boundary must carry the same token so decorators and replacement
transports participate in cancellation. Convenience methods must not bypass that
pipeline or create a separate transport implementation.

This follows the operation split in .NET 10's
[SendAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.sendasync?view=net-10.0)
and [GetStringAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.getstringasync?view=net-10.0)
(reviewed 2026-09-25), adapting expected failures to Result and retaining neoCLR's
Send naming. .NET's GetStringAsync also rejects non-success status codes; neoCLR's
convenience-method status policy still needs an explicit choice and test. A received
HTTP error response and a transport failure must remain distinguishable.

**Implementation gap:** the current client and handler expose tokenless
Send with HttpError results. Tasks have a cancellation outcome and invocation-local CancellationToken foundations
now exist, but the HTTP/native adapters do not carry tokens yet. The new signature is a target, not a shipped overload.
Define cooperative cancellation at the operation-owner boundary, including behavior
before dispatch, during DNS/connect/transfer, completion races and socket cleanup.
Decide explicitly whether observed cancellation uses the task cancellation outcome
or an HttpError case; do not silently provide both channels for the same event.
This does not require implementing runtime suspension or a new scheduler now.

Validation must exercise a replacement handler, token forwarding through decorated
handlers, Get/GetString delegation, typed error preservation, decoding failures,
pre-cancelled requests and cancellation of an in-flight exchange with resources
reclaimed. Keep URI/error integration moving; the broader cancellation infrastructure
is not a reason to expand into unrelated task redesign.

## Optional base address — author direction, 2026-09-25

Keep the current `BaseUri` spelling for the property, now integrated with `Optional<string>`
(the library's optional-value type), rather than requiring a Uri object as
configuration. The author described this as `BaseUrl/BaseUri: Optional<string>`.

| BaseUri | Verb-method address | Construction |
| --- | --- | --- |
| None | Absolute URI | Validate and use the supplied absolute address |
| Some(absolute base URL) | Relative URL | Parse and resolve against the base |

For example, base `http://localhost:8080/api/` and relative `items` resolve to
`http://localhost:8080/api/items`. With no base configured, callers supply the full
`http://localhost:8080/api/items`. A relative address without a base is an error.
With a base configured, the expected input is relative; do not add an implicit
absolute-address override as part of this slice. This supersedes the earlier
proposed absolute-override test. Retain the requested string/Uri overloads for
addresses, applying the same addressing rules to each.

Use the existing Uri parser/resolver internally rather than string concatenation.
Trailing-slash, parent-path, root-relative and query-only resolution need explicit
samples and tests. Invalid base configuration or a mismatched address kind must be
reported before handler dispatch. The implemented validation/error choices are recorded below; malformed base text
is reported at request construction without silent fallback.

.NET's [BaseAddress](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.baseaddress?view=net-10.0)
uses a Uri property. This planned adaptation keeps string configuration convenient
and models absence explicitly, at the cost of validating text at the HTTP boundary.
The user-directed addressing rule is narrower than .NET's ability to accept an
absolute request address even with a base configured.

## Comparison and provisional choice

.NET 10's [HttpMessageHandler](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpmessagehandler?view=net-10.0)
is the transport/behavior boundary; [DelegatingHandler](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.delegatinghandler?view=net-10.0)
composes an inner handler. The sample adopts that pipeline concept with an interface:
`Send(HttpRequest) -> Task<Result<HttpResponse, HttpError>>`. A forwarding handler can
act before dispatch and after the outcome, while a terminal handler supplies the
response. Tests can replace the terminal handler. An interface is enough for this
probe; an abstract base and convenience delegation class remain open. Handlers do
not themselves imply a new scheduler or thread per request.

Hardwiring sockets into HttpClient would be smaller initially but couples mocking and
future host transports to client policy. A complete .NET-like handler stack now would
require premature decisions about cancellation, concurrency, disposal and streaming.
The small interface preserves the boundary at the cost of explicitly provisional
lifetime/error contracts. Returning Result adapts expected failures to neoCLR's style;
the initial string errors have now been replaced by the development HttpError union.
Automatic retry requires request replayability and idempotence decisions; none is added.

The byte parser uses [RFC 9112](https://www.rfc-editor.org/rfc/rfc9112.html) as the
framing baseline, but deliberately accepts only GET/200, strict CRLF and one bounded
Content-Length. It rejects unsupported framing instead of guessing. This subset
cannot be described as a general compliant HTTP/1.1 client. UTF-8 decoding happens
after the complete byte body; character count is never used as the wire length.

.NET's [HttpCompletionOption](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpcompletionoption?view=net-10.0)
distinguishes headers-only and buffered completion. The sample buffers the entire
small response before Send completes. ReadText keeps the proposed Task contract even
though decoding currently completes immediately. The .NET comparison uses
ResponseHeadersRead and passes one five-second cancellation token through both send
and body reading. The Raven socket handler now also has a shared 15-second exchange budget, retaining
shorter DNS/connect/transfer bounds. This does not yet cover arbitrary custom handlers. A verifier watchdog does not close that gap.

Primary sources above reviewed 2026-09-24. No performance equivalence is claimed.

## Integration and validation

The verifier compares a .NET client against the same controlled loopback peer, then
checks Raven success, early EOF and ambiguous framing. The earlier application-local decoder probe exercised limits, malformed lines/lengths,
unsupported encodings and invalid UTF-8; integrated coverage must exercise the transport
itself rather than rely on that earlier probe. Handler checks cover
nested order, error preservation, transport replacement and rejection before dispatch.
Managed objects must be fully reclaimed after completion under a small heap limit.

Generated async states nested in handlers require legal access to private containing
fields. The importer now admits callers nested within the declaring type, matching
[CLR-facing nested-type behavior](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/classes-and-structs/nested-types).
Cecil-level checks retain rejection for unrelated private-field callers and nested
constructors writing a containing type's readonly field. This is an importer access
fix; it does not broaden readonly writes or introduce runtime suspension. The sample
README records remaining compiler limitations and the source-level workarounds.

## Next gates

1. The [HttpServer POC](http-server-design.md) now supplies the greeting exchange,
   checked with neoCLR and independent peers. The [JSON report](experiments/http-json/README.md)
   now composes the existing application-local JSON consumer with these APIs.
2. Define request/transfer cancellation and deadlines at the existing operation-owner
   boundary, without exposing generated state-machine mechanics in HTTP contracts.
3. Decide which additional statuses, methods, request headers and content shapes the
   demo actually needs. Establish ownership/concurrent handler reuse before expanding the contracts.
4. Evolve the provisional System.Web.Http contracts with matching XML/API coverage.
   Continue encoding and stream integration as concrete body cases require it.

TLS, pooling, retries and a complete Uri abstraction remain separate future work.


## Lower-level implementation boundary

The author directs that managed HTTP APIs expose useful lower-level behavior and reuse
native facilities where appropriate, then explicitly accepts implementing HTTP over our
Socket API. The current transport reuses native DNS/TCP and their operation ownership;
HTTP framing is managed Raven code. A future host HTTP provider can implement HttpHandler
without changing client request/response consumption. That alternative could reuse TLS,
proxying and platform policy, at a portability/behavior-consistency cost. No such provider
is implemented, and this slice does not select a native dependency. After HttpClient
validation, HttpServer is the next author-selected API, with independent-peer tests to
avoid client/server agreement hiding a shared protocol mistake.

The transport uses a private continuation object with per-request state. It avoids
exposing TaskQueue, generated states or a Scheduler in the HTTP API. Completion closes
the socket and clears pending task references; full body buffering keeps response
lifetime independent of the transport. Buffering simplifies this POC but bounds body
size and adds copies. A 256-byte reusable transfer buffer avoids a task for every byte, while fragmented
peer input exercises partial transfers. No throughput benchmark is claimed. Public response/content constructors retain sequences, so
read-only interfaces do not promise immutable payload storage.

## Error unions — candidate, 2026-09-24

The author asks what Get's error union should look like, noting that union cases can
carry other union values and that copying .NET's exception hierarchy is unnecessary.
The current implementation still returns string errors. The following is a design
candidate, not shipped types or a frozen case list:

| Candidate HttpError case | Purpose |
| --- | --- |
| InvalidRequest(HttpRequestError) | Invalid URL or request input, before dispatch |
| Transport(HttpTransportError) | A failure obtaining or using the underlying connection |
| InvalidResponse(HttpResponseError) | Malformed framing or premature end of the response |
| Unsupported(HttpFeature) | A valid protocol feature this provider cannot process |
| LimitExceeded(HttpLimit) | A named configured/resource bound, such as headers or body |

For the socket provider, HttpTransportError could contain NameResolution(DnsError),
Connect(SocketError), Send(SocketError) and Receive(SocketError). This preserves a
concrete failure stage and a typed cause without forcing the common HttpError union
to flatten every socket or resolver case. It also couples that particular nested
surface to the provider; evaluate a provider-neutral category plus optional diagnostic
cause if another transport makes socket-shaped causes misleading. Do not require a
native HTTP provider to invent a SocketError.

Nest only where callers benefit from inspecting the cause. InvalidResponse can start
with the framing distinctions needed by these tests, not a case for every parser
branch or explanatory string. Unsupported is deliberately separate from malformed:
a valid chunked response is unsupported by this POC, not invalid HTTP. LimitExceeded
must identify which bound was hit; readable messages remain diagnostics, not codes.

HTTP status is a response outcome, not a transport failure: 404/500 should remain
HttpResponse values as status coverage expands. The current 200-only restriction
would be an Unsupported case, not an error category for each status. A future explicit
success-status helper can introduce application policy. UTF-8 failure belongs to
HttpContent.ReadText's own typed decoding error; Get handles bytes and should not fail
merely because they are not UTF-8. JSON parsing likewise belongs to its consumer.

Timeout/cancellation cases need alignment with Task and operation ownership before
adding another competing outcome channel. Existing nested DnsError/SocketError causes
already carry their native timeout/cancellation cases; there is no overall HTTP timeout
today. Runtime Faults remain distinct from expected errors, and programming-contract
violations should not automatically become retryable transport cases.

.NET 10 provides categories through
[HttpRequestError](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httprequesterror?view=net-10.0)
and exposes them on
[HttpRequestException](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httprequestexception?view=net-10.0),
alongside exception details. Borrow the useful category distinctions without adopting
exception inheritance. Primary sources reviewed 2026-09-24. Compare this nested design
with a flatter operation-oriented union using the client/server cases before replacing
string errors. Promotion requires reference/compiler support for nested payload unions,
executable matching/propagation tests, API documentation and a migration note.

### Integrated validation result

Local macOS validation on 2026-09-24 passes 18 controlled-peer cases plus Python's
HTTP server, with the same app importing System.Web.Http. All runs finish with zero
live managed objects under a 256-object limit. The .NET 10 baseline confirms fragmented
UTF-8 and Content-Length completion before EOF against the controlled peer. Private
field access checks pass, the API snapshot validates, and the combined site builds
961 pages with 17 website tests passing. These are local development results, not a
release or a cross-platform test claim. The remaining compiler/importer workarounds
are listed in the sample README rather than presented as resolved general fixes.

## BaseAddress after Uri — author direction, 2026-09-24

The author wants basic .NET HttpClient conveniences, including a parameterless
constructor and BaseAddress, with Uri implemented first. HttpClient() already selects
HttpSocketHandler in this POC. BaseAddress is not implemented. Add it only after Uri
has a deliberate absolute/relative representation and base-resolution behavior; do not
approximate resolution by concatenating strings. Compare .NET's
[BaseAddress contract](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.baseaddress?view=net-10.0)
when implementing it, including absolute-base validation, relative requests and policy
for changing client configuration after work starts. Uri precedes that convenience,
not the already-selected minimal HttpServer case.

## Stalled transfer checkpoint — 2026-09-24

The private socket operation owner now applies a five-second bound to each nonempty
Send/Receive. The existing HTTP client/server error paths close their owned connection
when the operation expires; string errors currently retain the stage, not the typed
SocketError cause. Stalled response headers/body and partial request headers are
integration cases. No managed timer race, new HTTP signature or public scheduler is
introduced. See the [socket policy and comparisons](socket-api-design.md#pending-transfer-deadline--2026-09-24).
A single request budget, handler cancellation and slow-trickle protection remain open.

## Shared native deadline checkpoint — 2026-09-24

The private resolver/socket owners now accept an optional absolute monotonic deadline.
Each operation uses the earlier of its existing phase bound and that shared deadline.
Already expired valid submissions reject before native work; retries and short I/O do
not reset it. The [native loopback probe](experiments/request-budget/README.md) carries
one deadline across lookup, connect and successive body reads, with deterministic
expiry and existing cleanup. This is implemented native infrastructure, **now wired
through the private Raven HTTP bridge** as described below. Public Socket calls keep
their independent phase bounds.

This reuses the existing .NET HttpClient cancellation comparison. Additional primary
contracts checked 2026-09-24:

- .NET 10 [CancellationTokenSource.CancelAfter](https://learn.microsoft.com/en-us/dotnet/api/system.threading.cancellationtokensource.cancelafter?view=net-10.0)
  resets its countdown on another call while not yet cancelled. Reusing a source with
  one initial cancellation time can express a whole budget; restarting a full delay
  for each transfer cannot. Absolute expiry makes that distinction explicit internally.
- [Task.WaitAsync](https://learn.microsoft.com/en-us/dotnet/api/system.threading.tasks.task.waitasync?view=net-10.0)
  gives a wait that completes with the task, timeout or cancellation. That waiting
  contract alone does not establish native buffer quiescence; neoCLR keeps settling
  and releasing buffers at their existing operation owner.
- Tokio 1.53.1 [timeout_at](https://docs.rs/tokio/1.53.1/tokio/time/fn.timeout_at.html)
  uses an absolute instant, but permits an immediately completed future to succeed
  regardless of the deadline. The neoCLR private path deliberately rejects expired
  admission and gives expiry precedence over unobserved native readiness. This is a
  stricter policy with the cost of rejecting ready work after scheduling delays, not
  a claim of equivalent semantics or a general improvement.

No new scheduler, task state or managed timer race is needed for the native path.
The next bridge slice must give HttpExchange one owner-scoped deadline and pass it to
DNS/connect/send/receive. A private opaque handle or checked time representation
remains an implementation choice; do not expose host Instant through public metadata.
A late successful connect must still be closed if the exchange has expired, and a
completed response must not become success after the request budget has expired.
Expiry cannot preempt arbitrary guest code or force a blocking host resolver to stop.
Custom handler pipelines, accepted server connections and accept waiting need explicit
cancellation ownership before claiming a general HttpClient/HttpServer timeout API.

## Socket-backed HTTP exchange budget — 2026-09-24

HttpExchange now creates one private monotonic deadline immediately before lookup.
The default budget is 15 seconds. DNS, fallback connect and each send/receive receive
that same deadline and retain the earlier five-second phase limit. The adapter consumes
each native outcome before checking expiry, closes a late successful connection, and
checks again before reporting a buffered response. Expiry returns the provisional
string `Request deadline exceeded` and closes the exchange's connection. Short body
or header progress cannot renew the budget. Completed native outcomes retain their
original result; the enclosing HTTP exchange can still expire before delivery.

The private stamp is a checked process-monotonic millisecond offset, rounded upward
when created. It is not a wall-clock time, public value type, persistent identifier or
resource lease. It allocates no registry entry or managed root. Deadline services
remain native SocketIo helpers; DNS Until submission still requires NameResolution
and TaskDispatch, while socket Until submissions require SocketIo and TaskDispatch.
The new private ABI needs matching native runtime, reference, importer and library.

Bootstrap references temporarily make only the four cross-slice Until methods public
for Raven compilation. Normal application references keep them internal. Import
validation restores the internal contract, and the socket catalog permits internal
signatures only in library-import mode. The dedicated visibility check rejects
application imports and checks that generic signature matching stays public-only by
default. No Raven compiler semantics, public scheduler or cancellation-token API changes.

This is a socket-handler budget, not all of .NET HttpClient.Timeout: URL/request
construction and custom handlers before/after transport are outside it. Server accept
and application response tasks are also outside it. Non-yielding guest code and an
unpumped callback queue are not preempted. The 15-second fixed choice is provisional
and may reject slow legitimate exchanges. A complete configurable client/server
lifetime contract still needs cancellation ownership and structured errors.

Validation uses peers that send body bytes every three seconds or header bytes every
second. Each would keep the five-second transfer timeout alive; the shared exchange
must instead fail and close around its original deadline. A fragmented success case,
a silent-header case, handler checks and independent .NET baseline guard existing
behavior. These are lifecycle tests, not throughput measurements.

Local validation passes: trickling response body and headers both end with the request
expiry error and zero live objects (nine and eleven collections). Silent headers still
use the shorter phase error, and ordinary fragmented UTF-8 succeeds. The independent
.NET client still consumes the neoCLR server. All 32 socket, nine resolver, one clock
stamp and nine service-analysis tests pass, as do the bootstrap/application visibility
checks. The API snapshot and 967-page website validate; all 17 website tests pass.

## Uri, HttpError and BaseUri priority — 2026-09-24

The author now explicitly prioritizes these three contracts, using BaseUri as the
current spelling and retaining both string and Uri address overloads. This supersedes
the earlier BaseAddress name and defers the next cancellation exploration. The first
[Uri slice](uri-design.md) supplies managed parsing, typed UriError and string/Uri
relative-resolution overloads. It does not yet change HttpClient's string results or
absolute-URL-only request factory. HttpError and BaseUri are the following integration
slices. URI/URL encoding utilities are author-directed later work, not implicit
escaping in Parse. Preserve the error-union comparisons above when selecting typed
HTTP failures; do not turn every diagnostic message into an unrelated case.

The author's subsequent direction makes standard Raven union syntax the default,
including authored members. Establish that path before implementing HttpError; do
not extend the manual carrier catalog by default. The
[direct-union investigation](experiments/http-error-unions/README.md) now executes
nested standard declarations, empty-case-only unions and separately compiled
dependencies through the bridge. An empty-case bootstrap fragment also executes
against a matched core reference. Mixed legacy carrier defaults and production
reference/consumer integration remain open. This is not a shipped HTTP error
contract or a fixed physical ABI. Existing nested-error comparisons still guide the eventual public cases.

## Typed error integration — 2026-09-25

The public client, request factory, handler and server contracts now use HttpError
from normal Raven union source. NameResolution(DnsError) and Transport(SocketError)
preserve native causes. InvalidUri(UriError) prepares URI integration; InvalidRequest,
Protocol, Unsupported and LimitExceeded carry diagnostic text. TimedOut denotes the
shared exchange deadline, while Handler carries an application failure. Status codes
remain response data; this slice does not expand the GET/200 protocol subset.
ReadText is deliberately separate and retains its provisional decoding-error string.

This adapts .NET's exception-based failure surface into typed Result cases without
copying an exception inheritance tree. Inspecting a cause no longer requires parsing
text, at the cost of larger generated union values and source/artifact migration.
No stack-trace capture or future Error interface is added. The reference seed is
replaced by compiled union metadata; consumer case binding follows that projected
family rather than a second handwritten carrier layout. Inactive defaults are not
meaningful failures. No new Runtime Contract option or Raven compiler emission rule
is required. HTTP token wiring remains following work; BaseUri integration is recorded below.

Validation: the public handler sample checks nested causes, inactive defaults,
copies and boxed payloads under allocation churn. Fragmented UTF-8, early EOF,
ambiguous framing, body bounds, invalid UTF-8, stalled transfer, shared deadline
and an independent Python HTTP server pass; measured client runs finish with zero
live objects (fragmented success: 486 allocations, ten collections). The JSON
application passes with independent peers. Signature checks reject changed payload
and extraction types and private formatter calls. Payload-projection mismatch and
overlapping-layout negative probes remain passing. Clean regeneration of HttpError
and HttpClient matches; API reference checks pass. The site build completed before
the author's instruction to skip future per-slice website builds.


## BaseUri and address overloads — implemented 2026-09-25

`HttpClient.BaseUri` is now `Optional<string>`, defaulting to None. Get(string) and
Get(Uri) share request construction, then call Send through the existing handler.
`HttpRequest.Get(Uri)` complements its string factory; both require an absolute URI
and apply the same bounded HTTP policy. String syntax failures preserve their UriError
inside HttpError.InvalidUri. This changes malformed escape/control-character failures
from the older ad hoc request-parser errors to structured URI errors.

Base text is validated at request construction, not assignment. Some requires relative
references; None requires absolute ones. A network-path reference (`//other.test/path`)
is rejected with a configured base: although it is syntactically relative, RFC resolution
would replace the authority. This bounded choice keeps base-address selection explicit;
it costs the ability to use RFC authority replacement through Get. Callers can construct
an absolute request and pass it to Send, which does not consult BaseUri.

The existing Uri resolver supplies trailing-slash, parent-path, root-path, query-only
and empty-reference rules. The HTTP factory now recognizes an authority ending at `?`,
so `http://example.test?x=1` produces `/?x=1`. Fragments remain unsupported rather than
silently removed. A malformed or unsupported base is rejected even when the reference
would otherwise discard its path. Some/None assignment is accepted; an inactive default
Optional faults as contract misuse.

.NET 10 [BaseAddress](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.baseaddress?view=net-10.0)
was reviewed again on 2026-09-25. It uses a Uri, rejects a relative base on assignment
and prevents changing configuration after requests start. neoCLR's provisional property
keeps author-requested string configuration, reports text errors through Get's Result,
and allows changes between calls. Request construction snapshots configuration before
handler dispatch. The benefit is explicit recoverable validation and simple configuration;
the cost is repeated parsing and no general thread-safe mutation contract. The existing
invocation ownership rules apply.

The focused [address fixture](experiments/http-base/README.md) compares ten resolution
cases against .NET, exercises both public overloads, validates ten rejected pairs before
handler invocation, clearing BaseUri and direct Send. The lexical Uri policy deliberately
preserves `%2e%2e` while .NET normalizes those encoded dots. This is not a filesystem
containment guarantee. The network sample also uses BaseUri with an independent Python
server. GetString, token forwarding, native cancellation and configurable timeout remain
pending; this is one part of release slice 4, not completion of that slice.

## HTTPS feasibility checkpoint — 2026-09-25

The current socket2 backend supplies TCP; neither the managed HTTP code nor Cargo
dependencies contain a TLS engine. Recommendation: add TLS below the HTTP framing
layer, retaining the managed request/response pipeline. Do not implement cryptography
in Raven or introduce an unrelated native HTTP client that bypasses these contracts.

[Rustls 0.23 documentation](https://docs.rs/rustls/latest/rustls/), reviewed 2026-09-25,
describes a TLS engine independent of network I/O, with explicit encrypted input/output,
plaintext access and certificate validation using configured trust roots. That makes a
host-side adapter over the existing socket owner plausible. This is a feasibility
inference, not a tested neoCLR integration or a dependency selection. Provider/platform
support, trust-root loading and packaging must be evaluated against the release targets.

An executable client spike must establish: one budget across connect/handshake/transfers;
hostname and certificate-chain verification; bounded ciphertext/plaintext buffers;
cancellation acknowledgement and close while handshake/read/write are pending; and
interoperability with an independent HTTPS server. Do not expose a certificate-validation
bypass to make a demo work. An OS TLS backend is an alternative with platform-specific
adapter/validation costs. Server certificates/configuration are a separate scope decision.
The release HTTPS decision remains open until this evidence exists, before the application
slice as required by the roadmap. This checkpoint does not add HTTPS support.


## Native cancellation prerequisite — 2026-09-25

The [native acknowledgement checkpoint](cancellation-design.md#native-operation-acknowledgement--implemented-2026-09-25)
adds bootstrap-only DNS/socket operation cancellation hooks and pending connect/accept
cancellation. Ready outcomes survive late requests; operation slots survive until
completion delivery/result consumption. Blocked DNS work retains its host capacity
permit even when guest delivery is cancelled. The managed adapters and HttpHandler
still need token forwarding and registration disposal. No token-aware Send/Get or
GetString overload is claimed by this checkpoint.


### Managed networking cancellation prerequisite — 2026-09-25

DNS and sockets now accept CancellationToken on public operations and internal
shared-deadline paths. They dispose registrations before consuming native results,
and acknowledge a winning native cancellation through Task cancellation. Existing
HTTP calls remain tokenless. The next step is forwarding the token through HttpHandler
and HttpExchange, observing cancelled child tasks without calling GetResult, closing
the exchange-owned socket, then exposing terminal HTTP cancellation. The public
Send/Get token overloads and GetString are not implemented by this prerequisite.

## HTTP token forwarding and GetString — 2026-09-25

Development HttpHandler now requires `Send(request, cancellationToken)`. HttpClient
and HttpSocketHandler retain tokenless convenience overloads, and HttpClient adds
token-aware Get plus GetString for string and Uri addresses. Existing custom handlers
must add the token parameter and forward or honor it; rebuild callers and library
with the matching reference assembly. No runtime instruction or compiler policy is
changed. These are ordinary method/interface contracts over the existing token value.

A pre-requested token returns a cancelled task before request parsing or dispatch.
The socket handler passes one token through its private shared-deadline DNS/connect/
send/receive paths. It checks child-task cancellation before GetResult and closes its
owned connection before cancelling its output Promise. Native outcome commitment
still decides individual operation races. Cancellation after a successful phase
prevents the next phase; a fully received response can survive a later cancellation
request before managed delivery. Existing deadline checks can still produce timeout
errors. Timeout is not reported as caller cancellation. Blocked host DNS can outlive
guest acknowledgement under its existing bounded-capacity policy.

The client does not race custom handlers against cancellation. Handlers own their
work and cleanup: forwarding preserves the token, and a replacement handler must
acknowledge only after its owned work ends. Forced client-side completion could hide
live resources. Source disposal still unregisters without cancelling work. Independent
exchanges use separate buffers, tasks and connections. There is no injected-handler
disposal or cross-invocation thread-safety promise.

GetString uses Get and the existing cancellation-aware Task.Map to decode a completed
buffered response. HTTP errors remain HttpError; malformed UTF-8 becomes Protocol.
The helper now accepts 200–299; other statuses, including custom handler replies,
produce UnsuccessfulStatus with the original code (see the status checkpoint below). ReadText keeps its existing
provisional string-error contract. No charset negotiation, decoding replacement,
streaming or decompression is implied. Conversion does not reread the token after
its response task completes, so an already settled response is not retroactively
cancelled while waiting for its mapping continuation.

### Comparison and tradeoffs

Reviewed 2026-09-25: .NET 10's
[HttpMessageHandler.SendAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpmessagehandler.sendasync?view=net-10.0)
accepts a cancellation token, while
[HttpClient.GetStringAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.getstringasync?view=net-10.0)
has string/Uri and token overloads, reads the complete response body, and requires a
successful 200–299 status. neoCLR adopts the pipeline/token and buffered-text roles.
It returns typed Result errors and Task cancellation instead of HTTP exceptions.
Its strict UTF-8 policy remains a temporary restriction, with reduced encoding
interoperability. Final status support is recorded below.

Using the existing Task.Map avoids a second response buffer or another public async
abstraction, but still allocates a continuation and decoded string. An async method
or dedicated text adapter was an alternative; neither needs new runtime suspension
machinery. The private exchange callback state remains replaceable when suspension
arrives. No speed or allocation-performance advantage is claimed.

The [focused peer-controlled fixture](experiments/http-cancellation/README.md) verifies
pre-cancellation, custom/nested handlers, native acknowledgement and connection close,
request isolation, text errors and completion winning a late request. The independent
.NET comparison establishes the common behavior while preserving the stated POC
differences. Selected existing client interoperability checks now exercise GetString.

## Final response statuses — implemented 2026-09-25

Send/Get now preserve final HTTP/1.1 statuses 200–599 as response data. The new
IsSuccessStatusCode property reports 200–299; GetString applies that policy and
returns HttpError.UnsuccessfulStatus(statusCode) otherwise. This matches the roles
of .NET's [IsSuccessStatusCode](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpresponsemessage.issuccessstatuscode?view=net-10.0)
and GetStringAsync, while exposing a Result case rather than an HTTP exception.
A caller can inspect a 404 body through Get without treating it as a transport error.

Following [RFC 9112 message body length](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3),
204/304 complete after headers without waiting for EOF. A 204 Content-Length is
rejected; a 304 length is representation metadata, bounded here to Int32.MaxValue,
and does not allocate a body. A 205 requires Content-Length: 0 in this bounded
transport. Other responses still require exactly one Content-Length and the existing
1,024-byte bound. Empty reason phrases are accepted; malformed/out-of-range codes
are Protocol errors. Informational 1xx is explicitly Unsupported, pending framing
work. Redirects are returned without following them. Chunking, close-delimited bodies
and content decoding negotiation remain out of scope.

The alternative of accepting only known named status codes would reject extension
codes without helping framing. The bounded numeric range permits extensions such as
599 while retaining status-specific body rules. Strict framing remains deliberately
less interoperable than .NET's general HTTP implementation.

The [status fixture](experiments/http-status/README.md) compares .NET and neoCLR
against an independent raw peer, checks server wire output and demonstrates error
propagation with an application-owned implicit extension conversion. No global
HttpError-to-application-error conversion is added to the library.

### Follow-up: HttpStatusCode enum

The author asks whether status codes should have an enum. The proposed follow-up is
System.Web.Http.HttpStatusCode, compared with [.NET's HttpStatusCode](https://learn.microsoft.com/en-us/dotnet/api/system.net.httpstatuscode?view=net-10.0).
Named constants improve readability; unlisted numeric codes must remain representable
for protocol extensions. This is not a closed union and names do not imply transport
support (notably 1xx). Verify casts, unknown-value formatting and metadata before
changing HttpResponse and UnsuccessfulStatus signatures. The current slice retains
int and does not claim the enum is implemented.

### Later pattern-based inspection

The author also identifies Raven patterns as a way to inspect/deconstruct both
HttpResponse and, on the server, HttpRequest. A Deconstruct contract remains proposed;
no positional signature is selected yet. Evaluate request method/URI and response
status/header/content shapes against an actual handler sample as request content is
added. Properties remain the primary contract. Deconstruction adds positional coupling
and overload choices, so avoid exposing every field simply because it exists.

The author clarifies that record-like deconstruction should be considered for ordinary
API classes independently of value-object semantics. Treat this as a general design
consideration, not a request to make requests/responses structurally equal or to freeze
all their content. Explore semantic patterns in real samples before committing an
ordered Deconstruct signature; property inspection remains available.

## Named response statuses — development, 2026-09-25

HttpStatusCode is now an Int32-backed CLI enum in System.Web.Http. Its initial named
set follows familiar [.NET HttpStatusCode](https://learn.microsoft.com/en-us/dotnet/api/system.net.httpstatuscode?view=net-10.0)
values/names for common statuses; aliases and an exhaustive registry mirror are not
required for this POC. Unnamed values remain representable, including 599. Enum names
are not a transport capability claim: 1xx still remains unsupported. IsSuccessStatusCode
continues to classify the underlying 200–299 range, independently of defined names.

HttpResponse.StatusCode and HttpError.UnsuccessfulStatus now use the enum. A typed
response constructor is added; the existing Int32 constructor remains for callers
using numeric status codes. This changes development metadata signatures: rebuild
library, reference and consumers together. Cast to int for numeric output; enum
ToString gives a name for a defined value and numeric text for an unnamed value.
HttpError.ToString retains numeric status diagnostics.

Compared with retaining only int, the enum supplies discoverable names and useful
static typing at the cost of explicit numeric casts and maintaining the named set.
A closed union would wrongly suggest only listed HTTP statuses can exist. No new
runtime enum representation or Raven convention is introduced; the bridge admits
this exact enum and enum-typed union payloads through its existing enum mapping.

The author clarifies that property/positional patterns are optional ways to inspect
responses, not a preferred coding style. Property patterns need readable properties;
they do not require Deconstruct. No positional signature, structural equality or
copying semantics are introduced by the enum slice. Target property-pattern evidence
is retained in the status fixture rather than assuming the illustrative syntax compiles.

### Cancellation regression follow-up

The prior token/text checkpoint passes the original headers fixture, so the later
failure was not dismissed as pre-existing. The fixture unnecessarily waited for the
uncancelled third request before signalling cancellation of the other two. It now
signals as soon as the two relevant requests arrive; unrelated work remains concurrent
and must still finish successfully. Cancellation and peer-observed connection-close
assertions remain strict. No native deadlines, scheduler behavior or HTTP cancellation
implementation changes are made. This removes that fixture ordering dependency,
without proving the cause of every timing/performance difference between checkpoints.

## Buffered POST checkpoint — 2026-09-25

HttpClient.Post now accepts string/Uri addresses, HttpContent and optional cancellation,
using the same resolution and Send pipeline as Get. HttpRequest.Post creates a request
for direct Send. Content.FromText encodes UTF-8 with text/plain; charset=utf-8;
byte content optionally carries an outbound Content-Type. Request.Content exposes the
buffered bytes to custom handlers and servers. Non-success statuses remain responses.

Like [.NET PostAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.postasync?view=net-10.0),
this supports content and cancellation overloads and buffers the response. Unlike the
abstract .NET HttpContent family, this provisional concrete wrapper only carries bytes;
streaming, custom serializers and general header mutation remain later work. Result
represents expected failures, with cancellation remaining a Task outcome.

The socket provider snapshots at most 1,024 body bytes before DNS, computes byte
Content-Length (including zero), and bounds encoded headers to 2,048 bytes. Content-Type
must be nonempty printable ASCII; control characters cannot inject headers. This is not
a complete media-type parser or charset negotiation. Callers must keep content stable
while consumed. Framing stays provider-owned; no caller-supplied Content-Length.

[RFC 9112 section 6.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3)
defines request body length from framing, including zero when no framing is present.
The server now buffers bounded POST bodies before invoking the callback, rejects
ambiguous/unsupported framing and closes each connection. These bounds make the POC
reviewable but deliberately exclude ordinary larger uploads and chunked producers.
The proposal's fluent builders, general headers and additional verbs are not committed
by this checkpoint. See the [focused fixture](experiments/http-post/README.md).

No native socket/scheduler or Raven compiler policy changes. Bridge signatures admit
new public members and retain internal-only request serialization/content metadata.
The reference, managed library and generated fingerprints must be refreshed together.

## Header lookup checkpoint — 2026-09-25

Request and response GetHeaderValues(name) return a fresh Sequence<string> of stored
field values in order. HTTP names use ASCII case-insensitive comparison, not Unicode
or culture-sensitive comparison. Absent or invalid token names return empty; empty
field values remain present. Values are not comma-split or joined, preserving Set-Cookie
and other fields with field-specific grammar. Lookup does not synthesize wire headers.

Primary sources reviewed 2026-09-25:
[.NET HttpHeaders.TryGetValues](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.headers.httpheaders.trygetvalues?view=net-10.0)
returns presence and multiple values through an out parameter;
[RFC 9110 sections 5.1–5.3](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.1)
define case-insensitive names, combination rules and significant same-name field order.
We preserve multiple values but return an empty sequence for absence, avoiding an out
parameter and leaving Headers compatible with existing consumers. This raw-line lookup
is narrower than .NET's parsed, typed collection. It allocates a new sequence and UTF-8
name buffers; no performance improvement is claimed. The alternative of a new HttpHeaders
collection could centralize typed parsing and mutation but would change existing public
property types. Defer that choice until request building needs it. Returning only the
first match would discard useful repeated fields, so it is not the default helper.

[Focused checks](experiments/http-headers/README.md) exercise mixed case, duplicate fields,
empty and absent values, invalid names, commas, result isolation and request content type.
No native runtime, parser, serializer or compiler policy change is needed.

## Stream-backed content direction — 2026-09-25

The author explicitly directs support for streams in HttpContent. This is planned
capability; current Bytes and ReadText still expose buffered content. .NET's
[StreamContent](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.streamcontent?view=net-10.0)
provides the comparison point. Evaluate a content abstraction or factories around the
existing System.IO contracts; do not assume every body is seekable, replayable or has
a known length. Specify ownership/leave-open behavior, one-shot consumption, cancellation
and disposal on failure before adding an overload. Unknown-length wire framing and
response stream lifetime must be coordinated with slice 6; materializing every input
stream would not by itself demonstrate streaming transport. The present synchronous
InputStream contract and replaceable continuation adapter remain constraints to assess.
No StreamContent type, ownership default or public signature is selected yet.

## Request header construction checkpoint — 2026-09-25

WithHeader(name, value) returns Result<HttpRequest, HttpError>. It copies the header
sequence, removes all case-insensitive same-name fields and appends the new field,
preserving other field order, method, target and content reference. The original stays
unchanged. This lets a forwarding handler add context without modifying a caller's
request. Content remains shared; neither request nor exposed Headers promises deep
immutability or concurrent mutation safety. The propagation-based
[sample and fixture](experiments/http-request-headers/README.md) show construction and Send.

Primary sources reviewed 2026-09-25: [.NET HttpHeaders.Add](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.headers.httpheaders.add?view=net-10.0)
validates tokens and field-specific values, mutates a collection and reports invalid
input with exceptions. [RFC 9110 section 7.6.1](https://www.rfc-editor.org/rfc/rfc9110.html#section-7.6.1)
identifies Connection's role in hop-by-hop processing. neoCLR's provisional helper
uses Result and copies the sequence. This costs a request/list allocation but makes
preserving the original explicit. It does not reproduce .NET's typed header parsers.
A mutable HttpHeaders collection remains an alternative when append/remove or typed
headers are needed; adding that now would replace existing Sequence properties.

Names must be nonempty ASCII tokens; values are printable ASCII including space,
with empty allowed. Tabs, CR/LF and non-ASCII values are rejected. The narrow ASCII
policy is a POC restriction, not the complete HTTP field-value grammar. Framing,
connection controls, expectations and encoding stay provider-owned: Host,
Content-Length, Transfer-Encoding, Connection, Keep-Alive, Proxy-Connection, TE,
Trailer, Upgrade, Expect and Content-Encoding are reserved. Content-Type stays with
HttpContent construction. General value semantics (for example Accept parsing) are
not validated. Header construction allows at most 13 stored application fields,
including content type, leaving room for the three generated POST fields.

Socket Send serializes application Headers for both GET and POST, revalidating names,
values and reserved fields before DNS. Duplicate Content-Type is rejected. It computes
Content-Length from body bytes and keeps the combined header bound at 2,048 bytes.
WithHeader may succeed when the final wire head is too large; Send then returns
LimitExceeded. Incoming requests include wire framing fields and cannot be blindly
resent through this outbound provider; build a fresh request for forwarding policy.
This is a managed change; parser, cancellation and native socket behavior are unchanged.

Preflight validation and snapshotting complete before starting the 15-second network
exchange budget. Invalid requests complete directly with their validation error; they
cannot be converted to TimedOut by the exchange completion path. The initial full
fixture failed to observe LimitExceeded for its oversized POST; an isolated oversized
GET returned it. Inspection found that Finish could replace any validation error when
the timer elapsed. Moving the timer after preflight enforces the documented
lookup-to-response scope regardless of validation cost; no new configurable timeout
or claim about the exact original elapsed time is made. Native phase budgets remain.

The author considers eventual Raven with-expression support for suitable With* methods,
but explicitly excludes WithHeader from that expectation. This name/value collection
update and Result return do not represent a direct property-copy operation. Keep this
builder independent of future with-expression support; the method prefix alone is not
a compiler convention. Copying headers implies neither record equality nor deep copying
of content. The development timeline retains the original suggestion and correction.

Final validation: the complete request-header fixture passes with zero live objects,
and the existing trickling-body deadline regression still reports TimedOut and closes
the connection. Its independent .NET baseline passes. API/managed snapshot checks and
public WithHeader signature admission pass; the website build is skipped by direction.

## Common verb checkpoint — 2026-09-25

HttpClient now adds Put, Patch and Delete with string/Uri and optional token overloads;
HttpRequest has corresponding absolute-address factories. All use the existing Send
pipeline and BaseUri rules. Pre-cancellation skips address parsing and dispatch. PUT
and PATCH reuse buffered content with generated byte Content-Length; DELETE creates
empty content. Non-success responses remain inspectable data. The socket provider
rejects a nonempty GET/DELETE body before DNS, and the server rejects their nonzero
request Content-Length. This is a POC policy, not a blanket statement about HTTP.

Primary .NET comparison reviewed 2026-09-25:
[PutAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.putasync?view=net-10.0),
[PatchAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.patchasync?view=net-10.0)
and [DeleteAsync](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.deleteasync?view=net-10.0)
provide string/Uri and cancellation overloads; PUT/PATCH take content and the ordinary
DELETE helper does not. neoCLR adopts that familiar division with Result-based errors,
its existing strict BaseUri policy, fixed buffers and no automatic retry/redirect.
PATCH accepts opaque content; applications choose the patch media type and implement
its semantics. Method helpers do not imply a routing, storage or patch engine.

This additive surface retains the current string Method property; it does not introduce
an HttpMethod enum or unconstrained method constructor. HEAD requires request-aware
response framing and remains in the framing slice; OPTIONS and extension methods
remain open. The [focused fixture](experiments/http-verbs/README.md) checks every new
overload/factory, fake-handler/token behavior, independent client/server wire exchanges,
UTF-8/binary bodies, 204 and unsupported methods. No native or compiler policy change.

## Bounded response framing and HEAD — 2026-09-25

Development checkpoint after the common verbs: the managed decoder accepts one
Content-Length, `Transfer-Encoding: chunked`, or a body terminated by peer EOF.
Decoded content stays limited to 1,024 bytes. Chunk size lines and terminators have
an additional combined 2,048-byte budget; overflow is checked before accumulation.
Partial fixed/chunked bodies fail on EOF, while close-delimited bodies complete at
EOF. Closing the connection remains necessary; close-delimited framing cannot
distinguish a deliberately short representation from a prematurely closed peer.

HEAD has string/Uri request factories and the four usual client overloads, including
BaseUri resolution and token forwarding. Its response completes after headers,
retains representation length metadata and exposes empty content. The server accepts
HEAD and computes the representation length from the supplied buffered response,
but omits body bytes. GET/HEAD/DELETE requests remain bodyless in this checkpoint.
204/304 and HEAD are header-terminated; 205 rejects nonempty content in every framing.
Ambiguous length plus transfer encoding, duplicate lengths/transfer encodings,
invalid chunk sizes/terminators and truncated messages are rejected. Chunk extensions,
nonempty trailers, other transfer codings and compressed content remain explicit
Unsupported outcomes. These are supported-subset limits, not claims that such HTTP
messages are invalid. Informational responses remain deferred.

The baseline is [RFC 9112 section 6.3](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3),
[chunked coding](https://www.rfc-editor.org/rfc/rfc9112.html#section-7.1) and
[RFC 9110 HEAD](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2), reviewed
2026-09-25. .NET HttpClient also understands these framing choices; its
[completion options](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpcompletionoption?view=net-10.0)
separate headers from content buffering. neoCLR still buffers all supported content
before completing Send. This requires no new runtime scheduling contract, but incurs
bounded copying/allocation and cannot yet expose streamed bodies. Keeping only
Content-Length was simpler but excluded ordinary HTTP peers; implementing a full
streaming decoder now would expand ownership/API scope beyond this checkpoint.

Evidence lives in the focused `http-client` framing cases and the extended
`http-verbs` HEAD checks, including a .NET client against the neoCLR server.
The bridge library import limit is 256 reachable methods (application imports retain
128), accommodating these overloads/private machines without widening public access.
EOF and framing helpers remain private to the class-library implementation.

## Known-length source upload checkpoint — 2026-09-26

The earlier planned stream-content direction now has a bounded implementation:
HttpContent.FromStream(InputStream, length, leaveOpen), IsBuffered, Length,
TryGetBytes and Dispose. POST/PUT/PATCH use the same pipeline; HttpSocketHandler
writes headers and then bounded source chunks, preserving current deadlines.
The [upload contract and evidence](experiments/http-stream-upload/README.md) specify
range, ownership, one-shot admission, source errors and cancellation limits. Byte
access is explicitly buffered-only; JSON/text readers do not implicitly materialize
streams. Server response streaming and larger server request bodies are not included.

The author now asks to finish this POC for now. Use the shared
[client/server tracker](http-capabilities.md) for the finish line and future HTTP work,
including modern protocol boundaries. The current source API is not a universal
async body contract, and connection-per-request is not a permanent design decision.

## Future HttpMethod type — proposal, 2026-10-08

Historical proposal; the implemented choices are recorded in the 2026-10-11 section below.

The author suggests considering an equivalent to .NET HttpMethod later. This is
a design candidate, not an implemented API or a change to the native HTTP priority.
HttpRequest.Method currently exposes a string and existing factories select supported
verbs. The earlier common-verb checkpoint describes that implementation, not a
permanent decision against a method type.

An immutable method token could centralize validation and supply named standard
methods while preserving extension methods. A closed enum would need an additional
custom-token representation; retaining strings avoids migration but leaves validation
and comparisons distributed. Value versus reference representation remains open:
compare copying/default-value validity against allocation and GC costs before choosing.
This belongs in the HTTP library; it should not require special CIL or backend semantics.

Primary sources reviewed 2026-10-08:
[.NET HttpMethod API](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpmethod?view=net-10.0),
[pinned .NET 10 implementation](https://github.com/dotnet/runtime/blob/v10.0.0/src/libraries/System.Net.Http/src/System/Net/Http/HttpMethod.cs),
and [RFC 9110 section 9.1](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.1).
.NET supplies standard instances, validates custom tokens, and uses case-insensitive
equality and hashing. HTTP method tokens are case-sensitive. A provisional preference
is to preserve exact spelling and case-sensitive identity, avoiding conflation of
extension methods; this would deliberately differ from .NET comparison behavior and
needs explicit migration tests. Construction failure policy (Result versus fault),
UTF-8/ASCII token validation and token length limits remain undecided.

Introducing a token must not imply support for every method's protocol semantics:
HEAD framing, CONNECT tunneling, request-body policies and server dispatch remain
separate capabilities. Plan a compatible transition for Method consumers and route
registration. Validate standard/custom methods, invalid and non-ASCII tokens, casing,
equality/hash consistency, wire preservation and unsupported-method handling in both
interpreter and native execution before adopting the public API. No performance
improvement is claimed and no implementation is scheduled by this proposal.


## HttpMethod implementation — development, 2026-10-11

The author now explicitly requests a class with predefined properties, Parse and a
constructor accepting custom tokens. `System.Web.Http.HttpMethod` implements that
surface, including Get, Head, Post, Put, Patch, Delete, Options, Trace, Connect and Query.
Construction preserves spelling and faults for invalid ASCII token syntax. Parse
returns `Result<HttpMethod, InvalidHttpMethodTokenError>`, canonicalizes known names case-insensitively,
and preserves unknown method spelling. Whitespace, controls, separators and non-ASCII
characters are rejected; input is not trimmed. There is no additional method-length
limit, though request headers retain their transport quota.

The earlier case-sensitive identity preference remains recorded above as a proposal.
The implemented choice follows the later default-to-.NET author direction: Equals and
GetHashCode are ordinal-ignore-case, as in the pinned .NET 10 source cited above. The
benefit is familiar method-value/set behavior; the cost is conflating custom tokens
that differ only by case. RFC 9110 wire tokens are case-sensitive, so exact protocol
checks can use Method or ToString. Constructor and incoming-request spelling is
preserved; server HEAD framing retains its exact wire-token comparison. The API does
not promise singleton object identity for predefined values. Equality operators are
not supplied in this slice; use Equals for value comparison. Parse uses a typed error
instead of throwing a .NET exception, following neoCLR's existing parser contracts.

`HttpRequest.Method` now returns HttpMethod; callers needing text use Method.Method.
Existing samples are migrated. Four Create overloads accept method plus URL or Uri,
with optional content. Custom requests use ordinary origin-form HTTP/1.1 with existing
body/framing quotas; the server validates and accepts method tokens rather than a
fixed six-verb whitelist. This does not implement CONNECT tunnelling, OPTIONS asterisk
form or protocol-specific QUERY behavior. The client rejects CONNECT with Unsupported
instead of sending an origin-form request pretending to establish a tunnel.

The model is an ordinary library class. It adds no compiler, runtime contract,
metadata format or AOT-specific method semantics. Focused framework tests cover
predefined tokens, canonicalization, constructor spelling, invalid parsing, equality,
hashing/set behavior, and request authoring. Separate interpreted/native client/server
consumers exercise custom method wire spelling and constructor/CONNECT fault boundaries.

## Structured media types — development 2026-10-23

`System.Web.Http.MediaType` is an immutable reference value for a concrete
Content-Type. `Type` and full `SubType` are lowercase ASCII tokens; `Suffix`
provides the final nonempty `+suffix`, `CharSet` is optional, and `Parameters`
returns a retained read-only sequence of decoded `KeyValuePair<string,string>`
values. The backing mutable collection is private. Custom names are supported;
this is not a closed list of registered formats or a serializer registry.

`MediaType.Parse` returns `Result<MediaType,HttpError>`. It accepts outer OWS,
quoted/escaped parameter text and empty semicolon segments. InvalidRequest covers
malformed tokens/quotes, whitespace around `=`, duplicate case-insensitive
parameter names, `q` weights and wildcard ranges. Both input and normalized output
are bounded to 32768 UTF-8 bytes and 100 parameters; excess returns LimitExceeded.
Quoted UTF-8 text is retained, but the existing HTTP wire layer still only sends
ASCII header values. Arbitrary legacy non-UTF-8 bytes are not a string contract.
Registration, required parameters such as multipart boundary, and body validity
are deliberately left to the relevant format consumer.

Equality ignores type/subtype/name case, parameter order and token-versus-quoted
spelling. Charset names are nonempty tokens and normalize to lowercase; other
parameter values use ordinal, case-sensitive equality. This conservative rule
preserves boundaries and unknown parameter data; additional registered
parameter-specific equivalence is not implemented. Equality does not mean media
range matching: `application/json` and `application/problem+json` differ.
`WithParameter` adds/replaces a parameter on a new value, escaping delimiters and
rejecting controls. An exact no-op returns the same instance. It can return
LimitExceeded before building an oversized escaped representation.

The `System.Web.Http.MediaTypes` namespace groups predefined values under
`Application`, `Text`, `Image` and `Multipart`, used as
`MediaTypes.Application.Json` with `System.Web.Http.*` imported. Each property
lazily caches its value; bounded preset type/subtype/suffix/wire strings are
interned. Repeated warm access, ToString and GetHashCode reuse stored results;
parameter reads use borrowed UTF-8 views instead of encoded buffers. Unknown
input is never globally interned or added to an unbounded cache. Simultaneous cold
readers may construct equivalent candidates, following the existing HTTP static
cache pattern; reference identity is not a cross-thread initialization contract.
Iteration can allocate an iterator, and parsing/changed parameters allocate owned
values. No allocation-free parsing or native throughput claim is made.

HttpMemoryContent and HttpStringContent.Create accept typed media types.
HttpStreamContent.Create accepts a MediaType after leaveOpen. They retain
the value and its cached wire spelling. String content always encodes UTF-8;
explicit non-UTF-8 charset declarations return `UnsupportedCharsetError` before encoding, while an absent charset is preserved.
Selecting a media type does not serialize or validate a body. Callers with a raw
Content-Type string can parse it with MediaType.Parse before creating string content.

`HttpContent.GetContentType` exposes producer metadata as Result<Optional<MediaType>,
HttpError>. Received message headers are read using HttpRequest/HttpResponse's
GetContentType: missing yields Ok(None), malformed or duplicate fields yield
Protocol, and valid fields yield Ok(Some). These methods do not consume the body.
They reuse content-owned typed values or cache parsed incoming strings, scanning
current headers on each call so mutations through retained header collections do
not silently return a stale value. No default media type is invented.

Outbound request and response validation uses the same admission grammar, rejecting malformed
legacy Content-Type strings before sending (request rejection precedes DNS).
Wire validation borrows UTF-8 bytes and scans token/parameter boundaries without
materializing a MediaType or allocating parameter collections. Duplicate detection
rescans at most 100 names; this trades bounded scanning for no temporary collection.
Structured parsing invokes this same admission grammar before building its value.
This tightens the previous nonempty/control-character check and can reject callers
that previously sent malformed syntax, duplicates or an Accept expression as a
Content-Type. Raw incoming headers remain inspectable; typed parsing is explicit.
No Accept negotiation/range API, multipart encoder, encoding selection or compiler
change is introduced. Nested static class emission is currently unavailable, so
catalog groups are ordinary classes in a namespace; no temporary metadata encoding
or new Runtime Contract configuration is required.

### Comparison and evidence

Primary sources consulted 2026-10-23:

- [.NET 10 MediaTypeNames](https://learn.microsoft.com/en-us/dotnet/api/system.net.mime.mediatypenames?view=net-10.0)
  provides string names, and
  [MediaTypeHeaderValue](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.headers.mediatypeheadervalue?view=net-10.0)
  provides mutable structured header values. neoCLR retains the decomposition and
  parameter concept but deliberately uses immutable typed presets and Result
  parsing. This avoids caller-side reparsing and mutation of shared presets, at
  the cost of a different API and allocation when changing values.
- [RFC 9110 §§5.6.6, 8.3.1, 12.5.1](https://www.rfc-editor.org/rfc/rfc9110.html)
  defines HTTP parameter grammar, media types and Accept ranges. neoCLR treats
  concrete types separately and rejects ambiguous duplicate names. Empty parameter
  segments are accepted; normalized output removes them.
- [Rust mime 0.3.17](https://docs.rs/mime/0.3.17/mime/struct.Mime.html) demonstrates
  parsed type/subtype/suffix/parameter access as a library value.
  [MimeKit ContentType](https://mimekit.net/docs/html/T_MimeKit_ContentType.htm)
  offers structured MIME parameters and parsing in a .NET library; its broader
  email/MIME serialization and mutable API are not adopted for HTTP.

The executable [.NET comparison](experiments/media-types/dotnet-comparison.json)
uses .NET 10.0.0. It records that .NET accepts whitespace around `=`, duplicate
parameters and wildcard/q forms, but rejects empty parameter segments. It also
compares unquoted boundary/unknown values case-insensitively and distinguishes
quoted from unquoted values. neoCLR's stricter concrete-type parsing and
quote-independent, case-sensitive unknown-value equality are intentional HTTP
contract choices; they are not claims that .NET is defective. No relevant API
review resolution or maintainer criticism was established by the source search.

[Tests and validation](experiments/media-types/README.md) cover the native library
and an independent HTTP peer. Broader charset-specific semantics and an Accept
range API remain future work. This bounded author-requested slice does not change
roadmap milestone ordering.

## Outbound retry policy (2026-12-26)

The development API puts the retry count on HttpClient alongside Timeout. This
lets the client prepare defaults once and apply the same total timeout around every
handler invocation and wait. Application handlers see each attempt. The .NET
[HTTP resilience handler](https://learn.microsoft.com/en-us/dotnet/core/resilience/http-resilience)
supports more strategies and configurable predicates. This slice has a fixed
status policy and a smaller replayable request set. It avoids resubmitting
one-shot bodies and lets callers inspect the last unsuccessful HTTP response.
Retry-After follows [RFC 9110 section 10.2.3](https://www.rfc-editor.org/rfc/rfc9110.html#section-10.2.3).

The [loopback fixture](experiments/http-client/retries/) verifies the request
count and timing at the peer, and checks cancellation and response ownership.
See the [API reference](../api-docs/http-messages.md#httpclient-retries-development-after-preview-20).
