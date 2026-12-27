# Case Building an experimental Neo.Web application

The Neo.Web reference application greets visitors and records visits in memory.
It is the starting point for further Neo.Web development. Its APIs are provisional
and require a matching development bundle with the optional Neo.Web library.

[Complete source and build instructions](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web)
· [Download the reference app](/samples/neo-web.zip)
· [API reference](/docs/neo-web.html)

## Compose and run

From `samples/web`, WebDemo reads `appsettings.toml`, registers a singleton
visit store and creates a greeting service per request. The service receives the
application’s configuration through its constructor. The [hosting walkthrough](/features/neo-web/#follow-a-greeting-request)
follows a greeting through the middleware, endpoint and HTTP response.

The command-line arguments select port (8080 by default) and run duration (60 seconds
by default). Use port zero for an available port. Startup prints the actual URL.
The sample's timer requests Stop, Main awaits the lifetime, and disposal follows.
The timer is a demonstration of application-controlled shutdown, not a hosting limit.

## Serve requests

```raven
{{NEO_WEB_HOME}}
```

Home receives an injected request-scoped service, awaits queued work, and returns
a typed text result. The scope remains valid across await. Registration inspects
the structural function contract and caches bindings.

WebDemo uses a [route group](/features/neo-web/#route-groups-development) for
both greetings under `/hello`. Nested groups contribute the team and items
prefixes to `/teams/{team}/items/{id}`. Run with `--list-endpoints` to see the
effective routes before opening a listener. To see the versioned item paths, compare
[WebDemo’s full and version 2 OpenAPI documents](/features/neo-web/#compare-the-openapi-documents).

| Request | Result |
| --- | --- |
| `GET /` | `Hello, neoCLR!` |
| `GET /teams/Blue%20Sky/items/42` | `Blue Sky item 42` from parent and child captures |
| `GET /hello/Ada` | `Hello, Ada!` |
| `GET /hello/current` | Literal route wins: `The current visitor is neoCLR` |
| `POST /visits` | 201 with `Visit 1`, then `Visit 2`; a console log accompanies each visit |
| `GET /visits` | 405 with `Allow: POST` |
| `GET /items/42` or `GET /mapped-items/42` | Both return `The answer`. A negative ID returns 400; another nonnegative ID returns 404. [Compare the two handlers](/features/neo-web/#map-handler-values-to-http-responses). |
| `GET /download` | A [domain-object mapper](/features/neo-web/#turn-a-domain-object-into-a-download) sets the attachment filename to `note.txt`. |
| `GET /items/nope` | 400 without entering the handler |
| `GET /search?q=Ada&page=2` | Query values and an injected service produce a greeting |
| `POST /greetings` | Send JSON or XML and request the response format with `Accept`. [Compare the 201 responses](/features/neo-web/#content-negotiation). |
| `POST /greetings/echo` | Echo a greeting object. [Follow its shared schema reference](/features/neo-web/#follow-a-shared-schema-reference). |
| `POST /outcomes/echo` | Echo a JSON message with [Result and Optional fields](/features/neo-web/#read-result-and-optional-in-a-response-body). |
| `GET /cached` | One small immutable computed response is cached by example middleware |
| `GET /uncached` | The same computation executes on every request |
| `GET /cache-stats` | Hit, miss and execution counters |
| Unknown route | 404 |

```sh
curl http://127.0.0.1:8080/hello/Ada
curl -X POST http://127.0.0.1:8080/visits
```

The greeting is a plain-text response. Visit counts are local to the process. Query values, JSON request DTOs and function/typed middleware
are supported within the development limits. The
[Neo.Web guide](/features/neo-web/) explains the current boundaries and lifecycle.

The handlers in `Endpoints.rvn` are ordinary functions with explicit arguments.
The sample's `test/WebDemo.Tests` project calls those functions without starting a
server and asserts the payloads and closed HTTP outcomes. Shared testing helpers
remain local to the sample. Framework behavior has its own NeoClr.Testing project
under `extensions/Neo.Web/test`.

Response caching is deliberately an application example: one immutable public text
endpoint, a bounded singleton store, and fresh response content on every hit.
Authentication/cookie/cache-control requests bypass it. There is no expiry or
general HTTP cache policy. A dedicated harness compares the same computation with
caching enabled and disabled across interpreter, JIT and AOT.

## Request cancellation

`GET /wait-for-abort` waits on an injected `CancellationToken`. Closing the client
connection makes the handler log `REQUEST ABORT OBSERVED` and finish. The HTTP
validator opens a real TCP connection, waits for handler entry and then closes it;
the separate logic test supplies a cancelled token directly. Neither requires a
special web testing framework. Successful responses leave their request token
uncancelled, while server shutdown cancels active requests and joins the handlers.
Unread socket data can delay disconnect detection in this experimental provider.
