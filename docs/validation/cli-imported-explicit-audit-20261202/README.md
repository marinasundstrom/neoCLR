# Imported explicit interface persistence audit — 2026-12-02

A separate Raven provider declares Reader<T>; its consumer implements Reader<int>.Read
explicitly and calls it through the interface. This is existing behavior, also covered
by ExternalInterfaceChecks in the C# contract suite. No semantic change is proposed.

Native provider and consumer compilation succeed, and the consumer returns 42 in
both interpreter and JIT. The ExtendedCli provider compiles, but its consumer fails
with NEOMETA003 at the extended writer's local-only MethodImpl declaration guard.
The failure is after Raven admission, unlike the recorded full-library compiler gaps.

## Required mapping

Use standard CLI MethodImpl with a local MethodDef body and a MemberRef declaration
whose parent is the imported interface TypeRef or constructed interface TypeSpec.
Do not invent an extension token or duplicate the provider as a local definition.
The current C# writer, C# reader and Rust reader all restrict this path to local
interfaces, so changing only the writer would leave unreadable images.

The follow-up implementation must preserve explicit slot identity, separate generic
owner substitution from method scope, retain private body visibility, and validate
provider interface ownership/signatures during dependency binding. Keep malformed
body/owner/signature, duplicate-slot and missing-provider rejection. Roundtrip
inspection must retain the external interface identity. Include nongeneric and
constructed imported declarations and compare ordinary CLR execution.

This audit selects the next persistence slice; it does not implement that mapping.
No compiler source, Runtime Contract, metadata public API or format-default changes.
Full-library compilation, real consumers, default cleanup and final handoff remain
open. The earlier full-library failures remain separately owned compiler work.

Run `python3 docs/validation/cli-imported-explicit-audit-20261202/run.py` from the
repository root. The audit records expected failure exits; runner exit alone is not
a passing qualification. Inspect results.json and logs. Existing runtime binaries
were reused, so Rust caches were not recreated.

Ordinary .NET control: the same separate provider and consumer compile successfully
and return 42 on .NET. Artifacts and tool hashes accompany the command receipt.

Follow-up: [the implementation slice](../cli-imported-explicit-20261202/README.md)
closes this gap and validates inherited imported conformance in both engines.
