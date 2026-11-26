# Selected-core verification — 2026-11-26

The native verification projection formerly used `LoadedProgram::new`, implicitly
loading bundled System after closed-world selection had already retained the supplied
core. The production CancellationTokenSource probe consequently collided on
`System.Optional.None`: one declaration came from selected source core and another
from bundled System. This was not a structural identity or generic specialization
collision.

Verify the selected projection with an explicit empty System seed instead. The
System-module analysis path remains unchanged. Original load-set verification still
checks actual dependencies before selection; the second typed verification pass and
its interface/Object and byte-memory projections remain in place. No definitions are
renamed or discarded to hide a collision, and genuine duplicate declarations still
fail validation. The persistence format, Raven semantics, compiler and Runtime
Contract are unchanged. This fixes native verification context, not a new CLI extension.

A focused regression supplies its own core containing a value named
`System.Optional.None`, verifies the original load set and compiles/executes it to 42.
The existing explicit-core test and interface identity/null/invalid-cast regression
also pass. The unchanged Raven full-core sample
`samples/metadata-forwarding/imported-constructors/FullCore.rvn` allocates CancellationTokenSource, calls Cancel and now returns 42 in both engines.
Artifact paths and execution results are recorded alongside this document.

Full dependent-library compilation, remaining imported-dispatch qualification and
default-format selection remain open. Raven Count/Dispose discrepancies retain their
agreed integration ownership. No public API or website capability is added.

## Focused checks

```sh
cargo test -p neoclr-codegen --test linking selected_core_verification_does_not_reload_bundled_definitions
cargo test -p neoclr-codegen --test linking explicit_runtime_object_context_preserves_validation_and_standalone_values
cargo test -p neoclr-codegen --test console interface_views_preserve_identity_nulls_and_invalid_cast_faults
```

Use the repository SDK environment. The Raven artifact is reused from the imported
constructor slice: no source or compiler changes require re-emission for this backend fix.

The first interpreter rerun exceeded a 120-second process limit during concurrent
validation; it was terminated by the harness and rerun with a 600-second limit; the rerun completed successfully with Int32(42).
