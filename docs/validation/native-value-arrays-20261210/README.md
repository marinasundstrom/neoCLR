# Native initialized value arrays — 2026-12-10

This prerequisite is qualified independently of the Neo.Web API changes. The
pre-change backend rejected `Array<Optional<int>>.Create(1)` from the unchanged
source-core bundle. The fixed backend compiles and executes the same consumer;
it returns 1 (the array length), as expected. See [before](before.json),
[successful code generation](after-codegen.json), [native execution](execution.json)
and [build inputs](build.json.gz). `ArrayBaseline.rvn` is the complete source.

## Contract and scope

The .NET/CLR baseline is ordinary newarr allocation with default-initialized
value elements, without calling element constructors. This implements that
existing neoCLR contract for nominal value records whose managed default has an
all-zero native representation. It uses the existing record-array layout and
marks every element initialized before publication. Reservation retains checked
uninitialized slots; reads, writes, bounds, snapshots and tracing use existing
paths. The rooted allocator is admitted under its exact private provider ABI.

Records containing graphemes, erased values or raw structural unions remain
rejected when their default cannot be represented this way. Direct structural
union/tuple default arrays and element borrows are not added. These are native
coverage gaps, not changes to managed default semantics. No public API, Runtime
Contract option, compiler source or metadata encoding changes.

## Focused evidence

- Four [codegen tests](codegen-tests.log) pass: initialized values, reserved
  values, nested-reference survival through repeated GC, bounds, snapshot
  independence, element-borrow rejection and nonzero/undefined-default rejection.
  Native executions use undefined-behavior/bounds sanitizers and compare with
  interpreter outcomes.
- The [allocation kernel test](kernel-tests.log) passes in arena and GC modes,
  including invalid lengths/lane counts, publication on success, zeroed payloads,
  initialization markers and reference tracing.
- [Dirty and reused storage](initialization.json) passes in both modes with
  sanitizers, including zero-length and multilane initialized arrays.
- [Optimized backend build](release-build.log) succeeds. The source consumer uses
  stable Raven main `544e0ed8a0f142596aad375d36778e46787817e0`; its unchanged core hash
  is recorded in before.json. The archived build records source/compiler/backend
  inputs. No bootstrap compiler dependencies are introduced.

Commands:

```sh
cargo test --locked -p neoclr-codegen --test console native_record_arrays -- --test-threads=1
cargo test --locked -p neoclr-codegen --test native_gc reserved_record_array_kernel -- --test-threads=1
cargo build --locked --release -p neoclr-codegen --bin neoclr-codegen
```

This closes the reproduced array-lowering prerequisite. Full Neo.Web integration
is validated separately in the Web API slice; this report does not claim it passes.

## Inline union fields, 2026-12-20

During Preview 20 preparation, the packaged JSON object mapping sample
passed on the interpreter but failed JIT admission at NewArray for a
Promise result slot. Its nominal Result carries a structural error union.
The managed default for a union is null. Native inline value unions use
one-based tags, leaving zero for no active payload. All payload lanes,
including the separately traced references, are zero in that state.

Allow that layout when checking the default of a containing record.
The admission test exercises a string-bearing record alternative and
an integer alternative. The JSON sample then passed on macOS ARM64
using the extracted SDK, runtime and JIT host with the rebuilt compiler.
Other previously excluded representations and direct structural
array creation remain outside this change. No new metadata is needed.
