# Stopwatch

Use `System.Diagnostics.Stopwatch` to measure elapsed time in a test or application.
Its monotonic clock measures intervals independently of changes to the system date
and time. A new instance starts stopped at zero.

```raven
let watch = Stopwatch.StartNew()
RunChecks()
watch.Stop()
Console.WriteLine(watch.Elapsed.ToString())
```

`Start()` resumes accumulation. Calling it while running preserves the start of
the current interval. `Stop()` freezes all elapsed readings. `Reset()` clears
the accumulated time and stops the watch. `Restart()` clears it and starts timing
again. `IsRunning` reports the current state.

`Elapsed` returns a `System.Time.Duration`. `ElapsedTicks` reports the same
duration in 100-nanosecond units, and `ElapsedMilliseconds` rounds down to whole
milliseconds. The clock's resolution depends on the platform. This differs from
.NET's hardware-dependent units for `ElapsedTicks`. [System.Diagnostics.Stopwatch in .NET](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.stopwatch)
