# Shipping project layout

The application project produces the deployable `ShippingQuotes.dll` assembly. A Raven module is a logical unit of code corresponding to a namespace. A project can contain a module and its submodules across several source files. Folder names tell the CLI where to look for different kinds of work. They do not determine module names or assembly boundaries.

| Path | Role |
| --- | --- |
| `src/` | HTTP entry point, quote handlers, rates, rendering, customer accounts and submissions |
| `test/` | Handler and in-process HTTP tests, fixtures and the suite project discovered by `neo test` |
| `benchmark/` | Discovered benchmark for parsing the country selector with the production parser |
| `scripts/` | Browser and API checks, submission checks and the HTTP benchmark for a running server |
| `assets/` | Server-rendered HTML templates for quotes and customer accounts |
| `public/` | Static files the browser can request |
| `resources/` | Translated messages |
| `docs/` | Project documentation |
| `raven.toml`, `ShippingQuotes.rvnproj` | Equivalent TOML and XML application projects. Both include the shared shipment types from ShippingLabels. |

For project-aware navigation in VS Code, keep the XML project and open the Shipping directory with the matching Raven extension. The CLI builds the application from `raven.toml` and discovers the two suite projects by folder.

From the Shipping directory, run `neo test` or `neo benchmark --category render` using the standalone CLI and a framework-enabled SDK. Each suite has a small XML project to include its shared production sources. Run the tests from a neoCLR checkout. The test project also compiles the in-process server and application factory from `extensions/Neo.Web/test/Neo.Web.Tests/`. The CLI supplies the suite entry point and the framework discovers the attributed methods. For a direct SDK build, `test/raven.toml` and `test/ShippingQuoteTests.rvnproj` use the entry point in `test/runner/`. The TOML build also uses the registration file there. The app and suite projects keep their compiler outputs in their respective `bin/neoclr/` directories. CLI 0.2.1 writes generated entry points and benchmark reports under `artifacts/`. The development CLI uses `obj/neo/` for generated entry points and prints the completed report path under `bin/benchmarks/`.

The benchmark parses an in-memory HTML fragment and verifies the replacement marker. For real page rendering strategies, see the [country-menu comparison](../../../../benchmarks/html-dom/shipping-menu/README.md). For HTTP latency and throughput, use the [external request benchmark](../README.md#measure-warm-requests) against a running server.
