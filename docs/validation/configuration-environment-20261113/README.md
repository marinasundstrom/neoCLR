# Configuration environment foundation — 2026-11-13

Author-directed addition on neoCLR main, using the existing unified Raven compiler
bundle (`4f7619fd8-working`, with binary fingerprints in the retained build evidence).
No Raven compiler change or CLI encoding change is required. See the
[contract and primary-source comparison](../../configuration.md#environment-provider-foundation-2026-11-13).

## Reproduction

Use a coherent compiler bundle, such as the GUID-v7 qualified bundle. Build
System.Runtime, then the configuration projects with their references (or use
`--no-build-references` after rebuilding those dependencies). The composition script
records source hashes, retains unchanged libraries and adds the optional provider
assembly to the library catalog and compiler references.

```sh
dotnet target/guid-v7-20261113/native-bundle/bundle/sdk/tools/rvnc/rvnc.dll \
  neoclr --project runtime/System.Runtime/src/System.Runtime/System.Runtime.rvnproj
dotnet target/guid-v7-20261113/native-bundle/bundle/sdk/tools/rvnc/rvnc.dll \
  neoclr --project extensions/Neo.Configuration/src/Neo.Configuration.Json/Neo.Configuration.Json.rvnproj
dotnet target/guid-v7-20261113/native-bundle/bundle/sdk/tools/rvnc/rvnc.dll \
  neoclr --project extensions/Neo.Configuration/src/Neo.Configuration.EnvironmentVariables/Neo.Configuration.EnvironmentVariables.rvnproj
python3 docs/validation/configuration-environment-20261113/compose-inputs.py \
  --base-bundle target/guid-v7-20261113/native-bundle/bundle \
  --output target/configuration-environment-inputs
cargo build --release -p neoclr -p neoclr-codegen
python3 scripts/prepare-jit-bundle.py --bundle target/configuration-environment-inputs \
  --runtime target/release/neoclr --jit-compiler target/release/neoclr-codegen \
  --host-recipe target/http-message-surfaces/primitive9/build.json \
  --output target/configuration-environment-native
python3 scripts/test-runtime-library.py \
  --bundle target/configuration-environment-native/bundle \
  --output target/configuration-environment-tests --suite configuration \
  --mode interpreter --mode jit --mode native
cargo test -p neoclr-codegen --lib environment_snapshot_requires_the_exact_internal_call_contract
```

The isolated child environments supply known fixture values without changing the
parent process environment. Tests cover case-insensitive keys, JSON precedence,
double-underscore/colon prefix equivalence, numeric children, literal dots/single
underscores/hyphens, empty strings, embedded equals/newlines, Unicode and a combining
suffix at a prefix boundary. They also cover independent roots/maps, local-only
writes, explicit reload and all eleven .NET 10 connection-string aliases.
Existing JSON/provider tests remain, with a valid document beyond one MiB replacing
the old size-rejection expectation, and new empty-container overwrite checks.

## Native boundary

The exact zero-argument string InternalCall is selected by the existing
`--bind-environment-platform` group. Interpreter and native helpers use the shared
C process snapshot adapter. It returns an owned packed UTF-8 buffer, which is freed
after copying to runtime text; the native rooted allocation path retains GC safety.
The public managed map has independent storage. No process mutation API is added.

The standalone single-threaded `runtime/native/environment/snapshot-test.c` probe
validates real host values, empty values, embedded equals/newlines, Unicode, invalid
UTF-8 sequences, invalid output arguments and failure output preservation. It passes
with `-std=c11 -Wall -Wextra -Werror -fsanitize=undefined` using Xcode 26.2 on macOS
ARM64. The backend binding test rejects malformed parameter/return/body/flag/local
contracts before accepting the exact binding.

## Scope and attempts

Validation is local macOS ARM64; Windows source is implemented but not executed
here. No broad platform matrix, benchmark, full website build or publication is
claimed. Existing base configuration conventions and JSON compatibility gaps are
listed in the design document; this is foundational provider support, not complete
Microsoft.Extensions.Configuration API compatibility.

Initial debug-host interpreter execution and AOT selection each hit the harness's
180-second deadline without yielding test results. Final runs use optimized hosts.
Intermediate compilation caught an unsupported Int32.MaxValue spelling and iteration
over a borrowed byte view; fixed with the actual integer bound and indexed access.
The first exact-binding test had an incorrect expected symbol name; the corrected
case passes. A documentation build with stale restore assets failed; normal restore
and build succeeded. None of these attempts is recorded as passing qualification.


## Final outcome

**PASS:** 13 discovered configuration cases in each of interpreter, JIT and AOT
(39 passing executions), with the runner's final input-integrity check passing.
[Results](tests.json.gz) record mode outcomes and exact input hashes. The
[source build evidence](build-evidence.json.gz) and [native build](native-build.json.gz)
identify the new assemblies and reused bundle dependencies.
The [introductory consumer](sample.json) prints `Grace` when environment settings
override JSON. Its interpreter run uses a 100-million-instruction budget; the first
attempt with the small default budget exhausted that budget, not a provider error.

The [focused checks](checks.json) record the exact binding test, four library-layout
checks, four native API snapshot checks and the native boundary probe. Legacy
reference/source fingerprint validation passes. The native reference includes all
new types and Environment.GetEnvironmentVariables. A renderer source-link omission
for the extension container is covered by an explicit source link on its type page;
no public signature is excluded. No full website build or publication was performed.
