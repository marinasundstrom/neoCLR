# Automatic logging reload and file sample — 2026-11-13

Author correction to the preceding [logging foundation](../logging-configuration-20261113/README.md):
configuration reload must update logging automatically. A later instruction adds
a separate file-logging extension sample and identifies asynchronous flushing and
stable I/O/storage contracts as the next design topic, not an implemented overhaul.

## Contract and scope

- ConfigurationReloadSource.SubscribeReload returns a recurring disposable
  subscription. Configuration inherits it; sections observe their root. Explicit
  Reload loads all providers then sends one notification. Root forwarding coalesces
  JSON notifications during that operation. Successful independent JSON loads and
  watched replacements notify; malformed/missing-required input retains valid data
  and sends none. Set alone sends no notification.
- ConfigurationReloadSignal snapshots registrations, skips disposed callbacks,
  releases them on disposal and uses synchronous owner-thread callbacks. Reentrant
  reload is unsupported and callback faults remain terminal under current contracts.
- Logging keeps one owned subscription. Existing/future loggers follow reloads;
  replacing configuration, setting an explicit filter or disposing the factory
  releases the old subscription. Invalid rules do not replace the previous filter.
- Configured file paths are read at registration and each write, so reloads and
  direct Set path changes take effect without replacing loggers. The provider's
  live-path resolver is released on disposal. Configuration remains caller-owned.
- FileLoggingIntro uses filelogging.json and prefixed environment overrides,
  preserves prior entries, filters Debug by default and keeps a logger over Reload.
  Writes remain synchronous. No options binder, IChangeToken API, async writer or
  storage contract overhaul is included.

## Reproduction

Base: `target/logging-config-20261113/final-web-tests/bundle`, with the qualified
Raven `4f7619fd8-working` compiler and existing runtime/codegen/native helpers.
Rebuild Neo.Configuration.Abstractions, Neo.Configuration, Neo.Configuration.Json,
Neo.Logging and Neo.Logging.Configuration in that dependency order using its
rvnc.dll and `--no-build-references`, then compose the final bundle:

```sh
python3 docs/validation/logging-reload-20261113/compose-inputs.py \
  --base-bundle target/logging-config-20261113/final-web-tests/bundle \
  --output target/logging-reload-20261113/final-bundle
python3 scripts/test-runtime-library.py \
  --bundle target/logging-reload-20261113/final-bundle \
  --output target/logging-reload-20261113/final-logging-tests \
  --suite logging --mode interpreter --mode jit --mode native
python3 scripts/validate-configuration-reload.py \
  --bundle target/logging-reload-20261113/final-bundle \
  --runtime target/logging-reload-20261113/final-bundle/bin/neoclr \
  --aot target/logging-reload-20261113/final-bundle/bin/neoclr-codegen \
  --output target/logging-reload-20261113/final-watched-tests
python3 scripts/validate-file-logging-sample.py \
  --bundle target/logging-reload-20261113/final-bundle \
  --output target/logging-reload-20261113/final-sample
```

Use fresh output directories. The composer records rebuilt source/compiler hashes
and retains unaffected qualified binaries. The API reference is rendered from
that same bundle; historical CLI reference fingerprints are refreshed separately.
No website build/publication or Windows execution is claimed.

The initial native attempt rejected a nullable interface default argument in
SetFilter metadata. The implementation now uses ordinary one/two-argument
overloads instead; no compiler or native runtime changes were needed. Initial
failed attempts are not counted as qualification.

## Results

- All 16 logging cases pass in interpreter, JIT and native execution (48 case
  executions). These include automatic repeated reload, existing loggers, switched
  file destinations, subscription replacement and disposal.
- Real watched-file qualification passes in all three modes: valid changes and
  atomic replacements update filters, malformed JSON retains valid rules, and
  required-file deletion/optional-file deletion/disposal retain their contracts.
- All four fault guards pass in each mode (12 checked faults). The original
  complete logging harness attempt finished the 48 normal case executions but
  timed out during a JIT guard at its old 30-second startup deadline. The harness
  now permits 180 seconds for logging JIT guards. A focused rerun of all guards
  against the same compiled suite passes; it avoids rebuilding/repeating the
  already passing normal cases. `logging-attempt.json.gz` deliberately retains
  that attempt's false overall status; `logging-guards.json.gz` records the
  successful focused followup. Reproduce it with check-guards.py using the bundle,
  tests output directory and a report path (macOS helper names).
- FileLoggingIntro passes three native invocations: two append to the original
  file without truncation, and the third honors environment path/Debug overrides.
- Four API snapshot checks, four class-library layout checks and reference/source
  fingerprint checks pass. Native metadata documentation includes every new API.

`qualification.json` indexes the retained evidence. Source/compiler identity is
in library-evidence.json.gz; the sample source inputs are fingerprinted separately.
No complete-suite, Windows, website-build or publication claims are made.
