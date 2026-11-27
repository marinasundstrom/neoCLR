# Native-to-extended operation inventory — 2026-11-27

Historical checkpoint: the checked arithmetic gap below is now [closed](../cli-checked-arithmetic-20261127/README.md). The retained runner expects the pre-fix writer rejection and must use the audited revision to reproduce that failure; it is not a current regression runner. Checked conversions are also now [closed](../cli-checked-conversions-20261127/README.md). [Constrained interface calls](../cli-constrained-20261127/README.md) now have direct persistence too. [Tuple stores](../cli-tuple-stores-20261127/README.md) now persist too. [Pointer casts](../cli-pointer-casts-20261127/README.md) now close the active direct-case inventory. Only retired array reserve remains unmatched; this is not proof of complete type-combination support.

The migration is not closeable from the recent nominal/helper qualifications alone.
A source comparison identifies 115 operation names handled by NativeAssemblyWriter's
Instruction switch, of which 30 have no direct case in ExtendedCliWriter. This is a
bounded static inventory of the C# authoring facade, not the complete runtime ISA,
not proof of semantic equivalence for matched names, and not proof that every missing
case is reachable through Raven. Existing per-case guards still restrict combinations.

| Family | Missing direct cases | Next action |
| --- | ---: | --- |
| Checked add/subtract/multiply, signed and unsigned | 6 | Implement standard CLI .ovf/.ovf.un persistence and preserve existing terminal ArithmeticOverflow behavior |
| Checked conversions, signed/unsigned-source variants | 20 | Port existing conversion semantics after arithmetic, with width and overflow controls |
| Constrained calls | 1 | Audit existing callself contract and map constrained CLI calls without redesigning Self |
| Pointer casts | 1 | Audit existing typed pointer representation and conversion intent |
| Tuple stores | 1 | Preserve existing tuple mutation/address behavior; validate reachable contracts |
| Array reserve | 1 | Retired by author direction in favor of initialized arrays; do not restore checked-storage semantics merely to fill this table |

The checked-add gap is reproduced end to end with the same Raven source and matching
full core for each format. Native compilation succeeds and the app returns 42 in both
engines. ExtendedCli stops in metadata writing with NEOMETA003: `add.checked` is outside
the instruction profile. It is a persistence gap, independent of the previously
recorded compiler member/admission failures. No source or IL is rewritten to bypass it.

An initial harness mixed a native consumer with extended core and failed dependency
identity resolution. The retained runner uses the format-matched core for compilation
and execution. That harness correction is not a runtime fix; hashes identify both cores.

Existing semantics/research: [native integer overflow](../../native-integers.md),
[checked arithmetic](../../design/checked-arithmetic.md), and
CheckedArithmeticChecks.cs (ordinary .NET results/OverflowException compared with
native terminal faults). The next implementation should reuse those cases across the
extended path rather than create a new overflow policy.

Reproduce with `python3 docs/validation/cli-operation-audit-20261127/run.py` from the
checkout root. It extracts named switch cases, compiles Native and ExtendedCli projects
in separate folders, and runs the successful native image in both engines. The expected
ExtendedCli exit is 1: script success is not extended compilation success. Paths to the
installed SDK, cores, seed and JIT host are checkout-specific. Results/logs/hashes retain
actual commands, failures and successful executions.

This audit changes no runtime or compiler implementation. Complete-library compilation,
operation migration, default-format cleanup and final handoff remain incomplete. The
compiler-ownership question raised alongside this audit does not authorize compiler
changes or an early handoff until the author resolves it.
