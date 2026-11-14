using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedSwitchChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("Switches", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var select = graph.AddFunction("Example.Tables", "Select", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var zero = select.DefineLabel(); var shared = select.DefineLabel();
        var labels = new[] { zero, shared, shared };
        select.LoadArgument(0); select.Emit(OpCode.Switch, labels);
        labels[0] = shared; // Emission owns a copy.
        select.LoadConstant(99); select.Return();
        select.MarkLabel(zero); select.LoadConstant(10); select.Return();
        select.MarkLabel(shared); select.LoadConstant(20); select.Return();
        var empty = graph.AddFunction("Example.Tables", "Empty", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        empty.LoadArgument(0); empty.Emit(OpCode.Switch, Array.Empty<BranchLabel>()); empty.LoadConstant(7); empty.Return();
        var loop = graph.AddFunction("Example.Tables", "Loop", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var local = loop.DeclareInt32Local(); var head = loop.DefineLabel(); var next = loop.DefineLabel();
        loop.LoadArgument(0); loop.StoreLocal(local); loop.Emit(OpCode.Br, head);
        loop.MarkLabel(next); loop.LoadLocal(local); loop.LoadConstant(1); loop.Emit(OpCode.Add); loop.StoreLocal(local);
        loop.MarkLabel(head); loop.LoadLocal(local); loop.Emit(OpCode.Switch, new[] { next, next });
        loop.LoadLocal(local); loop.Return();
        var ordinary = graph.Write();
        var assembly = Assembly.Load(ordinary);
        foreach (var input in Inputs)
            foreach (var name in new[] { "Select", "Empty", "Loop" })
                if ((int)assembly.GetTypes().SelectMany(t => t.GetMethods()).Concat(assembly.ManifestModule.GetMethods()).Single(m => m.Name == "<NeoFunction>" + Convert.ToHexString(System.Text.Encoding.UTF8.GetBytes("Example.Tables")) + "_" + Convert.ToHexString(System.Text.Encoding.UTF8.GetBytes(name))).Invoke(null, [input])! != Expected(name, input))
                    throw new Exception("CLR switch mismatch");
        File.WriteAllBytes(Path.Combine(output, "Switches.dll"), graph.WriteExtendedCliAssembly());
        Directory.CreateDirectory(Path.Combine(output, "native"));
        File.WriteAllBytes(Path.Combine(output, "native", "Switches.dll"), NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteLibraryBinary(graph));
        File.WriteAllBytes(Path.Combine(output, "DotNet.dll"), ordinary);
        ExtendedBranchChecks.Report(Path.Combine(output, "Switches.dll"), Path.Combine(output, "bodies.json"));
        using (var pe = new PEReader(new MemoryStream(graph.WriteExtendedCliAssembly()))) {
            var method = pe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
            if (pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()![4] != 0x45) throw new Exception("switch encoding missing");
        }
        var bad = new AssemblyBuilder(new("BadSwitch", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var broken = bad.AddFunction("Broken"); var missing = broken.DefineLabel();
        broken.LoadConstant(0); broken.Emit(OpCode.Switch, new[] { missing }); broken.LoadConstant(0); broken.Return();
        Reject(() => bad.WriteExtendedCliAssembly());
        try { select.Emit(OpCode.Switch, new[] { empty.DefineLabel() }); throw new Exception("foreign label admitted"); } catch (ArgumentException) { }
        // Ordinary .NET imports use a static type facade over the same CLI methods.
        var facade = graph.AddClass("Example", "Tables");
        foreach (var target in new[] { select, empty, loop }) {
            var wrapper = facade.AddMethod(target.Name, new MethodSignature(PrimitiveType.Int32, [PrimitiveType.Int32]));
            wrapper.LoadArgument(0); wrapper.Call(target); wrapper.Return();
        }
        File.WriteAllBytes(Path.Combine(output, "DotNet.dll"), graph.Write());
        Console.WriteLine("PASS switch authoring, snapshots, owned labels, empty/repeated targets, loops and 21 CLR outcomes");
    }
    internal static void CheckRavenDotNet(string consumer, string library)
    {
        var dependency = System.Runtime.Loader.AssemblyLoadContext.Default.LoadFromAssemblyPath(Path.GetFullPath(library));
        var assembly = Assembly.Load(File.ReadAllBytes(consumer));
        var methods = assembly.GetTypes().SelectMany(t => t.GetMethods()).Concat(assembly.ManifestModule.GetMethods()).ToArray();
        foreach (var input in Inputs)
            foreach (var (name, target) in new[] { ("Choose", "Select"), ("EmptyTable", "Empty"), ("Iterate", "Loop"), ("Combined", "Combined") }) {
                var expected = target == "Combined" ? (Expected("Select", input) == 99 ? 7 : Expected("Select", input) + Expected("Loop", input)) : Expected(target, input);
                if ((int)methods.Single(m => m.Name == name).Invoke(null, [input])! != expected) throw new Exception("Raven .NET switch consumer changed");
            }
        Console.WriteLine("PASS 28 Raven .NET consumer outcomes using the same switch bodies through a static facade");
    }
    internal static readonly int[] Inputs = [-1, 0, 1, 2, 3, int.MinValue, int.MaxValue];
    internal static int Expected(string name, int input) => name switch { "Select" => input == 0 ? 10 : input is 1 or 2 ? 20 : 99, "Empty" => 7, _ => input is 0 or 1 ? 2 : input };
    private static void Reject(Action action) { try { action(); } catch (InvalidDataException) { return; } throw new Exception("invalid switch admitted"); }
}
