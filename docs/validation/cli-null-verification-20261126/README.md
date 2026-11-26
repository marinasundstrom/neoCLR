# Null-flow verification expectation — 2026-11-26

The previous imported-generic slice reproduced this failure on unchanged HEAD:
`literal_null_flows_through_storage_calls_returns_and_live_stack_joins` expected
metadata decoding to reject `ldnull; brfalse.s next; ldloc.0; ret`.

The source fixture has fat-header flags 0x3003: InitLocals is disabled. The local
is therefore not implicitly initialized. However, decoding only validates the
metadata/body and lowers instructions; definite-local-initialization analysis belongs
to the opt-in verifier. `program.verify()` rejects the decoded body with
`local is not initialized on every incoming path`. The test expectation was at the
wrong phase. Neither decoder behavior nor runtime/language semantics needs changing.

The corrected test checks verification rejection. A paired positive case sets only
the InitLocals bit and verifies that the returned reference local is null. That same
body executes in interpreter and native code. Existing Raven null-flow consumers
remain in the focused interpreter suite. No compiler or Runtime Contract change.

This follows the CLI initialization contract; Microsoft's
[ldloc documentation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.emit.opcodes.ldloc)
describes method-header-controlled local initialization. The separation between
metadata decoding and optional verification is neoCLR's existing API layering.

Validation:

```sh
cargo test --test cli_null_flows
cargo test -p neoclr-codegen --test linking initialized_reference_local_after_null_branch_executes_natively
```

No API snapshot or website build is needed: only test expectations and evidence
change. Earlier failure logs remain intact as historical evidence.
