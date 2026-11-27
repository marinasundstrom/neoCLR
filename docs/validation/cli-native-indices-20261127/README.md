# Native-sized array indices — 2026-11-27

Metadata authoring and loading now preserve native integer indices for typed and
compact element loads/stores and ldelema. Shared verification/interpreter support
already existed. Native profile admission now matches it. The native backend checks
all index bits against the array length before narrowing for its existing layout
and store helpers. No runtime instruction or metadata extension is introduced.

Primary reference: [ldelem](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldelem?view=net-10.0).
The existing array length limit remains Int32; native-sized allocation lengths are
not implemented by this change. High-bit qualification is 64-bit, native on macOS ARM64.

## Validation

- C# fixtures: Int32Typed, Int32Compact, StringTyped and StringCompact. Each .NET
  control returns 42 and snapshots exactly. Successful scalar address reads are
  also included. Each read/write tests 4294967296, -1 and null; scalar addresses
  cover these faults too. Corresponding checks pass in both neoCLR engines.
- Large-index tests use a length-one array: accidentally truncating 4294967296 to
  zero would succeed, so these are direct guards against truncation regressions.
- Compact string stores through literal-null arrays originally failed loader
  adaptation to Object. The loader now retains the stored reference category,
  allowing the required NullReference fault. Typed and compact tests cover this.
- Seven interpreter and six native compact-array regression tests pass. API
  reference fingerprints pass. No website build.
- Direct Raven Consumer.rvn rejects native-sized vector indexing with NEOMETA001.
  Provider.rvn compiles and returns a native-sized index and value; an authored
  caller invokes both and uses that index for array store/load. Both engines exit
  42. This qualifies the runtime/compiler boundary, not direct source indexing.

The String fixture retains one stored reference rather than relying on repeated
literal identity. It declares Object scope through ordinary class ancestry. During
exploration, separate repeated string literals compared differently from .NET, and
a standalone String-only equality body without Object scope was rejected. These
are assistant-observed adjacent gaps requiring isolated follow-up, not resolved by
this index slice. Literal-null store adaptation above is resolved and covered.

## Reproduction

C# commands: --extended-native-indices OUTPUT; --native-index-raven PROVIDER.dll
OUTPUT.dll. Rust: cargo test --test cli_nominal_extended native_array_indices;
cargo test -p neoclr-codegen --test linking native_array_indices; and compact_
filters for both suites. Use CARGO_INCREMENTAL=0 and Xcode SDK. The test fixtures
encode high values for a 64-bit host; the interpreter contract test is gated accordingly.

Compile saved Provider.rvnproj using rvnc.dll neoclr --project. Build the harness
with the metadata command. Run with provider and full core at
`target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll` as modules,
the latter as object-root, and `target/cli-full-core-qualification-20261126/Seed.neoil`
as system. Use interpreter --show-result, or jit with target/debug/neoclr-codegen
and `target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib`.

Compiler source, Runtime Contracts, Raven semantics and format defaults are unchanged.
Array covariance, dynamic incompatible-store checks, native-sized allocation lengths,
compiler gaps and full-library/default-format/handoff qualification remain open.

Correction from [isolated audit](../cli-string-scope-audit-20261127/README.md):
String equality itself does not require Object scope. The compact literal-null
array read caused that rejection. Fresh literal identity is existing documented
behavior; automatic literal interning remains unselected.
