# Native dynamic-invocation result boxing — 2026-12-10

After generic boxing was corrected, the native Web framework tests passed but the
reference app's synchronous union endpoint still returned HTTP 500. Dynamic
function invocation generates its result box after ordinary selection; its value
owner's interface views and methods had already been discarded.

Specialization and selection now account for owned value results of selected
function bindings when the invoking service is reachable. This retains closed
interface implementations for generated boxes. A metadata-only invocation check,
an unreachable invoker, or an invoker without a bound function does not add result
views. The existing invocation adapter still validates supported signatures and
rejects borrowed values; this change adds no invocation coercion or new API.

The native backend owns this correction. Standard boxed interface semantics match
.NET and the interpreter; Raven stable-main source, Runtime Contract configuration,
metadata persistence and private box layout are unchanged. No new temporary CLI
encoding or native replacement is needed. The cost is accounting for possible
invocation result boxes during reachability, rather than only explicit box opcodes.

The independent `native_dynamic_value_result_retains_interface_tests_and_dispatch`
fixture binds a function returning a generic value record, dynamically invokes it,
and checks a positive interface type test, checked cast, payload dispatch and an
unrelated interface rejection. The native host returns 0 before the correction,
versus the interpreter's 42; both cases return 42 afterward. It runs with native
GC, root cleanup checks and undefined-behavior/bounds sanitizers.

`dynamic_result_views_require_a_reachable_invoker` covers negative retention cases.
The selection controls also verify that unboxed values remain metadata-only;
the prior generic-boxing executable regression is rerun separately. Final Neo.Web
sample HTTP qualification is recorded in the later Web slice, not inferred here.

Validation: the new executable fixture and generic-boxing control pass; selection
passes 9 tests with 1 pre-existing ignored test. No broader suite is claimed.
