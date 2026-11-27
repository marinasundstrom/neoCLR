# Full-core array API consumer — 2026-11-27

This qualification executes the existing generic Array implementation from the full
extended System.Runtime assembly. The direct Raven consumer covers initialized
`Array<int>.Create`, `Empty`, two writes, `ForEach` with a bound instance callback,
empty-array callback iteration, and `GetIterator`/`MoveNext`/`Current`/`Dispose`.
Callback accumulation and iterator accumulation must agree at 42; nonzero initial
elements or an unexpected empty-array length return failure values.

Both engines return 42. No compiler source change, opcode rewriting, substitute
library implementation or metadata-authored caller is involved. This extends the
previous direct instruction tests with execution of the actual class-library loops,
callback invocation and interface-based iterator contract.

The comparison remains ordinary .NET initialized managed arrays and iteration.
neoCLR's generic Array<T> view and its existing instance ForEach method are retained;
this slice does not redesign that API to match .NET's non-generic Array helper.
No new persistence mapping, public API or runtime behavior is introduced.

## Reproduction

Run `python3 docs/validation/cli-array-api-20261127/run.py` from the repository root.
It compiles the committed sample and executes both engines, recording commands,
exit codes and SHA-256 hashes under target/cli-array-api-20261127. The project and
runner use local SDK/core/seed/JIT paths from this checkout; adjust them elsewhere.
The saved results and hashes identify the tested artifacts, not a new rebuild of
the full core. Retained compile/interpreter/JIT logs supplement the exit-code record.

This is focused full-core consumer evidence, not a complete library suite. Known
implementation-library compiler admission failures, remaining persistence combinations,
format-default cleanup and final integration handoff are still open. No Rust build
was needed, so this qualification did not recreate the cleaned Rust caches.
