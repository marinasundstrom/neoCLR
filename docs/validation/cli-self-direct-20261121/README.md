# Native direct Self lowering — 2026-11-21

The [declaration qualification](../cli-self-20261120/README.md) exposed a native
selection bug: CallSelf lowering was gated on the presence of generic declarations.
The same checked static Self operation worked through a generic helper but failed
as a direct concrete call with `unsupported value instruction: CallSelf`.

Both standalone selection and linked compilation now share a specialization trigger
that recognizes generic declarations or CallSelf operations. Existing lowering,
conformance validation and supported receiver/target rules remain authoritative.
No metadata format, Runtime Contract or Raven source changes are involved.

## Validation

```sh
cargo test --test cli_self
cargo test -p neoclr-codegen --lib nongeneric_self_calls_are_lowered_before_standalone_selection
cargo test -p neoclr-codegen --test console extended_self_contracts_dispatch_natively
```

- Standalone preparation lowers a nongeneric Self call and still rejects a missing
  conformance. This covers the independent standalone selection entry point.
- Interpreter and linked native arm64 probes execute both direct and generic-bound
  calls against C#-authored and Raven-authored extended CLI contracts, returning 42.
  The direct probe removes every generic declaration so it cannot pass accidentally
  through the old trigger. The Raven Answer body also runs and is checked.
- Native execution uses the existing managed reference/GC harness with UBSan/bounds
  instrumentation and verifies result, fault state, roots and collection.
- Existing malformed signature/ownership and invalid implementation tests pass.

The persisted fixtures and Raven compiler artifact are reused unchanged from the
previous slice; their compiler provenance is linked above. This tests runtime
consumption of Raven output, not a new compiler change. Self implementation and call
bodies in this fixture remain native IR. Extended CLI dispatch-body encoding and
broader nominal/generic parity remain migration work.
