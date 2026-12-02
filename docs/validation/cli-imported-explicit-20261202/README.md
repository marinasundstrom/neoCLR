# Imported explicit interface mappings — 2026-12-02

Closes the [audited persistence gap](../cli-imported-explicit-audit-20261202/README.md).
Existing Raven/native semantics and ordinary CLR explicit dispatch remain unchanged.

The extended writer emits standard MethodImpl with a local MethodDef body and a
MemberRef declaration. Nongeneric imported owners use TypeRef; constructed owners
use TypeSpec with ordinary GENERICINST/VAR signatures. No extension opcode or #Nex
record is added. Both C# and Rust readers preserve external declaration identity,
check local body/signature shape and duplicate slots, and defer external ancestry
and interface-category checks to dependency binding. Existing scope validation is
retained. The immutable facade exposes existing ExplicitInterfaceImplementations
views and preserves exact bytes on snapshot writing.

The first extended Raven run passed interpreter execution but exposed a native
projection gap: imported call identities were resolved before flattening the load
set, whereas explicit-interface imports were not. The native linker now resolves
those mappings against the same verified source catalog and remaps their identities.
No relaxed provider validation or source-language workaround is used.

## Validation

- All 12 runner outcomes passed. Native and ExtendedCli provider/consumer builds
  succeed and return 42 in interpreter and JIT; the same source returns 42 on .NET.
  The final source deliberately implements Reader<int> through imported Derived<int>
  to exercise inherited external conformance. The original audit covers direct
  conformance; its immediate post-fix run also passed both engines.
- C# host fixture covers imported nongeneric and inherited generic declarations,
  TypeRef/TypeSpec owners, immutable snapshots, .NET execution and rejected duplicate,
  nil-body and mismatched-result mappings. It is included in the complete metadata
  contract suite, which passes 204/204.
- Two Rust regressions pass: Raven provider binding/execution (with missing provider
  and removed declaration rejection), and malformed MethodImpl decoding with a
  provider catalog. Malformed tests check mapping-specific errors so unresolved
  imports cannot accidentally satisfy the negative assertions.
- All five focused explicit-interface Rust tests pass, including existing local,
  duplicate and constructed-slot cases (`explicit-regressions.log`).
- Metadata test build and runtime/codegen build succeeded; API documentation snapshot
  validation passed. No website build was needed.

`run.py` regenerates host fixtures and Raven applications and asserts all exits.
`results.json` and `hashes.json` retain commands and artifact identities. Rust tests:
`cargo test --test cli_nominal_extended imported_explicit_interfaces -- --nocapture`.
The checked-in DLL fixtures are regenerated from host output and ExtendedCli outputs
as described in tests/fixtures/cli-imported-explicit/README.md.

Generic explicit methods remain outside the prior bounded profile. No compiler
source, Runtime Contract, format-default or runtime type-system change. Full-library
compilation, broad consumer qualification, default cleanup and final handoff remain
open; this slice does not establish migration completion.
