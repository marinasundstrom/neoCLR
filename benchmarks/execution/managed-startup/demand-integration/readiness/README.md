# Main-integration assessment

This assessment records the candidate before the author selected it as the development default. For the subsequent decision, host coverage and migration, see [JIT execution](../../../../../docs/jit-execution.md).

**Initial assessment.** Make the macOS ARM64 demand-driven runtime available as an explicit development experiment. The opt-in mode can ship on main with the documented boundaries below. Sub-second startup and native throughput are separate performance milestones. The release default continues to select the existing closed-image backend.

## Architecture review

The integration started from main at `601cbde44`. During Shipping qualification, main advanced to `a047c09fa` with a RavenDoc packaging and website validation change. Its only overlap with the integration work was the Unreleased changelog. The fourteen commits through `2ee0cf8f4` changed 88 files, including historical measurement artifacts. Runtime and code-generator changes accounted for 2,238 inserted lines across 17 files. Use the existing [branch inventory](../branches.md) to trace superseded experiments. Historical graph-cut and identity-helper shortcuts are absent from the consolidated execution path.

* **Loading and verification.** Both backend policies call `linking::verified_inputs` for the supplied load set, object root, access checks, reference binding and typed verification. Closed-image execution continues into specialization, selection and projected verification. Demand execution passes the verified program to the existing VM. Reached closed bodies undergo the production instruction-effect verifier before publication.
* **Resolution and execution.** Descriptor binding uses the VM resolver and pins the producer identity and effective ABI. Conditional branch conditions, slot representation, initialization, guest faults, quotas, checked arithmetic and write barriers use VM services. The scalar subset has separate Cranelift lowering for non-faulting operations and explicit fallback guards. Differential checks cover wrapping arithmetic, branch signedness, field projection and faults at instruction/stack limits.
* **GC and publication.** Native continuations borrow the current traced frame synchronously. Native scalar registers hold only copied I4 data across instructions. The arena outlives every published entry. One owning execution thread publishes finalized code. Overlapping HTTP requests exercise that scheduler. Cross-thread code sharing would need its own publication and lifetime protocol. Argument-dependent reflection adapter implementations remain local to the call.
* **Maintainability.** The CLI shares installed module/seed selection with the closed JIT. Benchmark collection, validation experiments and allocator attribution belong behind explicit flags. Ordinary CLI launches should expose only guest output and real diagnostics. The standalone interpreter builds without experimental tier support.

## Qualification

The managed startup suite executed empty entry, Hello World, generic collections, reflection, dependency injection, HTTP hosting and a database-backed request. The runner asserts output and process status for console apps, and both response bodies for HTTP apps. Each web process used a private loopback port. The [sample runs](samples.jsonl) establish behavior; concurrent build activity makes these individual durations unsuitable for ranking policies.

The CLI fixture forces collection while a callee holds a managed reference into the caller's live graph. The subsequent load returns 42 through the native continuation. The same fixture checks clean console output for Hello World. Run `readiness/check-cli.py --help` for the required matching installation inputs. The [HTTP correctness driver](../focused.py) checks six valid and six malformed applications, diagnostic order, application-introduced constructor obligations, four overlapping cold requests, publication uniqueness and the argument-dependent adapter exclusion.

## Release boundaries

The new policy deliberately exposes full loaded reflection metadata. The CLI rejects explicit closed-image retention policies for this mode, preventing a manifest from appearing to constrain an execution that cannot enforce it. The historical diagnostic entry remains available for replaying earlier experiments. Closed-image reflection projection and its retention warnings keep their existing behavior.

The mixed path starts a managed execution with an invocation-wide fuel limit. Long-lived services need a suitable budget policy before this could become a general development default. External native imports and child-process capabilities also require explicit host integration and separate qualification. macOS ARM64 is the qualified platform. The closed JIT supports additional deployment/host configurations.

**Initial recommendation.** Integrate as opt-in on main after ordinary branch review and CI. The load/verification and GC boundaries required for this bounded policy have executable coverage. These results do not qualify a new default, a Windows implementation, shared publication across native worker threads or a sustained production service. Keep eager and lazy closed-image execution available for native throughput.

Robert subsequently selected the on-demand JIT as the macOS ARM64 development default and AOT as the deployment target. The integration candidate retains closed-image JIT as a reference. The invocation budget and platform limits above still apply. See the [current CLI policies](../../../../../docs/jit-execution.md) and [Shipping comparison](shipping.md).


## Running the Shipping tests with the installed kit

The clean macOS ARM64 kit at `a5feb46a5` ran the six-test Shipping suite from `636a959b5`. The app and its framework libraries were compiled with Raven `8740e4306`. The suite covers direct handler calls and localized forms through the in-process web host. A separate local PostgreSQL smoke test returned the same English and Swedish response bytes on both engines, including the 120 SEK quote.

| Engine | Median launch to exit | Elapsed range | Median process CPU |
| --- | ---: | ---: | ---: |
| Default JIT | 98.43 s | 72.94–102.57 s | 46.61 s |
| Interpreter | 102.15 s | 87.88–112.51 s | 48.47 s |

Each run started a fresh process in the Shipping sample directory and used the same test DLL, SDK, assets and one-billion-instruction budget. After a warm-up pair, three measured pairs alternated engine order. All eight runs passed and produced identical stdout. The elapsed measurement includes startup and test execution. Other builds ran on the machine, and the elapsed ranges overlap. The median CPU difference was 1.86 seconds in favor of the JIT. These measurements do not establish a repeatable wall-time advantage. The original six-test fixture includes the HTML parser test subsequently moved into System.Web. [Per-run measurements and fingerprints](shipping-tests.jsonl)
