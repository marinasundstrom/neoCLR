# Raven macros for neoCLR

This project collects experimental macros that emit code for neoCLR. Reference
the project from the consuming Raven project and import `Raven.Macros.*`. The
current C# Raven compiler builds and loads the macro on .NET. Only the expanded
Raven code and its neoCLR dependencies run in the application.

`stopwatch!` times an ordinary block and prints a duration when execution
reaches the end of the block. An optional message can use Raven interpolation
and the `{time}` placeholder. A return, break or terminal fault that leaves the
timed block skips the report. The .NET macro uses `finally` for its report.
See the [stopwatch demo](../../../samples/stopwatch/Main.rvn).
