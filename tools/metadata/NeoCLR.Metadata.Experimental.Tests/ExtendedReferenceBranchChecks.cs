using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedReferenceBranchChecks
{
    internal static void CheckRavenDotNet(string path)
    {
        var assembly = Assembly.Load(File.ReadAllBytes(path));
        var methods = assembly.GetTypes().SelectMany(t => t.GetMethods()).Concat(assembly.ManifestModule.GetMethods()).ToArray();
        var same = methods.Single(m => m.Name == "Same");
        var different = methods.Single(m => m.Name == "Different");
        var isNull = methods.Single(m => m.Name == "IsNull");
        var original = new[] { 0 };
        foreach (var (left, right, expected) in new (int[]?, int[]?, int)[] { (original, original, 1), (original, new[] { 0 }, 0), (null, null, 1), (null, original, 0), (original, null, 0) }) {
            if ((int)same.Invoke(null, [left, right])! != expected || (int)different.Invoke(null, [left, right])! != 1 - expected ||
                (int)isNull.Invoke(null, [left])! != (left is null ? 1 : 0)) throw new Exception("Raven .NET reference semantics changed");
        }
        Console.WriteLine("PASS Raven .NET target: 15 identity/null cases");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("Branches", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var array = SignatureType.ArrayOf(PrimitiveType.Int32);
        var same = graph.AddFunction("Example.Branches", "Same", new(PrimitiveType.Int32, [array, array]));
        var il = same.GetILGenerator();
        var yes = il.DefineLabel();
        il.LoadArgument(0); il.LoadArgument(1); il.Emit(OpCode.Ceq); il.Emit(OpCode.Brtrue, yes);
        il.LoadConstant(0); il.Return(); il.MarkLabel(yes); il.LoadConstant(1); il.Return();
        var cli = Assembly.Load(graph.Write());
        var method = cli.ManifestModule.GetMethods().Single();
        var original = new[] { 0 };
        foreach (var (left, right, expected) in new (int[]?, int[]?, int)[] { (original, original, 1), (original, new[] { 0 }, 0), (null, null, 1), (null, original, 0), (original, null, 0) })
            if ((int)method.Invoke(null, [left, right])! != expected) throw new Exception(".NET identity mismatch");
        var bytes = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("reference snapshot changed");
        using (var pe = new PEReader(new MemoryStream(bytes))) {
            var definition = pe.GetMetadataReader().GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
            if (pe.GetMethodBody(definition.RelativeVirtualAddress).GetILBytes()![8] != 0x3b) throw new Exception("reference beq missing");
        }
        // Fat-header room for direct CIL reference/ldnull mutation tests.
        same.ClearBody();
        for (int i = 0; i < 64; i++) { same.LoadConstant(i); same.Emit(OpCode.Pop); }
        same.LoadConstant(0); same.Return();
        var path = Path.Combine(output, "flow.dll");
        File.WriteAllBytes(path, graph.WriteExtendedCliAssembly());
        ExtendedBranchChecks.Report(path, Path.Combine(output, "bodies.json"));
        Console.WriteLine("PASS reference authoring, beq, snapshots and .NET identity");
    }
}
