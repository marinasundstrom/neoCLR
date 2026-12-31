# First-call execution resolution in a managed HTTP application

Historical experiment at `7647ad14d`. To run its original switches and fixtures, check out that revision. The [integration qualification](../demand-integration/README.md) describes the current baseline.

The first action of Main prints `STARTING`. It registers two endpoints, prints `ROUTES READY`, starts the listener, and prints its port. The driver calls `/hello/Ada` twice on loopback. The handler needs an ordinary method returning the punctuation and an identity method closed over `string`. A separate registered handler would use the same generic definition closed over `int`. The driver leaves that route unvisited. [HTTP app](Main.rvn)

## Measurements

Both serial launches used the same release executable, host and managed inputs. Seconds are elapsed wall time from process launch, followed by cumulative process CPU in parentheses. Both responses returned HTTP 200 and the complete expected body.

| Observable milestone | Control | First-call prototype |
| --- | ---: | ---: |
| First application log | 150.447 (150.21) | 150.894 (150.31) |
| Routes registered | 159.426 (159.18) | 159.881 (159.29) |
| Listener announced | 159.879 (159.64) | 160.336 (159.74) |
| First correct response | 167.265 (166.99) | 167.665 (167.06) |
| Second correct response | 167.406 (167.13) | 167.791 (167.19) |

All three descriptors were present by the first application log. No helper had resolved by listener readiness. The first request resolved and published `ClosedIdentity<string>` and then `OrdinarySuffix`, exactly once each. The second request added zero resolver and publication events. `ClosedIdentity<int>` retained its descriptor through both responses. Each publication follows one successful Cranelift body definition and finalization on the single compiler worker.

A fresh launch with two synchronized cold loopback clients also returned two correct responses with one resolution and publication per exercised helper. All four focused LazyJIT trampoline and publication tests passed.

From the listener to the first response the measured intervals were 7.386 s (control) and 7.329 s (prototype). The subsequent responses took 0.141 s and 0.126 s. With one serial pair on a shared machine, these differences do not establish a performance improvement. The first log remained about 151 seconds from launch. This experiment establishes execution order while the original preparation pipeline still runs.

An invalid local in the unvisited handler failed with `local index outside signature`. An invalid generic call in the same handler failed with `unknown function overload`. Both returned exit status 1 before the first application message or descriptor trace, with byte-identical diagnostic lines in the control and prototype. [Fingerprints, events and diagnostics](results.json)

## What is actually deferred?

The existing closed-world selector admits the load set, determines reachability and verifies the transformed execution module. It still computes the concrete signatures, IL, stack flows and GC plans. In the experimental worker, an allowlisted leaf initially has a callable ingress stub, a zero publication slot and a descriptor containing its original method-definition ID, closed arguments and admitted parameter types. It has no private native body ID or code pointer. Two generic descriptors share the one open method definition retained by the plan. The auxiliary template module retains just the eligible definitions.

The first caller enters the normal worker rendezvous. The worker passes the descriptor to neoCLR's existing function resolver, which binds the definition and substitutes the concrete method arguments. Lowering consumes the returned function. Only after lowering does the worker declare and define the private Cranelift body, check its frame, finalize it and publish the address with release ordering. The original source row identifies the template. The selected index routes the ingress request and selects its preverified ABI and GC information. Subsequent calls load the published pointer. An already queued cold request also checks the slot before attempting resolution.

This establishes first-use **execution resolution** for ordinary and closed generic calls. It does not defer original-scope admission, global reachability or the linker's initial specialization of the unvisited method. The proof of equivalence is deliberately narrow: ownerless, unconstrained leaves returning their argument or a string literal, closed over string or int, with identical admitted instructions and no locals or callee relocations. There is no serialized verification bypass. Normal imports, validators, backend admission and GC checks run in both configurations.

## Reproduction

Use macOS ARM64, a matching release code generator and native host, the managed-startup SDK, and an isolated working directory. Copy `Main.rvn` and `http.rvnproj` into `SUITE/http`, then build with `NeoClrBundleRoot=SDK rvnc neoclr --project SUITE/http/http.rvnproj --no-build-references`. Copy the supplied `http.reflection.json` alongside the resulting DLL. Build the code generator with `cargo build --release -p neoclr-codegen`.

Run `python3 measure.py --suite SUITE --sdk SDK --host HOST --binary CODEGEN --log NEW_LOG` first with `--experiment` and then without it, serially. The driver fingerprints the binary and every managed/host input. It measures application stdout and complete HTTP responses from process launch. CPU readings use process CPU at each external boundary. The warm interval includes opening a new loopback connection and the observer's sampling overhead. The opt-in sets `NEOCLR_EXPERIMENT_FIRST_CALL=OrdinarySuffix,ClosedIdentity` for LazyJIT. Add `--experiment --race` to send two synchronized cold client requests to a fresh server. Successful responses are required from both clients. This exercises the server's actual scheduling; it does not prove that two managed threads were in the resolver simultaneously.

For the negative controls, install `cbor2` in the fixture-generation environment and run `python3 invalid.py SUITE DEST`. It changes only one same-size operand in the compiled, unvisited handler for each case. Run the driver with `--invalid`, with and without `--experiment`, on both generated suites. Compare the ordered diagnostic lines and exit status. Test the existing trampoline protocol with `cargo test --release -p neoclr-codegen --lib jit::lazy::tests`.

The follow-up [verified descriptor experiment](verified-descriptors.md) moves the identity decision ahead of linking and measures closed IL ownership separately from native publication.
