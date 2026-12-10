# Native generic value boxing — 2026-12-10

The Neo.Web native consumer exposed lost interface identity when a generic helper
boxes a value through `box T`. The linker previously retained interface relationships
only for nominal boxing operands visible before specialization. A type parameter
has no nominal owner at that stage, so the relationship was removed before its
closed value type became known.

Preserve verified conformance while specializing, then use the existing final
reachability pass to remove value interface views without reachable box sites.
This restores the same boxed value/interface semantics as the interpreter and
.NET. There is no new source contract, Runtime Contract option, persistence format
or ABI. The backend owns the correction; stable Raven-main source is unchanged.
The private specialization inventory may retain more intermediate relationships;
final unboxed values still do not become interface dispatch targets.

The independent `native_generic_value_boxing_retains_interface_tests_and_dispatch`
fixture uses a generic value record and a generic erasure helper without Neo.Web.
It checks a positive interface type test, checked cast and borrowed-payload dispatch,
and rejects an unrelated interface. The native GC host checks root cleanup and
runs with undefined-behavior/bounds sanitizers, compared with interpreter outcomes.

Validation: the fixture fails before the correction (native returns 0 while the
interpreter returns 42), then passes both modes after it. Existing generic reference
boxing and direct unboxed-value interface-contract integration controls also pass.
The initial selection-unit run was blocked by an existing stale `Ty::MixedUnion`
constructor in `gc_layout.rs:305`; that failed attempt is not counted as passed. The test-only
fixture was subsequently corrected: selection now passes 8 tests (1 pre-existing
ignored test), and GC layout passes all 12 tests. See `selection.log` and
`gc-layout.log`; `unit-build-blocker.log` preserves the initial failure.
