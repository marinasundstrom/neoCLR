# Fluent endpoint metadata, 2026-12-20

Like ASP.NET Core minimal APIs, Neo.Web describes a mapped handler through
a builder. Registration and metadata changes can fail. Raven keeps one
Result across the chain so the caller can inspect or propagate the first
error. Earlier successful changes stay visible. The [example](../../../samples/web)
requires recompilation after removing the forwarding API.

## Inputs and checks

- Raven main `afe025c10` and port `b79e22856` include the portable emitter
  change. Main passed 28 CarrierConditionalAccessTests and
  PortablePatternBodyTests. The bootstrap check used the same patch on
  `3a9794f7f` in isolation from ongoing compiler work.
- Built Neo.Web with stable Raven `6e3b6fd28` over the existing native
  platform libraries, then compiled consumers with the updated emitter.
  The two [descriptor tests](../../../extensions/Neo.Web/test/Neo.Web.Tests/EndpointDescriptorTests.rvn)
  ran in a focused NeoClr.Testing executable with their existing helpers.
  They check snapshot independence, duplicate names and routes, skipped
  argument side effects, earlier writes and typed 200/404 descriptors.
- The [sample](../../../samples/web/src/WebDemo/Main.rvn) uses
  `--list-endpoints` to check the version 2 route and ReadItemV2 name
  without opening a listener. This check does not exercise live HTTP.
- The native API snapshot retains the four instance metadata methods on
  EndpointBuilder. The removed forwarding type is absent.

## Results on macOS ARM64

Both tests passed on the interpreter and JIT for both compiler tracks.
The focused project retained custom attributes for its test module
and MetadataArguments, mirroring the full suite's module retention.
The JIT needs this metadata to read parameter attributes. The sample
used its checked-in retention specification. All 22 lines of its endpoint
listing matched across engines. DAM2001 and DAM2004 analysis warnings
remain for dynamic dispatch and reflection in the dependency graph.

The bootstrap compiler stages some field initializers before the base
call. Four filtered base-initializer tests passed. The native backend
accepts balanced pairs for selected literals or a parameterless
construction followed by a local store. Reentry and access to the
uninitialized receiver remain rejected. The JIT checks also include
the coordinated source token lookup change.

## Reflection lookup

Profiling the original WebDemo JIT run found repeated scans of both the
compiled inventory and the source catalogue in native_token. The revised
lookup scans the source catalogue and decodes matching names. It compares
semantic arguments, since tuple labels are descriptive. All 23 tests
filtered by reflection_metadata passed, including out-of-order rows and
named versus unnamed tuple arguments. On this machine the original
WebDemo JIT process consumed over 450 CPU seconds before finishing.
The revised run used 243 seconds of user CPU and 7 seconds of system CPU
including the harness. These are diagnostic observations under concurrent
load. They do not establish a general startup guarantee.
