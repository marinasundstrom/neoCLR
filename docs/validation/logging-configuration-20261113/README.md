# Logging configuration and Neo.Web settings — 2026-11-13

Author-directed followup to the [configuration foundation](../configuration-environment-20261113/README.md).
The implementation adds a synchronous UTF-8 append provider, source-independent
logging rules and Neo.Web base/environment JSON plus process environment defaults.
This is development qualification on macOS ARM64; no Windows execution, full
platform matrix, website build or publication is claimed.

## Reproduction

The base bundle is `target/configuration-env-20261113/final-native/bundle`, built
with the qualified Raven `4f7619fd8-working` bridge. Rebuild System.Runtime,
Neo.Logging and Neo.Logging.Configuration with that bundle's `rvnc.dll`; then:

```sh
python3 docs/validation/logging-configuration-20261113/compose-inputs.py \
  --base-bundle target/configuration-env-20261113/final-native/bundle \
  --output target/logging-config-20261113/final-inputs
cargo build --release -p neoclr -p neoclr-codegen
python3 scripts/prepare-jit-bundle.py \
  --bundle target/logging-config-20261113/final-inputs \
  --runtime target/release/neoclr --jit-compiler target/release/neoclr-codegen \
  --host-recipe target/http-message-surfaces/primitive9/build.json \
  --output target/logging-config-20261113/final-native
python3 scripts/test-runtime-library.py \
  --bundle target/logging-config-20261113/final-native/bundle \
  --output target/logging-config-20261113/final-logging-tests \
  --suite logging --mode interpreter --mode jit --mode native
python3 scripts/validate-neo-web.py \
  --bundle target/logging-config-20261113/final-native/bundle \
  --output target/logging-config-20261113/final-web-tests --mode native
```

The composer retains unaffected qualified libraries and records exact rebuilt
source/compiler hashes. The web harness rebuilds Neo.Web against those libraries,
records its sources, and refreshes bundle manifests. Use fresh output directories.
Native API documentation is rendered from that final web bundle, including the
optional adapter assembly; the historical CLI scaffold is only fingerprinted.

## Checks and scope

- Logging contracts cover global/provider/category precedence, case-insensitive
  category matching, wildcard boundaries, lazy formatting, snapshot reapply to
  existing loggers, file-path configuration, existing-file preservation, UTF-8,
  append creation/preflight errors and disposal. Guard processes exercise invalid
  levels, multiple wildcards, empty file paths and write failures.
- The HTTP sample runs with shipped base and Development JSON in a private working
  directory. Environment variables override Greeting and the file path. Assertions
  inspect actual startup/debug and HTTP visit log entries, and reject creation of
  either default log filename. Existing HTTP and framework contracts are retained.
- Rust storage/exact native-binding checks and a C adapter probe (clang with
  `-Wall -Wextra -Werror -fsanitize=undefined`) cover append and overwrite behavior.
- Native budget checks enforce matching codegen/host limits and accept/reject the
  selected-function boundary. The combined graph required increasing the bounded
  function table from 4,096 to 8,192; type limits stay unchanged.
- API snapshot source-link/extraction and class-library layout checks run without
  a website build. Extension-container declaration links use documented supplements.

Initial attempts exposed the old function cap and an exact diagnostic expectation
for a retained DI AddTransient JIT call. The harness now accepts that specific
warning, not arbitrary diagnostics. The boundary test now uses a shallow call tree
so the function limit is tested independently of per-method instruction limits.
A local-project Neo.Web build used stale System.Web references; the reported web
qualification instead compiles against the coherent verified bundle. None of these
initial attempts is counted as passing qualification.

File logging blocks on each append, has no rolling/queue/durability guarantee and
terminates on I/O failure. Configuration filters are snapshots; reapply explicitly
after reload. Windows adapter source is present but unqualified here. These are
recorded gaps, not claims of full Microsoft.Extensions.Logging/hosting parity.

## Completed focused checks

The logging suite passes all 14 cases in interpreter, JIT and native execution
(42 case executions), plus all four guard processes in each mode (12 faults
checked). Six codegen library budget checks, the append Rust/binding checks,
four class-library layout checks and four API snapshot checks pass. The native
API render and reference/source fingerprint check pass.

An initially broad `cargo test ... budget` also selected two unrelated native C
integration probes; those failed to link with the machine's incompatible default
macOS 27 SDK/toolchain pairing. The focused `--lib budget` run passes all six
relevant checks. Native append and application builds use the explicitly selected
Xcode toolchain instead; no platform regression conclusion is drawn from that
unrelated default-SDK failure.

Neo.Web native qualification passes seven framework tests, four direct sample
handler tests and the HTTP reference-app checks. The actual file contains the
Development debug startup marker and HTTP visit entries at the environment-selected
path. See `web-report.json.gz` for responses, process output and file-log evidence,
`logging-report.json.gz` for all three modes/guards, and
`library-evidence.json.gz` for rebuilt source/compiler identity.
