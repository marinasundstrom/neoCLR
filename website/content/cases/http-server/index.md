# A station report over HTTP

A station sends its name to a local service. The service checks that the name is a JSON string and acknowledges the report. The two Raven programs communicate over a loopback socket. A successful exchange confirms receipt without storing the report.

<a id="case-building-a-http-server-app"></a>
<a id="client-connect-and-send-the-report"></a>

## Send the report

The server listens on an available port and prints its number. The client uses that port in its base URL. `PrepareReport` encodes the station name as JSON, and `SubmitReport` posts it to the relative address `reports`. This is the request body for `POST /reports`:

```json
{"station":"Café"}
```

<a id="accept-loop"></a>
<a id="lower-level-example-accept-requests-in-a-loop"></a>
<a id="server-validate-and-acknowledge"></a>

## Follow the acknowledgement back

1. The server accepts an exchange and passes its context to `Configure`. The method and path select the report handler.
2. The handler reads the body as text. `Acknowledge` parses the JSON, looks up `station` and checks its type. A missing or non-string name produces HTTP 400.
3. For the report above, the handler sets status **201 Created** and a JSON body. The server calls `Complete()` to send the response.
4. The client checks for 201 and a Boolean `accepted` equal to `true`. Only then does it print the acknowledgement:

```json
{"accepted":true}
```

<a id="start-web-applications-with-serve"></a>

The sample owns the exchange so its verifier can stop after a known number of requests. For an application that serves requests concurrently and lets the server complete each response, see [Web and HTTP](/features/web/#httpserver-serve-concurrent-requests).

## Run the client and server

The [sample download](/samples/http-json.zip) contains both projects. To reproduce the archived bridge run, use the [September 27 source revision](https://github.com/marinasundstrom/neoCLR/tree/46b40f807a5fdc2a02d5c6ddb3a4673f75afe2b5/docs/experiments/http-json) with its matching runtime, Raven SDK and HTTP runner. From that revision’s `docs/experiments` directory, run:

```sh
python3 http-json/verify.py --case pair \
  --toolchain-root /path/to/runtime --sdk /path/to/raven-sdk \
  --runner /path/to/runtime/tools/http-runner
```

The verifier starts the server, reads its port and checks the client’s output. It also checks that the server prints `Reports served` before exiting. Use `--case all` to check both programs against independent Python peers.

<a id="development-case-a-report-with-a-nested-station"></a>
<a id="a-report-with-a-nested-station"></a>
<a id="shared-models"></a>
<a id="client-fetch-and-submit-the-model"></a>
<a id="server-read-the-nested-request"></a>
<a id="run-the-paired-case"></a>

## Explore the other samples

- Pass `--nested` to fetch a report with a station object and readings, then submit it back. The [JSON mapping example](/features/web/#exchange-a-station-report) shows how the client and server use the shared model.

<a id="development-case-routing-with-typed-parameters"></a>
<a id="routing-with-typed-parameters"></a>
<a id="server-dispatch"></a>
<a id="connecting-client"></a>

- Pass `--routed` to send the report to `/stations/42/reports`. The handler extracts the station ID from the path. See [route matching and typed parameters](/docs/routes.html).

<a id="development-experiment-attributed-item-routes"></a>
<a id="case-attributed-item-routes"></a>
<a id="request-processing-benchmarks"></a>

- The download also includes `runtime-route-mapper`, a catalog service that builds its routes from attributes. For measurements of plain text, JSON and database-backed responses, see [HTTP request benchmarks](/benchmarks/http/).
