---
uid: T:System.Environment
---

> **Preview availability** — This API reference describes the development libraries.

## Process environment

The static Environment class exposes command-line arguments, the current directory and
environment-variable lookup. Variable lookup distinguishes an absent value from
a host-access error through Optional and Result.

These are host-process services. Check each function's result and documented host
behavior rather than assuming a variable or directory is available.

Environment also exposes `GetOperatingSystem()`, `NewLine`,
`ProcessArchitecture` and `OSArchitecture`. Discovery returns a Result; platform
records retain domain-specific versions and provide readable ToString output.
Linux distribution details are currently unavailable.

`GetEnvironmentVariables()` returns an independent mutable
`HashMap<string, string>` process snapshot. Map changes do not mutate the process.
Keys use ordinal comparison on Unix and ordinal-ignore-case comparison on Windows.
Invalid host Unicode and snapshot failures are terminal. Concurrent external
mutation and user/machine environment targets are not supported.
