using NeoCLR.Metadata.Experimental.Model;
foreach (var path in args.Take(2))
{
    var assembly = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(path));
    foreach (var type in assembly.MainModule.Types.Where(t => t.Name is "ArrayList`1" or "HashMap`2" or "NullLogger"))
        foreach (var method in type.Methods.Where(m => m.Name is "get_Count" or "Find" or "BeginScope"))
            Console.WriteLine($"{assembly.Identity.Name}:{type.Name}.{method.Name} flags=0x{method.Attributes:x} genericArity={method.GenericArity} final={(method.Attributes & 0x20) != 0} virtual={(method.Attributes & 0x40) != 0}");
}
var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(args[2]));
var core = provider.MainModule.AssemblyReferences.Single().Identity;
var graph = new AssemblyBuilder(new("ImportedGenericProbe", new(1, 0, 0, 0)), core);
var definition = provider.MainModule.Types.Single(t => t.Name == "Echo");
var contract = graph.ImportReference(definition, core);
try
{
    var methodReference = graph.ImportReference(definition.Methods.Single(), core);
    Console.WriteLine("Generic interface import succeeds.");
}
catch (InvalidDataException e) { Console.WriteLine("Generic interface import gap: " + e.Message); }
var importedForward = graph.ImportReference(provider.MainModule.Functions.Single(m => m.Name == "Forward"), core);
var call = graph.AddFunction("ForwardImported", new(PrimitiveType.Int32, [contract, PrimitiveType.Int32]));
call.LoadArgument(0); call.LoadArgument(1);
call.Call(importedForward.MakeGenericInstance(PrimitiveType.Int32)); call.Return();
Console.WriteLine("Public metadata API imported and instantiated a generic global function.");
try { graph.WriteExtendedCliAssembly(); Console.WriteLine("Extended persistence succeeds."); }
catch (InvalidDataException e) { Console.WriteLine("Extended persistence gap: " + e.Message); }
