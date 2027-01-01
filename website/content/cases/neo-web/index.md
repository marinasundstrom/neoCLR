# Record visits with Neo Web

WebDemo greets visitors and counts visits for the lifetime of the application. Send two requests to the same endpoint to see how routing, dependency injection and a typed HTTP result work together.

<a id="build-a-neo.web-application"></a>
<a id="case-building-an-experimental-neo.web-application"></a>
<a id="compose-and-run"></a>

## Start WebDemo

Use the [WebDemo project and build instructions](https://github.com/marinasundstrom/neoCLR/tree/main/samples/web#build-and-run) with a matching SDK that includes the `Neo.Web` module. From `samples/web` the development SDK can select the app with `neo run --project src/WebDemo/raven.toml -- 0 30`. Its manifest references the local WebDemo.Logic project. Starting here also lets the app find its settings. Pass `0 30` to choose an available port and run for 30 seconds. Set `base` below to the URL printed on the `LISTENING` line.

<a id="serve-requests"></a>

## Record the first visit

This is the handler that WebDemo registers for the visit endpoint:

```raven
{{NEO_WEB_VISIT}}
```

```sh
curl -i -X POST "$base/visits"
```

1. At startup, WebDemo registers a singleton `VisitStore` and maps `POST /visits` to the `Visit` function.
2. When the request arrives, Neo Web supplies the store and a logger factory to the handler. `visits.Record()` increments the count and returns its new value.
3. The handler logs `Recorded visit 1` and returns `TypedResults.Created("Visit 1")`. The client receives **201 Created** with the body `Visit 1`.

Run the same command again. The body reads `Visit 2` because both requests used the same store. Restart WebDemo and the first visit starts at 1 again. The [handler tests](https://github.com/marinasundstrom/neoCLR/blob/main/samples/web/test/WebDemo.Tests/Tests.rvn) exercise the same two calls with one store.

<a id="request-cancellation"></a>

## Explore the rest of WebDemo

- Follow [a greeting request](/features/neo-web/#follow-a-greeting-request) to see middleware and a request-scoped service.
- Send JSON or XML to the same endpoint and [select the response format](/features/neo-web/#content-negotiation).
- Compare [a cached response with a fresh one](/features/neo-web/#response-caching-example), or [disconnect a waiting client](/features/neo-web/#request-cancellation).

[Download WebDemo](/samples/neo-web.zip) or run it with `--list-endpoints` to see the registered routes.
