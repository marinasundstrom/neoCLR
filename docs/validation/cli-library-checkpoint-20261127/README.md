# Implementation-library checkpoint after ancestry support — 2026-11-27

Recompiled the complete Configuration, DI, Logging and Options source sets against
the retained full extended core and extended abstraction libraries, using the current
metadata bridge after imported constructed ancestry support. All four compiler
invocations exit 1 before metadata writing; no DLL was emitted in this checkpoint's
target directory. This remains an incomplete full-library gate.

| Library | First error in this run | Stage |
| --- | --- | --- |
| Neo.Configuration | MemoryConfiguration.rvn:27, entries.Count; unsupported BoundMemberAccessExpression | Raven emission admission |
| Neo.DependencyInjection | Services.rvn:105; unsupported BoundMemberAccessExpression | Raven emission admission |
| Neo.Logging | ConsoleLoggerProvider.rvn:61, NullLogger.Instance.BeginScope<TState>; unsupported virtual generic invocation | Raven emission admission |
| Neo.Options | DefaultOptions.rvn:45, HashMap.Find; unsupported symbol-only callable contract | Raven emission admission |

Configuration also reports the existing SliceUtf8 obsolescence warning and unreachable
code; Options reports unreachable code. The exact diagnostics are retained. Changed
first-error locations in Configuration/Logging do not prove the earlier failures are
fixed: compilation stops at an initial diagnostic, and this audit makes no causal
claim about ordering or the bridge changes. The Raven driver SHA-256 remains
5dbc9323bdc41e3ac493a12938f6207cb3c4cebba088c710c835d51120c61098.

Keep the correct CLI declaration flags and source library contracts. The previously
identified NativeMethodSymbol finality/member-admission discrepancies retain compiler
integration ownership. Do not rewrite library code or alter metadata flags merely to
bypass the compiler. No compiler source change or integration handoff is made here.

`results.json` records commands, exit codes and timings. `hashes.json` identifies the
compiler, current metadata bridge, core and abstraction dependencies. Reproduce from
the root with `python3 docs/validation/cli-library-checkpoint-20261127/run.py`; it writes
isolated projects/logs under target and requires the recorded SDK/dependency paths.
The script records failures rather than treating its own process exit as library success.

The separately qualified [inherited generic-interface consumer](../cli-inherited-generic-interface-20261127/README.md)
passes both engines. That evidence covers a runtime combination; it cannot substitute
for these library builds. Complete library compilation/execution, format-default
cleanup and final handoff remain open.
