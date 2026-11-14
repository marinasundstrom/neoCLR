# Asynchronous file logger — 2026-11-14

Builds on the [append foundation](../async-file-append-20261114/README.md).
The author explicitly requested asynchronous logging and separate slice commits.

## Qualification

- Focused queue/lifecycle contracts pass in interpreter, JIT and native macOS ARM64:
  destination capture and reload, UTF-8 limits/drop accounting, flush/stop, sticky
  write failure, all-provider draining, early disposal, GC and repeated barriers.
- Existing logging suite: 16 cases and four guards in each mode (48 + 12).
- Standalone file sample: three native runs pass append, filtering and environment overrides.
- Web sample: HTTP behavior, request abort and configured file output pass; graceful
  shutdown returns zero. Initial compilation exceeded 180 seconds, then succeeded
  with a 600-second build limit. The 15-second server lifetime expired during the
  request sequence; the same binary passed with 60 seconds. No performance claim.
- API snapshot refreshed from the matching logging bundle and checked separately.

Reports and source fingerprints accompany this record. Reproduce with
`scripts/validate-async-file-logging.py`, the Neo.Logging.Tests TestSuite project and
`scripts/validate-file-logging-sample.py` using the matching bundle. The local bundle
is `target/async-file-logging-20261114/bundle`; `compose-inputs.py` records its overlay.
The web binary was built with `build-native-project.py --profile http` and exercised
with `validate-neo-web.py`'s sample runner, arguments `0 60`.

## Limits

One append per entry; no batching, rolling, fsync, automatic retry or durable queue.
Dispose is not a graceful barrier: await Stop and inspect its result first.
DropWrite is observable separately from successful Flush. Windows was not executed.
See [the API contract](../../../api-docs/logging.md) for ownership and policy details.
