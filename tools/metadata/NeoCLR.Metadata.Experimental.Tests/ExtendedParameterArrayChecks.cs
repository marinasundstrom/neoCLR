using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedParameterArrayChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ParameterArrays", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var vector = SignatureType.ArrayOf(PrimitiveType.Int32);
        var count = graph.AddFunction("Count", new(PrimitiveType.Int32, [vector]));
        var marker = graph.Definition.MainModule.ImportReference(graph.CoreLibrary, "System", "ParamArrayAttribute");
        count.Definition.GetParameterCustomAttributes(0).Add(new(marker, []));
        count.LoadArgument(0);
        count.GetILGenerator().Emit(OpCode.Ldlen);
        count.GetILGenerator().Emit(OpCode.Conv_I4);
        count.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var il = main.GetILGenerator();
        il.LoadConstant(42);
        il.Emit(OpCode.Newarr, PrimitiveType.Int32);
        il.Call(count);
        il.Return();
        var image = graph.WriteExtendedCliAssembly();
        // Dedicated metadata and the explicit attribute describe the same marker.
        count.SetParameterArray(0);
        if (!graph.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("duplicate parameter-array marker emitted");
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("parameter array snapshot changed");
        if (!loaded.MainModule.Functions.Any(m => m.Name == "Count" && m.ParameterArrayIndex == 0))
            throw new Exception("parameter array marker lost");
        var clr = Assembly.Load(image);
        var method = clr.ManifestModule.GetMethod("Count")!;
        if (!method.GetParameters()[0].IsDefined(typeof(ParamArrayAttribute)) ||
            (int)clr.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR parameter-array control failed");
        var malformed = image.ToArray();
        using (var pe = new PEReader(new MemoryStream(image)))
        {
            int offset = pe.PEHeaders.MetadataStartOffset + pe.GetMetadataReader().GetTableMetadataOffset(TableIndex.Param);
            malformed[offset + 2] = 0; // Sequence 0 denotes the return value, never a params parameter.
            malformed[offset + 3] = 0;
        }
        try
        {
            AssemblyDefinition.ReadExtendedCliAssembly(malformed);
            throw new Exception("parameter-array on return accepted");
        }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "InvalidReturnMarker.dll"), malformed);
        File.WriteAllBytes(Path.Combine(output, "ParameterArrays.dll"), image);
        count.Definition.GetParameterCustomAttributes(0).Add(new(marker, []));
        try { graph.WriteExtendedCliAssembly(); throw new Exception("duplicate explicit markers accepted"); }
        catch (InvalidDataException) { }
        foreach (bool foreign in new[] { false, true })
        {
            var badGraph = new AssemblyBuilder(new("InvalidMarker", new(1, 0, 0, 0)), graph.CoreLibrary);
            var badMarker = badGraph.Definition.MainModule.ImportReference(
                foreign ? new("Other", new(1, 0, 0, 0)) : graph.CoreLibrary, "System", "ParamArrayAttribute");
            var invalid = badGraph.AddFunction("Invalid", new(PrimitiveType.Int32,
                [foreign ? vector : (SignatureType)PrimitiveType.Int32]));
            invalid.LoadConstant(42); invalid.Return();
            invalid.Definition.GetParameterCustomAttributes(0).Add(new(badMarker, []));
            try { badGraph.WriteExtendedCliAssembly(); throw new Exception("invalid scope/shape marker accepted"); }
            catch (InvalidDataException) { }
        }
        Console.WriteLine("PASS explicit/dedicated parameter-array authoring, duplicate/scope/shape rejection, reader view, snapshot and CLR controls");
    }
}
