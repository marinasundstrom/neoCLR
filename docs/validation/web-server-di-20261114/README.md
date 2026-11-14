# DI-selected server providers — 2026-11-14

The author requested an endpoint-based server/listener contract, with HttpServer as
the DI default and options configuration, plus listener-free tests of the real pipeline.
See [the design and comparison](../../design/web-server-providers.md).

## Qualified behavior

All 12 native framework tests pass on macOS ARM64. The three added cases cover:

- An in-process provider invokes the real routing/middleware/endpoint pipeline without
  a socket, listener, HttpClient or HttpServer. It checks response status/headers,
  route values, scoped dependency identity/lifetime, 404/405 and sanitized failure
  responses, normal-versus-aborted request tokens, pre-cancellation without provider
  invocation, and shutdown joining an outstanding endpoint before DI disposal.
- Decoded-request construction validates origin-form targets, authorities and header
  syntax, snapshots headers and retains the supplied content.
- DI selection preserves externally owned instances, propagates selected-provider
  validation failures and disposes owned providers on failed Build. Invalid default
  server configuration is ignored when a replacement provider is selected.

The existing nine HTTP/hosting tests continue to cover the default implementation,
startup options capture, routing, middleware, request cancellation and joined lifetime.
The real HTTP sample passes 31 independent HTTP checks and exits zero after draining
its asynchronous file logger. Four API snapshot checks, four library-layout checks
and the API reference/source check pass. No website build, Windows execution or
performance claim is included.

## Inputs and reproduction

System.Web is rebuilt first for HttpServerRequest.Create, then Neo.Web is rebuilt
against that matching bundle. The preparation tool now limits System.Web references
to its core dependencies, preventing a downstream Neo.Web reference from requiring
the assembly currently being rebuilt. Compiler hashes and source fingerprints are
retained in http-build-evidence.json and the two consumer reports.

```sh
python3 scripts/prepare-http-foundation-bundle.py --bundle <base-bundle> --output <fresh-http-directory>
python3 scripts/validate-neo-web.py --bundle <fresh-http-directory>/bundle \
  --output <fresh-validation-directory> --mode native --component tests --component sample
```

Local qualification used target/web-server-di-20261114/http-final/bundle, the
framework tests-final output and the independently built sample-final executable.
The API audit uses the source-equivalent validation-5 bundle and matching bundled
Raven/RavenDoc binaries. Reports retain the actual binary hashes for each build.
The sample runner is validate-neo-web.py's existing independent HTTP check, with
arguments `0 60`. Only corrected consumer runs qualify the slice.

The native compiler required explicit internal method-group adapters instead of
new generated closures, and an HttpContent base annotation for inherited disposal
in the factory test. These preserve the API and lifecycle semantics; no compiler
source was changed. The reference includes all provider types and Create; manual
type supplements supply native renderer declaration links.

Other production server implementations, richer readiness/address capabilities and
new HTTP protocol versions remain future work. Current request types describe HTTP/1.1.
