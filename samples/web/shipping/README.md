# Shipping quotes

Shipping serves an HTML form with the Neo Web framework. Choose a destination and enter a parcel weight to get a quote from the rates stored in PostgreSQL.

The application lives in `src/`, the discovered suites in `test/` and `benchmark/`, and project notes in `docs/`. Both Raven manifests remain available. [Project layout and build outputs](docs/project-layout.md)

## Run locally

[Install the Preview 27 SDK and set up your shell](https://marinasundstrom.github.io/neoCLR/try/). The SDK includes the PostgreSQL provider. The Shipping project lives in the repository. From the repository root, open the sample directory so the app can find its HTML, translations and static files:

```sh
cd samples/web/shipping
```

### Open Shipping in VS Code

Open the Shipping folder to use project-aware hover and navigation. The candidate SDK editor reads `raven.toml` directly. The XML projects also support older editors, the Windows native build and the sample’s compatibility runner.

With the development SDK, install its Raven extension once. From the extracted SDK directory
(`bundle` inside the macOS kit), run:

```sh
code --install-extension editor/raven-vscode.vsix --force
```

Run `neo sdk info` to see which development SDK the CLI selected and why. To choose another installation, run `neo sdk use /path/to/sdk` and reload the VS Code window. Open the Shipping folder with `code .`. Hover over
`CreateBuilder` in `src/Main.rvn` to see the framework method and its return type.
This editor update is newer than the published Preview 27 downloads.

### Set up PostgreSQL

Use a local demo PostgreSQL server on `127.0.0.1:5432` that accepts the `postgres` user with trust authentication on loopback. For a fresh database, run:

```sh
createdb -h 127.0.0.1 -p 5432 -U postgres shipping
psql -h 127.0.0.1 -p 5432 -U postgres -d shipping -v ON_ERROR_STOP=1 -f rates.sql
```

If you already have the seeded `shipping` database, go straight to launching the app. The [seed file](rates.sql) sets Sweden’s example rate to SEK 48.00 per kilogram.

### Launch and verify a quote

```sh
neo run -- 5081 5432
```

The SDK builds the project and starts it on the default JIT. The first argument selects the HTTP port and the second selects the PostgreSQL port.

Open [the local quote form](http://127.0.0.1:5081/), choose **Sweden** and enter **2.5 kg**. The English form shows **SEK 120.00** and the Swedish form shows **120,00 SEK**. To verify the English response from another terminal:

```sh
curl -fsS -H 'Accept-Language: en-US' -d 'country=SE&weight=2.5' http://127.0.0.1:5081/quote | grep -oE '<strong>[^<]+</strong>'
```

Press Ctrl+C in the app terminal to stop the server.

## Run with Docker Compose

Compose runs the Linux x64 JIT and a PostgreSQL service seeded from [rates.sql](rates.sql). From this sample directory, download the [Preview 27 Linux x64 SDK archive](https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.27/neoclr-preview27-linux-x64.tar.gz) into the default build context:

```sh
mkdir -p ../../../target/preview27
curl -fL -o ../../../target/preview27/neoclr-preview27-linux-x64.tar.gz \
  https://github.com/marinasundstrom/neoCLR/releases/download/v0.1.0-preview.27/neoclr-preview27-linux-x64.tar.gz
```

If you already downloaded the archive elsewhere, set `NEOCLR_LINUX_KIT_DIR` to the absolute path of its containing directory. Leave the archive compressed. Build and start the services:

```sh
docker compose -p neoclr-shipping-linux up -d --build
docker compose -p neoclr-shipping-linux logs -f shipping
```

Open <http://127.0.0.1:15080/> once the app prints its listening address. Choose Sweden and enter **2.5 kg** to get **SEK 120.00**. To submit the same English form from the terminal:

```sh
curl -fsS -H 'Accept-Language: en-US' -d 'country=SE&weight=2.5' http://127.0.0.1:15080/quote
```

Compose sets `SHIPPING_LISTEN_ADDRESS=0.0.0.0` and `SHIPPING_DATABASE_HOST=db`. Both default to loopback when running the sample directly. Set `SHIPPING_HOST_PORT` to change the published host port. Only the app port is published, on host loopback. PostgreSQL uses trust authentication on an internal network for this demo. Its volume is initialized from `rates.sql` on first use.

`neo build` compiles the Shipping project against the SDK’s PostgreSQL provider in the build stage. The final image runs the default JIT as an unprivileged user. Use `docker compose -p neoclr-shipping-linux down` to stop this stack and retain its database.

### Run the native Linux executable

On a GNU/Linux x64 build host, [set up the Preview 27 SDK](https://marinasundstrom.github.io/neoCLR/try/) and its [native build prerequisites](../../../docs/x64-console-aot.md). From `samples/web/shipping`, build the managed app, copy its reflection retention file beside the assembly, and publish the HTTP server:

```sh
neo build
cp ShippingQuotes.retention.json bin/neoclr/
neo publish -r linux-x64 --profile http bin/neoclr/ShippingQuotes.dll
cp -R assets public resources bin/neoclr/publish/linux-x64/
```

The Compose override mounts this directory read-only in an Ubuntu container and launches `ShippingQuotes` directly. The runtime container needs neither the SDK nor the JIT. Start it with a separate seeded PostgreSQL service and use port 15081 so the JIT example can run alongside it:

```sh
export SHIPPING_HOST_PORT=15081
docker compose -p shipping-native -f compose.yaml -f compose.aot.yaml up -d --wait
```

Once the server is listening, submit the English form to verify that **2.5 kg** to Sweden costs **SEK 120.00**:

```sh
curl -fsS -H 'Accept-Language: en-US' -d 'country=SE&weight=2.5' \
  "http://127.0.0.1:${SHIPPING_HOST_PORT}/quote" | grep -oE '<strong>[^<]+</strong>'
```

Stop the native stack with `docker compose -p shipping-native -f compose.yaml -f compose.aot.yaml down`. Its database volume is retained.

## Submit a shipment once

Send a client-generated key with the state-changing POST. Reuse that key for every retry of the same parcel, including after a lost response.

```sh
curl -s -c cookies.txt -o /dev/null http://127.0.0.1:5081/login \
  --data-urlencode 'username=customer' --data-urlencode "password=$SHIPPING_DEMO_PASSWORD"
curl -i -b cookies.txt http://127.0.0.1:5081/api/shipments \
  -H 'Idempotency-Key: parcel-73' -d 'country=SE&grams=2500'
```

The first submission and a matching retry both return HTTP 201 and the same shipment ID as plain text. A different destination or weight with that key returns 409. A fresh key creates another shipment, even for an identical parcel. Country codes are trimmed and uppercased, and weight is compared as whole grams. Supply a destination in the rates table and 1 through 1,000,000 grams.

The endpoint filter requires one key of 1–128 ASCII letters, digits, hyphens or underscores. Registration requires sign-in. Keys are case-sensitive and scoped to the signed-in customer. The unique database constraint arbitrates concurrent inserts before a retry reads the winning row.

With `SHIPPING_DEMO_PASSWORD` set in both shells, run `python3 scripts/check-submission.py 5081 <postgres-container>` against a disposable sample database. It races two requests, retries the winner, checks conflicts and verifies the stored rows through PostgreSQL.

## Request a shipment representation

Use `GET /api/shipment?grams=1250` for the shipment document or
`GET /api/weight?grams=1250` for the mass alone. Both accept whole grams from
1 through 1,000,000 and return 400 for invalid weights. These previews do not
create a shipment. The handler returns the same value for both media types.
Neo.Web selects its formatter from the request’s `Accept` header.

```sh
curl -H 'Accept: application/json' 'http://127.0.0.1:5081/api/shipment?grams=1250'
curl -H 'Accept: application/xml' 'http://127.0.0.1:5081/api/shipment?grams=1250'
```

The JSON weight contains a numeric value of 1.25 and the unit `kg`. In XML,
the shipment and weight elements belong to `urn:shipping`, and the weight
carries an unqualified `unit="kg"` attribute. Both representations use the
[shipping label converters](../../shipping-labels/README.md).

Run `python3 scripts/check-api.py http://127.0.0.1:5081` to check the HTML form, both representations and the error responses.

[Main.rvn](src/Main.rvn) wires the services and routes. [QuoteHandlers.rvn](src/QuoteHandlers.rvn) handles form submissions.
[QuoteViews.rvn](src/QuoteViews.rvn) owns the HTML and the choice to show ISO currency codes.
[ShippingApi.rvn](src/ShippingApi.rvn) configures the mass wire format and XML output for the two API routes.
Neo.Web supplies the default JSON output formatter.

## Test from a phone

Keep the app running. In a second terminal with `cloudflared` installed, start a temporary Cloudflare Quick Tunnel to the app’s HTTP port (5081 in the example above).

```sh
cloudflared tunnel --no-autoupdate --protocol http2 --url http://127.0.0.1:5081
```

Open the HTTPS address ending in `.trycloudflare.com` printed by that command on your phone. Anyone with the address can use the sample while the tunnel is running. PostgreSQL stays on loopback. Submit a parcel quote to check the round trip, then press Ctrl+C in the tunnel terminal to close public access. A new tunnel generates a new address.

## Follow one submission

1. `GET /` renders the form. Request localization uses the browser’s language preferences to select English, Swedish, Spanish, or Hebrew for the quote, sign-in, and account pages. English is the default. To try the right-to-left layout, set Hebrew (Israel) as your preferred browser language or send the header `Accept-Language: he-IL`. The form, account navigation, footer, and quote accent follow the reading direction. Formatting culture is negotiated separately. A request with only `es` or `es-MX` gets Spanish text and the default `en-US` number and currency formatting.
2. `POST /quote` awaits `request.ReadForm()`. The handler accepts exactly one country and one weight and rejects extra fields or files. An HTML number input submits its machine-readable value even when the browser displays a decimal comma.
3. Neo.Web supplies the handler’s `ShippingRates` service from DI. The PostgreSQL implementation opens a connection for the request, binds the country as a SQL parameter and reads its price per kilogram and currency code as a `Rate<Money, Mass>`.
4. The quote multiplies the typed tariff by the parcel mass and formats the resulting money to two decimal places. The form discovers units from `Mass.Info.Units` and offers kilograms and pounds for the breakdown. For a tariff of 48 SEK/kg, selecting pounds displays 21.77243376 SEK/lb. Parcel weight is entered in kilograms in either case. Changing the database rate affects the next quote. A quote creates no shipment or label.

Shipping reads the country choices from `assets/quote.html` at startup and prepares the localized, selected variants with the HTML DOM and writer. Requests reuse the prepared menu. [Country menu implementation](src/CountryMenu.rvn) · [Rendering measurements](../../../benchmarks/html-dom/shipping-menu/README.md)

The sample rates are illustrative. Accepted weights run from one gram to 1,000 kg, in whole grams. Translations live in [resources](resources). The longer-term fulfillment scenario is described in the [shipping app plan](../../../docs/design/shipping-app.md).

## Test a shipping quote

See [Choose how to test a web application](../../../website/content/features/neo-web/index.md#choose-how-to-test-a-web-application) for a comparison of handler calls, in-process HTTP, a running server and browser tests.

With the standalone development CLI and a framework-enabled SDK, run the discovered tests from this directory:

```sh
neo test
```

Use `neo test --interpreter` to run the same suite on the interpreter. For an SDK without `Neo.Testing.props`, the [compatibility runner](scripts/run-compat.sh) builds the test registry from this checkout. From this directory, run `./scripts/run-compat.sh test interpreter` with `NeoClrBundleRoot` set and the SDK’s `rvnc` and `neoclr` on PATH.

The [handler tests](test/QuoteHandlerTests.rvn) pass a fake rate service to the same `Calculate` handler used by the app. They check the price and currency, verify that an invalid weight causes zero lookups, and simulate a rate service outage.

The [HTTP integration tests](test/QuoteIntegrationTests.rvn) use a `WebApplicationFactory` configured with the quote routes and a fake rate service. Each call to `CreateClient()` gets its own client against the same host. One client opens the quote page, reads the form method and action through `HtmlDocument.Parse`, posts the parcel, and checks the price element’s text. A second client submits the localization and validation cases. The suite awaits `StopAsync()` after the requests finish. The tests exercise routing, request localization, form decoding and HTML rendering for English, Swedish, Spanish, and Hebrew without opening a socket or starting PostgreSQL.

The [HTML parser and DOM unit tests](../../../runtime/System.Web/test/HtmlTests) check the parser independently of the app.

For the full-server smoke test, start the app with the sample database as described above. The browser submits the Swedish form over HTTP with JavaScript disabled and checks that 2.5 kg to Sweden costs 120,00 SEK.

```sh
python3 -m venv .venv
.venv/bin/pip install playwright
.venv/bin/playwright install chromium
.venv/bin/python scripts/check.py http://127.0.0.1:5081
```


## Measure country-menu parsing

Run the production parser on a small in-memory HTML fragment and verify its output on each operation:

```sh
neo benchmark --category render
```

The CLI prints a timing summary and the path to the JSON report. This benchmark runs without PostgreSQL. [Benchmark source](benchmark/CountryMenuBenchmarks.rvn)

## Measure warm requests

Start a separate local instance with the seeded rates and run
`python3 scripts/benchmark.py 5081` from this directory. The client warms the four routes,
then reports latency, successful requests per second and failures with one and four
clients. Use `--rounds` and `--clients` to change the workload.

## Sign in to the customer account

Set `SHIPPING_DEMO_PASSWORD` before starting the app to enable the **Sign in**
link on the quote page. Use the username `customer` and the password you set.
The browser posts the form to `/login` and follows a redirect to `/account`.
Start with a parcel quote and select **Register this shipment** to carry the
destination and weight through sign-in. Review the parcel, then select
**Register shipment**. Your account shows your 50 most recent registrations.
Refreshing the account page or resubmitting the same confirmation creates one
shipment. Select **Sign out** to end the session.

### Follow a quote into the account

1. [QuoteViews.rvn](src/QuoteViews.rvn) renders the price and a link carrying the destination and whole grams. Getting a quote creates no shipment.
2. [CustomerAccount.rvn](src/CustomerAccount.rvn) serves the [sign-in form](assets/account/login.html). Hidden form fields carry the parcel through sign-in. A successful POST issues an opaque session cookie and redirects to confirmation. The browser sends the cookie on subsequent requests.
3. The [account page](assets/account/account.html) shows the parcel for review. Its registration form includes a fresh idempotency key. Only the confirmation POST writes to PostgreSQL.
4. [ShipmentSubmissions.rvn](src/ShipmentSubmissions.rvn) stores the parcel under the authenticated subject. The handler redirects to the account, where a fresh query lists that customer's shipments. Signing out clears the session. Shipment history stays in the database.

This demo has one account and one in-memory session. A new login replaces the
previous session. The account HTML lives outside the public directory and its
route requires authorization. Run the browser check with the same environment
variable and the running app’s address:

```sh
.venv/bin/python scripts/check-account.py http://127.0.0.1:5081
```

Use `scripts/check-account.py URL --register` against a disposable, freshly seeded database to exercise the full registration and replay flow. Existing sample databases can rerun `rates.sql` to add the owner column. Earlier unowned shipments stay out of account history.
