# Full Neo.Signals library audit — 2026-11-27

This audit compiles the complete existing Neo.Signals source set against the qualified
full extended System.Runtime. It selects ExtendedCli and preserves Runtime Contract
settings. No source subset or compiler workaround is used. The project has no dependency
on the four implementation libraries blocked by compiler admission in the earlier audit.

## Findings and correction

The original command failed with `method signature depends on an unresolved function
type parameter`. The declaration is SignalSource<T>.Emit, whose whole public signature
is T, constrained to a function. Its native boxed implementation takes object[] and
returns object; materialization generates the typed adapter. This existing semantic
contract is described in ../../design/generic-function-methods.md.

ExtendedCliWriter explicitly excludes dependent signatures, but its detailed diagnostic
queries their unresolved parameter/result views and throws InvalidOperationException.
It now rejects that unsupported profile before reading those views and names the method.
The full Raven build consequently reports NEOMETA003 and names SignalSource`1.Emit.
The saved result records exit1. This is a clarified persistence blocker, not completed
Signals support or a compiler discrepancy. No runtime semantics or format defaults change.

The focused `--dependent-function-signatures` metadata check now verifies the explicit
rejection while retaining native snapshot/reflection and materialization checks for
zero-, one- and two-parameter functions and imported constructed calls. It passes.
No execution change is made, so both-engine tests are required for the forthcoming
persistence support, not claimed by this diagnostic fix. API snapshot check passes.

## Next required mapping (proposal, not implemented)

Preserve MethodDef identity, ordinary access/implementation flags and an ordinary CLI
transport signature/body. A required extension relationship can attach the authoritative
public FunctionType expression to that MethodDef, using a scoped TypeSpec VAR/MVAR and
existing function-category constraint metadata. For boxed implementations, retain the
selected Object identity separately; never expose the boxed ABI or arity-zero placeholder
as the public method signature. Abstract declarations have no body/boxed implementation.
C# snapshots must restore IsDependent/FunctionType/InteropObjectType; Rust must restore
function_type/boxed_arguments before existing generic materialization. Closed local and
imported calls must match the materialized public signature, not the transport signature.
No bit, record layout or ABI change is assigned by this proposal.

Compared with ordinary CLI generics, a type parameter cannot supply a method's entire
parameter/result list. A required relationship preserves existing neoCLR behavior while
keeping standard physical method rows/bodies. The alternative of encoding only the boxed
ABI would erase the public contract; generating nominal delegate carriers would change
semantics. Consumers lacking the extension must reject, not reinterpret a placeholder.
Start with authored declaration/snapshot and boxed adapter roundtrips, then Raven and
both-engine execution, including malformed scope/constraint/ABI and imported-call tests.

Full class-library compilation and default-format/handoff gates remain open. Compiler
Count/Dispose/generic-call discrepancies retain their documented integration owner.
