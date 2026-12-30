using Microsoft.Diagnostics.Tracing;
using Microsoft.Diagnostics.Tracing.Parsers.Clr;
using System.Text.Json;

using var trace = new EventPipeEventSource(args[0]);
long jitStarts = 0, emitted = 0, emittedBytes = 0, modules = 0, gcs = 0;
long ticks = 0, allocationEstimate = 0;
var counters = new Dictionary<string, object>();
var phases = new List<object>();
var boundaries = new Queue<long>(args.Skip(1).Select(long.Parse));
var flags = new List<string>();
var tiers = new Dictionary<string, int>();
trace.Clr.TieredCompilationSettings += e => flags.Add(e.ToString());
trace.AllEvents += e => {
    while (boundaries.TryPeek(out var time) && e.TimeStamp.ToUniversalTime().Ticks >= time) {
        phases.Add(new { boundary = boundaries.Dequeue(), jitStarts, emitted, emittedBytes, modules, gcs });
    }
};
var moduleNames = new Dictionary<long, string>();
var startsByModule = new Dictionary<long, int>();
trace.Clr.MethodJittingStarted += e => {
    jitStarts++;
    startsByModule[e.ModuleID] = startsByModule.GetValueOrDefault(e.ModuleID) + 1;
};
trace.Clr.MethodLoadVerbose += e => {
    if (e.IsJitted) {
        emitted++;
        emittedBytes += e.MethodSize;
        var tier = e.OptimizationTier.ToString();
        tiers[tier] = tiers.GetValueOrDefault(tier) + 1;
    }
};
trace.Clr.LoaderModuleLoad += e => {
    modules++;
    moduleNames[e.ModuleID] = Path.GetFileName(e.ModuleILPath);
};
trace.Clr.GCStart += e => gcs++;
trace.Clr.GCAllocationTick += e => { ticks++; allocationEstimate += e.AllocationAmount64; };
trace.Dynamic.All += e => {
    if (e.ProviderName != "System.Runtime" || e.EventName != "EventCounters") return;
    if (e.PayloadValue(0) is IDictionary<string,object> payload &&
        payload["Payload"] is IDictionary<string,object> fields &&
        fields.TryGetValue("Name", out var name))
        counters[name.ToString()!] = fields.TryGetValue("Mean", out var mean) ? mean : fields["Increment"];
};
trace.Process();
while (boundaries.Count > 0) {
    phases.Add(new { boundary = boundaries.Dequeue(), jitStarts, emitted, emittedBytes, modules, gcs });
}
var byModule = startsByModule.GroupBy(p => moduleNames.GetValueOrDefault(p.Key, "<unknown>"))
    .ToDictionary(g => g.Key, g => g.Sum(p => p.Value));
Console.WriteLine(JsonSerializer.Serialize(new { jitStarts, emitted, emittedBytes, modules, gcs,
    ticks, allocationEstimate, counters, byModule, flags, tiers, phases, lost = trace.EventsLost }));
