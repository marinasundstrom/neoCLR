# Shipping release benchmark

Run this benchmark on the final SDK candidates before publishing. Use the same protocol on macOS ARM64, Linux x64 and Windows x64. Prior platform GC qualifications remain useful for comparing two collector policies on the same machine.

Build Shipping once and distribute the same managed assembly, dependency and reflection manifests, and asset bytes to all three hosts. Use the same managed framework build in all candidate SDKs. Seed a dedicated loopback PostgreSQL instance from the sample’s `rates.sql`. Match the server version, authentication, tariff and database placement. Use native hardware and record the CPU model, operating system, available memory, PostgreSQL version and native linker version. Label virtualized or emulated runs separately.

For each installed SDK, run the command below with its `neo` executable, RID and archive. Use a matching MSVC x64 developer shell on Windows. The harness requires Python and psutil 7.2.2. Pass the SHA-256 of the known-correct complete English quote page for the frozen inputs. The earlier Shipping fixture produced `20c23bd466c3973a013651d08be1f88cd14ddb86bc5e5a7b0a70c789e1adc185`.

```sh
python measure.py --neo <sdk>/bin/neo --rid linux-x64 --sdk-archive <sdk-archive> \
  --inputs <shared-input-archive> --assembly <app>/ShippingQuotes.dll \
  --assets <app-assets> --pg-port 5432 --expected-quote-sha256 <page-hash> --output <new-directory>
```

The harness performs a fresh HTTP-profile publish with the installed compiler and records elapsed time and executable size. It launches that executable three times. Each process posts the same 2.5 kg parcel to Sweden with `Accept-Language: en-US`. A successful quote must return HTTP 200, contain **SEK 120.00** and match the expected page digest. Listener readiness and time from launch to the first verified quote are separate measurements.

Eight serial requests warm each process. The measured windows then cover 100 requests at one client, 400 at four, 400 at eight and 100 at one to check recovery. Each client reads the complete response before opening another connection. The report includes outcome counts, verified requests per second, p50 and p95 latency, process CPU per window and peak sampled server RSS at 100 ms intervals. RSS excludes the client and database. A correctness failure stops the run and retains the partial results.

Compare runs only after checking the recorded framework, application, asset and response hashes. Report the range across launches. Compare publish times only on hosts with comparable toolchain-cache state. Different CPU architectures, operating systems and host linkers are part of the deployment target and limit what a speed difference can establish.
