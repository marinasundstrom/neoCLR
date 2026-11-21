using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFunctionConstraintChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("FunctionConstraints", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var holder = graph.AddGenericClass("Example", "Holder", ["T"]);
        holder.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        var parameter = SignatureType.MethodParameter(0);
        var echo = graph.AddFunction("Echo", new(parameter, [parameter], ["T"]));
        echo.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        echo.LoadArgument(0);
        echo.Return();
        var answer = graph.AddFunction("Answer", new(PrimitiveType.Int32, []));
        answer.LoadConstant(42);
        answer.Return();
        var shape = SignatureType.Function(new(PrimitiveType.Int32, []));
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.BindFunction(shape, answer);
        main.GetILGenerator().Call(echo.MakeGenericInstance(shape));
        main.InvokeFunction(shape);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (snapshot.MainModule.Functions.Single(m => m.Name == "Echo").SpecialConstraints[0] != TypeParameterConstraints.FunctionType ||
            snapshot.MainModule.Types.Single(t => t.Name == "Holder`1").SpecialConstraints[0] != TypeParameterConstraints.FunctionType ||
            !snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("function constraint snapshot lost data");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        for (int row = 1; row <= md.GetTableRowCount(TableIndex.GenericParam); row++)
            if (md.GetGenericParameter(MetadataTokens.GenericParameterHandle(row)).Attributes != 0)
                throw new Exception("function constraint reused CLI flags");
        var ext = image.AsSpan().IndexOf("NXMD"u8);
        var firstToken = ext + 20 + checked((int)BitConverter.ToUInt32(image, ext + 12)) * 8;
        var flags = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParam) + 2;
        File.WriteAllBytes(Path.Combine(output, "FunctionConstraints.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Features = ext + 8, Flags = flags, FirstToken = firstToken, SecondToken = firstToken + 4 }) + "\n");
        // Validate GenericParam token offsets before mutation tests.
        if (BitConverter.ToUInt32(image, firstToken) >> 24 != 0x2a || BitConverter.ToUInt32(image, firstToken + 4) >> 24 != 0x2a)
            throw new Exception("unexpected function constraint stream placement");
        foreach (var position in new[] { flags, firstToken })
        {
            var bad = (byte[])image.Clone();
            if (position == flags) bad[position] = 4;
            else Array.Clear(bad, position, 4);
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid function constraint accepted"); }
            catch (InvalidDataException) { }
        }
        Console.WriteLine("PASS type/method function categories, unchanged CLI flags, exact snapshot and invalid metadata rejection");
    }
}
