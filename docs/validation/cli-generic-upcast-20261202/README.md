# Scoped generic ancestry — 2026-12-02

Type.generic_arguments omitted Scoped arguments while returning Constructed
arguments. Imported interface ancestry therefore substituted an empty parameter
list and rejected valid conversions. Preserve stored scoped arguments in the shared
helper; no encoding, flags, metadata format, runtime contracts or defaults change.

The metadata fixture defines Leaf<T> : Middle<T> : Parent<T>. Its consumer executes
on the CLR and returns 42; native loading failed before the fix. The native test
now links and executes, and rejects reverse conversion and changed arguments.
Generated positive and negative fixtures and their source generator are checked in.

Validation: 275 cli_nominal_extended tests, 9 class_inheritance, 13 generic_classes,
5 generic_interfaces, 6 generic_metadata and 11 interface_variance tests pass
(319 total). Both rebuilt engines advance the retained production consumers beyond
Sequence<Object> to Collection<Object> stack mismatch, but now reject cyclic or
excessively deep interface inheritance. The cause of that rejection remains
unclassified; this checkpoint is not full-library/runtime qualification. Full
Logging generic-signature encoding also remains open.

Author clarification: reconciling Raven main into Raven-compiler-port is required
before further porting, semantic fixes or general stabilization. This completed
slice is recorded first; no additional metadata fix starts before reconciliation.
Raven documentation commit: 9b3dabcfb. The existing port worktree remains preserved.

Reproduce the fixture with metadata-test mode --extended-generic-upcasts; the Rust
regression is imported_generic_interface_upcasts_preserve_type_arguments. Build
with CARGO_INCREMENTAL=0. Exact production engine commands, exit codes, hashes and
logs are retained. No RavenDoc or website generation was performed. After Rust
processes are idle, intermediate caches are removed while retaining binaries and
qualification artifacts.
