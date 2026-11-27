# Imported enum arrays — 2026-11-27

Standard newarr, typed ldelem and typed stelem metadata already retained imported enum
TypeRefs. Interpreter tests passed, but native newarr rejected enum elements. Native
admission now includes Int32 enums; allocation uses the existing initialized,
pointer-free scalar service. Signatures, element types and Array<T> backing identity
remain nominal. Primitive store handling avoids treating numeric bits as references.
No metadata encoding or guest semantics change, and no new native ABI service.

## Checks

- C# authors Choice in one assembly and an importing consumer. Main creates a two
  element array, checks the default zero, stores undefined -1 and reads it back.
  The exact read/write snapshot and stock .NET execution pass with result 42.
- Separate Null and Bounds entries check null and empty array reads. .NET reports
  NullReferenceException/IndexOutOfRangeException; neoCLR reports matching terminal
  fault categories. No catchable exceptions are introduced.
- Focused interpreter and native tests run Main and both failures. Native entry
  selection compiles each independently. The existing native array-instruction
  regression also passes. Native GC stress/experimental concurrent-store modes
  are not newly qualified by these checks; primitive allocation/store routing
  reuses their existing implementation.
- Raven uses the full extended core's Array<StringComparison>.Create, checks zero,
  writes -1 and 42, and reads them back. Both engines return 42.

## Reproduction

Generate fixtures with the metadata test executable's --extended-imported-enum-arrays
argument and an output directory. Run cargo test --test cli_nominal_extended
imported_enum_arrays and cargo test -p neoclr-codegen --test linking imported_enum_arrays.
Rust builds use CARGO_INCREMENTAL=0 and the repository Xcode SDK.

Compile the saved Consumer.rvnproj using rvnc.dll neoclr --project. Run the resulting
RavenImportedEnumArrays.dll with target/cli-method-bounds-20261121/full-core/bin/neoclr/System.Runtime.dll
as --module and --object-root, and target/cli-full-core-qualification-20261126/Seed.neoil
as --system. Interpreter: --execution interpreter --show-result. Native: --execution
jit --jit-compiler target/debug/neoclr-codegen --jit-host
target/structural-value-20261114/staging-final/bundle/bin/neoclr-jit-host.dylib.

No compiler-source, Runtime Contract or format-default changes. API manual scope and
website status are updated; API fingerprints checked without a website build.
The preceding 216-test nominal suite remains applicable to unchanged implementation.
Enum array equivalence/covariance, managed element addresses, wider underlying types
and other generic array members remain outside this qualification. Full-library
compiler blockers, init-only emitter propagation, default-format cleanup and handoff
remain open.
