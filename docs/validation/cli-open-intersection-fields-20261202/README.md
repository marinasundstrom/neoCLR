# Scoped intersection signature persistence (2026-12-02)

The baseline Raven field First<T> & Second compiles and returns 42 in Native output
in both engines. ExtendedCli rejects its open nominal constituent. The authoring API
and runtime already support owner/method parameters inside nominal intersection
constituents. Extended persistence now preserves them, analogous to the preceding
scoped union mapping: ordinary VAR/MVAR/GENERICINST inside extension 0x52.

The C# reader/writer admits scoped arguments; C# and Rust standalone TypeSpec readers
allow generic placeholders pending declaration/use validation. Reference-only and
extendable-bound validation remains, as do the actual owner/method arities. Structural
method constraints still require closed constituents; the host regression verifies
that restriction alongside unscoped-signature rejection and exact snapshots of an
owner field and method-scoped cast. No runtime type-system or representation change.

The final Raven sample strengthens the baseline with Echo<U>, a generic
intersection forwarder, before storing in Holder<int>. Local/importing consumers cover
both scopes and both output formats/engines. The separate attempted object-to-open-
intersection cast is rejected by Raven with RAV1503 before emission; its source and
diagnostic are retained. The API-authored open cast TypeSpec has snapshot coverage. The .NET target intentionally rejects
runtime intersections; this is a negative control, not a .NET execution claim.
Compiler source, Runtime Contracts and format defaults remain unchanged.

Run `python3 docs/validation/cli-open-intersection-fields-20261202/run.py` after
building the metadata tool, runtime and code generator. The runner synchronizes the
bridge beside Raven and records commands and artifact hashes. Full-library,
default-format and handoff gates remain open.

Validation: all 16 runner outcomes passed, including eight executions returning 42
(local/importing consumers × Native/ExtendedCli × interpreter/JIT), the focused
C# contract check, six successful compilations and the expected .NET RAV0363
rejection. The API documentation snapshot check passed. The focused Rust tests
cover decoding the API-authored VAR/MVAR/cast fixture and executing the Raven fixture.
The earlier open-cast source rejection is retained separately from the supported sample.

Validation limitation: an initial invocation used a stale test binary that did not
recognize the new fixture-output argument and ran the broad C# suite instead
(202/204). It reported `ExtendedEnumAttributeChecks` (non-enum argument accepted)
and `AuthoredStructuralConstraintChecks` (unsupported structural constraint accepted).
These results are not a full-suite pass or a diagnosis of those failures. After
fixing test-harness naming collisions and rebuilding successfully, the intended
focused contract invocation passed; broad-suite triage remains separate work.

Follow-up: both broad-suite expectations were corrected and the complete suite
passes 204/204; see [triage evidence](../metadata-expectations-20261202/README.md).
