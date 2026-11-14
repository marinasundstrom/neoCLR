using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedParameterChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var assembly = new AssemblyBuilder(new("ParameterLibrary", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var first = assembly.AddFunction("Example", "Second", new MethodSignature(PrimitiveType.Int32, [PrimitiveType.Int32, PrimitiveType.Int32]));
        first.SetParameterName(1, "second");
        first.LoadArgument(1); first.Return();
        var next = assembly.AddFunction("Example", "Identity", new MethodSignature(PrimitiveType.Int32, [PrimitiveType.Int32]));
        next.SetParameterName(0, "value");
        next.LoadArgument(0); next.Return();
        var bytes = assembly.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadAssembly(bytes);
        if (loaded.MainModule.Functions[0].ParameterNames.Count != 1 || loaded.MainModule.Functions[0].ParameterNames[1] != "second" ||
            loaded.MainModule.Functions[1].ParameterNames[0] != "value") throw new Exception("parameter names/positions lost");
        File.WriteAllBytes(Path.Combine(output, "parameters.dll"), bytes);
        using var pe = new PEReader(new MemoryStream(bytes));
        var md = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.Param);
        int method = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef);
        int methodSize = md.GetTableRowSize(TableIndex.MethodDef);
        File.WriteAllText(Path.Combine(output, "parameters-report.json"), JsonSerializer.Serialize(new { ParamOffset = offset, MethodOffset = method, MethodSize = methodSize }) + "\n");
        foreach (var change in new[] { (offset, (byte)1), (offset + 2, (byte)0), (offset + 2, (byte)3), (method + methodSize - 2, (byte)2) })
        {
            var bad = bytes.ToArray(); bad[change.Item1] = change.Item2;
            try { AssemblyDefinition.ReadAssembly(bad); } catch (InvalidDataException) { continue; }
            throw new Exception("invalid Param row accepted");
        }
        Console.WriteLine("PASS extended Param names, sparse sequences, ownership and malformed rows");
    }
}
