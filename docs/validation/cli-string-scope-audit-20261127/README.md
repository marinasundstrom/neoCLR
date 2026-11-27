# String scope and literal identity audit — 2026-11-27

This audit isolates two observations from the native-index slice. It corrects the
previous provisional diagnosis; no runtime or compiler behavior changes here.

| Isolated body | .NET control | Interpreter | Native |
| --- | --- | --- | --- |
| ldstr, dup, ceq | 42 | 42 | 42 |
| two equal ldstr literals, ceq | 42 | 0 | 0 |
| literal-null array, zero index, ldelem.ref | NullReferenceException | loader rejects missing Object scope | loader rejects missing Object scope |

The first body declares no nominal types or Object TypeRef. Therefore String
reference equality itself does not require explicit Object scope. The failing
native-index fixture contained a compact null-array read, which was the actual
scope consumer. That loader branch currently calls Types.object_type() to choose
an element type for an untyped literal-null operand. It rejects before reaching
the runtime NullReference fault when the image has no explicit Object scope.
This is a remaining migration gap. Core identity must come from a justified scope
contract; selecting an arbitrary assembly or same-named Object is not a safe fix.

Repeated-literal identity is a separate existing platform behavior. The interpreter
creates a fresh String owner for each literal evaluation; native code explicitly
copies literals when identity is observable. The existing development record and
interning design leave automatic literal interning unselected. Preserve that semantic
during persistence migration; do not silently substitute .NET process-wide interning.
See [explicit interning history](../../development-timeline.md#2026-09-24--explicit-interning-exploration)
and [interning design](../../experiments/string-interning/README.md).

## Reproduction and scope

Run metadata tests with `--string-scope-audit OUTPUT` to generate three independent
extended CLI images and execute .NET controls. Then run `run-audit.py` from any working
directory; it uses the fixtures under target/cli-string-scope-audit-20261127 and saves
fresh engine reports there. The committed JSON files capture this audit's actual
exit codes and diagnostic output. Prerequisites are the existing full extended core,
seed, runtime/codegen binaries and native host at the paths shown in the script.

Both engines use the same metadata loader; two matching rejections are not independent
loader evidence. No new Raven source qualification is claimed. No format default,
Runtime Contract, public API or compiler-source change. Full-library/default-format
qualification and final integration handoff remain open.

Follow-up: the [literal-null array slice](../cli-null-reference-arrays-20261127/README.md)
fixes the compact-load scope failure using internal null transport, without choosing
an Object identity. The observations above remain historical audit evidence.
