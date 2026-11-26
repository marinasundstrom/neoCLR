using NeoCLR.Metadata.Experimental.Model;
var assembly = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(args[0]));
var type = assembly.MainModule.Types.Single(t => t.Name == "CancellationTokenSource");
foreach (var method in type.Methods.Where(m => m.Name is "Dispose" or "Cancel"))
    Console.WriteLine($"{type.Namespace}.{type.Name}.{method.Name}: flags=0x{method.Attributes:X}, token=0x{method.MetadataToken:X8}");
