using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedTupleReadChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("TupleReads", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var pair = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32], ["left", "right"]);
        var read = graph.AddFunction("Read", new(PrimitiveType.Int32, [pair]));
        read.LoadArgument(0);
        read.GetILGenerator().LoadTupleElement(pair, 1);
        read.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(pair);
        var il = main.GetILGenerator();
        il.LoadLocalAddress(local);
        il.Emit(OpCode.Initobj, pair);
        il.LoadLocal(local);
        il.Call(read);
        il.LoadConstant(42);
        il.Add();
        il.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Tuple field snapshot changed");
        var malformed = image.ToArray();
        var position = malformed.AsSpan().IndexOf("Item2\0"u8);
        if (position < 0) throw new Exception("missing tuple field name");
        malformed[position + 4] = (byte)'3';
        try
        {
            AssemblyDefinition.ReadExtendedCliAssembly(malformed);
            throw new Exception("invalid tuple position accepted");
        }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "TupleReads.dll"), image);
        Console.WriteLine("PASS tuple field authoring and snapshot roundtrip");
    }
}
