# Terminal failure fixtures

Generated 2026-11-21 by ExtendedTerminalFailureChecks and Raven unified main compiler
source baseline 8b49fc998 with the matching metadata assembly. Raven source:
samples/metadata-forwarding/terminal-failure/Consumer.rvn.

TerminalFailure.dll includes successful, direct-failure and caller paths. DirtyStack.dll
changes a pop to nop; NonString.dll changes ldstr to ldc.i4. Both must reject at runtime
metadata admission. RavenTerminalFailure.dll exercises an exhaustive declared-enum match
and its compiler-generated guard for an undeclared value.

Commands and limits: docs/validation/cli-terminal-failure-20261121/README.md.
