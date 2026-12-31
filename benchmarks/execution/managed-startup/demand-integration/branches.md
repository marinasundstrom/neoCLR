# Branch inventory at consolidation

Base main was `601cbde44150ab49a86ef657b8daaef33ccf60af`. The following inventory covers every local or remote experimental tip at the start of qualification. Successive HTTP branches share ancestry. Each commit is listed once, with its containing tips recoverable from Git.

| Branch | Tip | Disposition |
|---|---|---|
| `codex/pass-local-negative-conformance` | `c13420afc259bdfcca96f0893cb52403032d21ae` | Inconclusive end-to-end benefit. Preserve the independent implementation and capacity experiments. |
| `codex/receiver-candidate-filter` | `4b3ee5d4812177b963704fadbdf846354e36e108` | Separate conservative nominal filtering experiment. Preserve its unique implementation. |
| `experiment/borrowed-source-normalization` | `335d3d96ad0dc42d780adb72b47767512ebdbdbe` | Integrated for demand qualification. Borrow normalized rows only where equivalent and preserve validation order. |
| `experiment/demand-async-entry` | `08ddca8e463efe0a8f08ed8a5a2d7b89710fe69f` | Integrated. The real async bridge and application methods execute via native continuations over traced managed frames. |
| `experiment/framework-validation-facts` | `e86951a241a2da11fc96a61af2799aaea92367d4` | Negative artifact experiment. The integration verifies every load. Retain the constructor fixture, ordered report and measurement harness. |
| `experiment/http-first-call-resolution` | `7647ad14db67f9e231e2db87cf389860a65a4b6b` | Superseded execution path. Its once-per-identity contract and negative controls carry forward. |
| `experiment/http-forwarding-frontier` | `67160526341e52bc71bc6d5c09ddc3950a8c4d2d` | Superseded graph-cut diagnostic. Keep conditional generic forwarding and malformed-input fixtures. |
| `experiment/http-verified-descriptors` | `96e3e2ca16155860ae82b26fba1a86a1818b3c6e` | Superseded identity-leaf shortcut. Keep verification and publication evidence. |
| `experiment/jit-callable-admission` | `1f2335949bafa9e9deb8d21cad2b36a9eeafe4eb` | Superseded template cross-product and preallocated slots. Keep stable callee identity, ABI validation and deferred closed-body obligations. |
| `experiment/reference-declaring-identity` | `c9b9be9c6dfa78f8229aa8ac0992c5486fc4cb40` | Integrated for demand qualification. Resolve the declaring identity through authoritative candidate selection, with fallback for observable body errors. |
| `experiment/refinement-types` | `72b709f66893eb0aa0a79b20218957dac9e6bbc3` | Independent language/runtime experiment. Preserve the active branch. |

Each tip is retained under the tag `archive/demand-jit-20261231/<original-branch-name>`. The eight successive JIT experiment branches are ancestors of the integration commit. The refinement and both independent conformance branches retain their own heads.

## Commits outside main

| Commit | Subject |
|---|---|
| `9614fe37b7d47fdad90e72ed5bb8e31ccd5350ab` | Prototype bounded negative conformance caching during specialization |
| `c13420afc259bdfcca96f0893cb52403032d21ae` | Prepare conformance identities at receiver and contract boundaries |
| `4b3ee5d4812177b963704fadbdf846354e36e108` | Filter impossible nominal receiver candidates before specialization checks |
| `7647ad14db67f9e231e2db87cf389860a65a4b6b` | Prototype first-call resolution for ordinary and closed generic HTTP helpers |
| `96e3e2ca16155860ae82b26fba1a86a1818b3c6e` | Prototype verified identity call descriptors before specialization |
| `67160526341e52bc71bc6d5c09ddc3950a8c4d2d` | Probe the closed-world boundary for conditional generic forwarding calls |
| `da739e7ab814cb26b47e8d5cadb70975030a5d9e` | Separate experimental LazyJIT callable admission from closed body publication |
| `553befbdc64ad07a040e072fb2b7c9e9bb6feccf` | Profile the HTTP admission pipeline and first-use worker at matched milestones |
| `1f2335949bafa9e9deb8d21cad2b36a9eeafe4eb` | Audit entry verification against declarations and guard relocated call identities |
| `b11d92f7cf156ec7b5aa48957283a1d8e7c4954d` | Execute the verified async HTTP entry on demand with a traced-frame JIT tier |
| `08ddca8e463efe0a8f08ed8a5a2d7b89710fe69f` | Profile validation before async entry and qualify one framework call boundary |
| `e86951a241a2da11fc96a61af2799aaea92367d4` | Qualify framework-local typed validation reuse across HTTP application edits |
| `335d3d96ad0dc42d780adb72b47767512ebdbdbe` | Profile original-source normalization and audit borrowed method rows |
| `c9b9be9c6dfa78f8229aa8ac0992c5486fc4cb40` | Qualify declaring-identity resolution for source reference validation |
| `59eda6580c58ae81c378430ebdad8455185aeabf` | Exercise imported percentage bounds and narrowing on both native engines |
| `92032124080fd83ababeb776bd2ab98764366478` | Check experimental Int32 range contracts during reflective invocation |
| `55ef2a02e42a0ad6529a01dcdf3cfe3e5ae8da04` | Validate refined Int32 property writes on both native engines |
| `edecb9be54c52f41bfcd53753b9c870b2da57d20` | Validate refined Int32 field writes on the interpreter and JIT |
| `0fe1fa18af18c8242ec3168a944c8a158a41813f` | Call compiler-emitted validators at reflection boundaries |
| `3dc8bc35aa19f5b727eb90a546443562c95a2cf0` | Track ongoing experiments in the README and documentation |
| `6b890ad00da09de31862d146c95779440d0180e1` | Record type-theory and target design for integer refinements |
| `72b709f66893eb0aa0a79b20218957dac9e6bbc3` | Link the paired refinement experiments under experiment/refinement-types |

