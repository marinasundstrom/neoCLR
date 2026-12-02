# Callable field imports (2026-12-02)

The baseline nongeneric callback field runs locally in both formats and engines,
but the Native importing consumer fails `unsupported native field contract`.
The authored-reference regression independently reproduces that facade rejection.
After admission was repaired, its generic-owner assertion exposed missing function
substitution in ImportedConstructedFieldReference. Local constructed fields already
traverse function parameters/results; imported fields now follow that behavior.

CreateFieldReference recursively admits function signatures, including Void results.
Foreign types and out-of-scope type/method parameters still fail. The regression
checks interning, closed owner substitution, exact extended snapshots and Native
writing. Existing function TypeSpecs and ordinary field instructions carry storage;
.NET instead uses nominal delegates. No runtime layout, callable binding/invocation,
compiler source, Runtime Contract or format-default changes are introduced.

The final Raven sample strengthens the baseline to `Holder<T>.Callback: () -> T`.
It binds Answer, stores and reads the field, then invokes it to return 42. A separate
assembly imports the same generic owner and field. Run
`python3 docs/validation/cli-callable-field-signatures-20261202/run.py` after building
the metadata test tool. The runner synchronizes the bridge beside Raven and records
commands, logs and executable hashes. Existing runtime binaries are reused.

Full-library/default-format/handoff gates remain open. The baseline uses the
nongeneric version of the sample; final generic coverage is recorded separately.

All 17 runner outcomes pass, including eight neoCLR local/importing executions
across both formats and engines, and the .NET control, returning 42. The final
parameter/result substitution regression and API documentation check pass. No Rust
caches were regenerated.
