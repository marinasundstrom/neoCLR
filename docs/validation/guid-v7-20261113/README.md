# UUIDv7 qualification — 2026-11-13

Author follow-up to [the GUID foundation](../guid-20261113/README.md): add UUIDv7
and commit. [The API contract](../../../api-docs/guid.md#uuidv7-generation) compares
.NET CreateVersion7 and RFC 9562 and records the Instant adaptation. Raven compiler
emission and temporary bridge representation are unchanged. Native
validation exposed a missing SystemClock JIT/AOT binding, now added below.

## Implementation and reproduction

CreateVersion7() reads SystemClock.Now. The Instant overload rejects negative ticks
and unsigned-48-bit millisecond overflow before calling NewGuid. It replaces the
first 48 bits and version, retaining 74 OS-random bits and the RFC variant. No shared
counter/state, timestamp clamping or UUID-specific ABI exists.

```sh
dotnet target/http-message-surfaces/inputs9/bundle/sdk/tools/rvnc/rvnc.dll \
  neoclr --project runtime/System.Runtime/src/System.Runtime/System.Runtime.rvnproj \
  > /tmp/guid-v7-build.log 2>&1
python3 docs/validation/guid-20261113/compose-inputs.py \
  --base-bundle target/http-message-surfaces/inputs9/bundle \
  --output target/guid-v7-fresh-bundle --build-log /tmp/guid-v7-build.log
cargo build --release -p neoclr-codegen
python3 scripts/prepare-jit-bundle.py --bundle target/guid-v7-fresh-bundle \
  --runtime target/guid-v7-fresh-bundle/bin/neoclr \
  --jit-compiler target/release/neoclr-codegen \
  --host-recipe target/http-message-surfaces/primitive9/build.json \
  --output target/guid-v7-fresh-native
python3 scripts/test-runtime-library.py --bundle target/guid-v7-fresh-native/bundle \
  --output target/guid-v7-fresh-tests --suite guid \
  --mode interpreter --mode jit --mode native
```

## Coverage

The compiled GuidTests consumer retains the five UUIDv4/general-value cases and
adds four UUIDv7 cases:

- RFC timestamp 1645557742000 milliseconds maps to `017f22e2-79b0`; 16 generated
  values check all six timestamp bytes, version 7, variant 10, text and mixed-endian
  byte roundtrips. Random uniqueness is not tested probabilistically.
- Epoch, final sub-millisecond tick, next millisecond, maximum 48-bit millisecond
  and its final fractional tick decode correctly. All-one timestamp bits survive.
- Different milliseconds order correctly, including the timestamp's unsigned high
  bit. Supplying earlier time after later time is not clamped by hidden state.
- Parameterless generation lies between surrounding system-clock samples and has
  the correct version/variant. This live-clock test assumes no wall-clock adjustment
  during its short sample interval; it does not establish monotonicity.

Seven separate terminal guards per mode cover the existing invalid byte lengths
and format, plus -1 tick, the first oversized millisecond, and Int64 min/max instants.
The negative sub-millisecond case specifically prevents truncation toward zero
from admitting pre-epoch input. Upper bounds prevent silent timestamp wrapping.

## Evidence and limits

Final result: **PASS**. Nine discovered cases pass in each of interpreter, JIT and
AOT (27 successful test executions). Seven terminal guards per mode produce all
21 expected failures, and final input-integrity checks pass. The focused binding
contract test, plain/UBSan clock probes, four native snapshot tests and legacy
reference fingerprint check pass. The rendered CreateVersion7 member contains
both overloads, and the refreshed snapshot removes no existing pages.

`tests.json.gz` contains test outcomes, all guards and source/compiler/host hashes.
`build-evidence.json.gz` and `build.log.gz` identify the new System.Runtime, with
other libraries and the interpreter reused from the qualified bundle. The
code generator and native helper are rebuilt; `jit-preparation.json.gz` fingerprints
the host recipe, source inputs and resulting binaries. `api-checks.json` records
the matching native reference rendering, both overloads and snapshot checks.
The original GUID qualification remains historical evidence, not overwritten.

Validation is local macOS ARM64 in interpreter, JIT and AOT. The new adapter has not been execution-tested on Windows. No performance
benchmark, provider-failure injection or clock-rollback simulation is claimed. The explicit-timestamp test establishes stateless handling of decreasing
timestamps. Random-source failure behavior reuses NewGuid's terminal contract.
The documented equality-operator renderer collision remains covered by the manual
type reference. No full website build or publication is performed.

## Native clock binding

The first native consumer build rejected the existing UnixTimeTicks InternalCall;
interpreter support alone had not established native SystemClock coverage. The
`--bind-time-zone-rules` temporal binding group now validates its exact free
`() -> Int64` InternalCall contract and selects `clock-unix-ticks-v1`. The native
symbol is `int32_t neoclr_clock_unix_ticks_v1(int64_t *output)`: status 0 writes a
signed count of 100-nanosecond Unix ticks; status 3 leaves output untouched and
propagates a runtime fault. No managed allocations, roots, retained pointers or
thread attachment are needed. `timespec_get(TIME_UTC)` supplies wall time; checked
conversion floors fractional nanoseconds to ticks and rejects invalid nanoseconds
or Int64 overflow. This matches the existing interpreter's signed tick semantics.
The adapter is runtime-owned because it implements an existing clock service; a
standalone FFI library would add deployment/ABI machinery for no separate service.

The native builder selects `runtime/native/time/clock.c` when this binding is used;
JIT bundle preparation includes it in the helper, and native build kits carry its
source. Matching updated codegen/helper binaries are required. No new Raven Runtime
Contract setting, CLI encoding, metadata type or compiler semantic rule is added.
The existing temporal flag grouping is retained; future native backend replacement
must preserve signed Instant ticks and terminal failure semantics.

A focused binding test checks exact acceptance and malformed signature/body/flag
rejection. The C contract probe covers epoch, fractional and negative ticks, both
Int64 limits, invalid nanoseconds, failure output preservation, null outputs and a
live clock read. It passes normally and with UBSan on the selected Xcode 26.2 SDK.
The first default-SDK link failed on the host's newer SDK format; the explicit SDK
resolved it. ASan stalled during sanitizer initialization before main (confirmed by
sampling) and was stopped; no ASan pass is claimed. The initially misdirected Rust
binary test filter ran zero tests; the corrected library test runs the actual case.

Focused native checks:

```sh
cargo test -p neoclr-codegen --lib time_zone_rules_require_exact_internal_call_contracts
/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/clang \
  -isysroot /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX26.2.sdk \
  -std=c11 -Wall -Wextra -Werror -fsanitize=undefined \
  runtime/native/time/clock-test.c -o /tmp/neoclr-clock-test
/tmp/neoclr-clock-test
```
