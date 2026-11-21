using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedMethodBoundChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("MethodBounds", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var root = graph.AddClass("Example", "Root");
        var rootCtor = root.AddConstructor([]); rootCtor.Return();
        var leaf = graph.AddClass("Example", "Leaf", root);
        var ctor = leaf.AddConstructor([]); ctor.LoadArgument(0); ctor.Call(rootCtor); ctor.Return();
        var contract = graph.AddInterface("Example", "Contract");
        leaf.AddInterfaceImplementation(contract);
        var unrelated = graph.AddClass("Example", "Unrelated");
        var parameter = SignatureType.MethodParameter(0);
        foreach (var (name, bound) in new[] { ("Class", root), ("Interface", contract) })
        {
            var method = graph.AddFunction(name + "Echo", new(parameter, [parameter], ["T"]));
            if (bound.IsInterface) method.AddInterfaceConstraint(0, bound);
            else method.AddBaseTypeConstraint(0, bound);
            method.LoadArgument(0); method.Return();
            var main = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            main.NewObject(ctor); main.GetILGenerator().Call(method.MakeGenericInstance(leaf)); main.Emit(OpCode.Pop);
            main.LoadConstant(42); main.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var name in new[] { "ClassEcho", "InterfaceEcho" })
        {
            var method = snapshot.MainModule.Functions.Single(m => m.Name == name);
            if (method.TypeConstraints.Count != 1 || method.TypeConstraints[0].ParameterIndex != 0)
                throw new Exception("method bound lost");
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot differs");
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var clr = Assembly.Load(bytes);
            foreach (var name in new[] { "Class", "Interface" })
            {
                if (!Equals(clr.ManifestModule.GetMethod(name)!.Invoke(null, null), 42)) throw new Exception("CLR call differs");
                var echo = clr.ManifestModule.GetMethod(name + "Echo")!;
                if (echo.GetGenericArguments()[0].GetGenericParameterConstraints().Length != 1) throw new Exception("CLR bound lost");
                try { echo.MakeGenericMethod(clr.GetType("Example.Unrelated")!); throw new Exception("CLR invalid argument admitted"); }
                catch (ArgumentException) { }
            }
        }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int row = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParamConstraint);
        var bad = (byte[])image.Clone(); bad[row] = 0; bad[row + 1] = 0;
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("nil bound owner accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "MethodBounds.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Row = row }) + "\n");
        Console.WriteLine("PASS method class/interface bounds, snapshots, CLR execution/argument rejection and nil-owner rejection");
    }
}
