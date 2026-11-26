# Full source-core load and execution — 2026-11-26

After the pointer-equality slice, the entire emitted System.Runtime image loads and
passes typed-stack/control-flow verification with an empty reserved System seed and
the emitted System.Object selected explicitly. The first native-IL smoke reports
2970 library IL functions. The final Raven consumer adds its own function, allocates
an initialized int array and calls the imported System.Math.Max namespace function.

The repeatable script builds the production project's complete source glob in an
isolated output directory with ExtendedCli selected. It then compiles the checked-in
Raven sample against that exact output, verifies the load set and executes the sample
in both engines, requiring exit code 42. Evidence records exact tools (including the
existing JIT helper library), source inputs, commands and artifact hashes. No compiler
or runtime semantics change in this qualification slice. No API changes/website build.

Run [the harness](../../../scripts/verify-extended-core.py) as described by
[the sample](../../../samples/metadata-forwarding/full-core/README.md). The successful
run uses target/cli-full-core-qualification-20261126. Logs and evidence are copied here;
the larger generated core and documentation output remain in target.

Boundaries: this proves full-core emission/import/load/typed-stack verification and
the array/imported-function consumer in interpreter and native execution. It does not
prove every API's runtime behavior, every dependent library, or compiler default-format
readiness. The format remains explicit pending the remaining migration gates.

Next evidence: an isolated System.Data build against the extended core stops at
"type constraints are not materialized for this snapshot". The exception originates
in NeoCLR.Metadata.Experimental/Introspection/TypeViews.cs GetTypeConstraints; this is
a metadata API materialization gap, not evidence that Raven needs a new language rule.
The attempted dependent project and diagnostic are retained for the next slice.