## Earlier work already represented on main

| Area | How it applies to the integration |
|---|---|
| Specialization and graph construction | Receiver waves, reachable host roots, source identity indexing, method-instance indexing and ordered receiver lists are independently useful for AOT and the production control. The mixed tier avoids whole-image closure. |
| Dispatch | Production retains pass-local implementation lookup. Iterator and shared interface membership reduce discovery CPU, with inconclusive whole-link results. The demand tier resolves reached dispatches through the source host. |
| Assignability | Per-pair callbacks proved the matrix unnecessary on exercised paths. The compact catalogue superseded whole-module ownership, and receiver-local closures reduced its construction cost. Keep those frozen matrix equivalence tests independently reproducible. |
| Signatures and validation | Production borrowed traversal for access, references, linked signatures and dynamic-access analysis applies across execution policies. Stack-effect and argument-flow projections reduced allocations but lacked a consistent startup win. Keep their experimental patches separate. |
| Framework reuse | Preserve the earlier native-metadata artifact and scalar-proof measurements. Source-row borrowing removes work within a launch and requires no persistent artifact. |

The [optimization history](../../../../docs/validation/shipping-warm-requests-20261229/runtime-optimization-history.md) links individual measurements, test workloads and qualification decisions. Main history contains the following evidence and implementation commits.

- `5b631b264` Discover dispatch receivers once per reachability wave
- `bc2711e37` Reuse selected methods when adding reachable host roots
- `e67fefd1b` Index specialized source identities during report restoration
- `e82bcb114` Index specialized method instances by source method
- `7f9f6f693` Reuse ordered dispatch receivers within specialization waves
- `4b72d46dff` Profile shipping startup memory and conformance costs and trace runtime optimizations
- `cd48ebb259` Record shipping startup results for bounded negative conformance caching
- `99325035a7` Measure prepared receiver identities across eager and lazy shipping startup
- `fbe5fa3ca5` Record local shipping results for conservative receiver filtering
- `adcbae1056` Profile shipping conformance checks by target kind
- `4cc11e720f` Audit Iterator receiver filtering on the local shipping link
- `7e6bdf37a8` Measure shared collection-interface membership on the shipping link
- `39ccfff9bf` Profile shipping linker phases against repeated local controls
- `e71ac285b5` Profile fixed-point dispatch searches on the shipping link
- `c5e569b353` Measure pass-local reuse of dispatch implementation rows
- `6ed4469911` Qualify dispatch implementation reuse on local eager and lazy shipping launches
- `d4194e1517` Benchmark matched application startup on CoreCLR and both neoCLR JITs
- `f5ae0120ef` Measure cross-application reuse of native framework validation
- `ebea1224d5` Profile original-scope linking and verification before managed entry
- `fcceea1061` Qualify read-only function traversal in access and reference validation
- `dad2445bb7` Inspect linked function signatures without materializing a copy
- `2b88a3ebb6` Borrow type arguments during dynamic-access retention analysis
- `eed6949f0b` Profile whole-preparation allocation sites and repeated method resolution
- `576d4673a4` Correct GiB conversion in the resolver profile history
- `11f49cd336` Measure signature-only resolution for verifier stack effects
- `15af2796b9` Qualify borrowed effective signatures for verifier argument flow
- `081705eef8` Reconcile Shipping input graphs and consolidate resolver findings
- `41db545be5` Record matched Shipping startup CPU and elapsed milestones
- `7422f0c159` Profile Shipping reflection and boxing preparation against first use
- `20f6de2ed6` Trace Shipping assignability operands and outcomes through the first quote
- `acdc44e2a3` Measure on-demand assignability on frozen Shipping LazyJIT launches
- `b9374e8d86` Qualify compact relationship catalogue ownership on frozen Shipping
- `1a0547fce7` Profile compact catalogue construction and exercised Shipping edges
- `77eec9ae76` Qualify receiver-local substituted interface views for compact catalogue construction
- `9a256c1e81` Profile production LazyJIT through first application output and verified HTTP responses
