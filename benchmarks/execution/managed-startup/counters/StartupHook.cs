using System;
using System.Runtime;

// Loaded only by the diagnostic child. Take the snapshot before formatting it.
public static class StartupHook
{
    public static void Initialize()
    {
        var initialized = DateTime.UtcNow.Ticks;
        Console.Error.WriteLine($"DIAGNOSTIC_PID {Environment.ProcessId} {initialized}");
        AppDomain.CurrentDomain.ProcessExit += (_, _) => {
            var allocated = GC.GetTotalAllocatedBytes(true);
            var count = JitInfo.GetCompiledMethodCount();
            var ticks = JitInfo.GetCompilationTime().Ticks;
            var il = JitInfo.GetCompiledILBytes();
            Console.Error.WriteLine($"COUNTERS {allocated} {count} {ticks} {il}");
        };
    }
}
