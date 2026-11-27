using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental;

internal static class ExtendedTupleStoreChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("TupleStores", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var pair = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32], ["left", "right"]);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        graph.EntryPoint = main;
        var il = main.GetILGenerator();
        var original = il.DeclareLocal(pair);
        il.LoadConstant(40); il.LoadConstant(2); il.NewTuple(pair); il.StoreLocal(original);
        il.LoadLocal(original); il.LoadConstant(7); il.StoreTupleElement(pair, 1);
        il.LoadTupleElement(pair, 1);
        il.LoadLocal(original); il.LoadTupleElement(pair, 0); il.Add();
        il.LoadLocal(original); il.LoadTupleElement(pair, 1); il.Add();
        il.LoadConstant(7); il.Emit(OpCode.Sub); il.Return();
        var nested = graph.CreateExperimentalTuple([PrimitiveType.String, pair], ["name", "pair"]);
        il = graph.AddFunction("Nested", new(PrimitiveType.Int32, [])).GetILGenerator();
        il.Emit(OpCode.Ldstr, "original"); il.LoadConstant(0); il.LoadConstant(0); il.NewTuple(pair); il.NewTuple(nested);
        il.LoadConstant(20); il.LoadConstant(42); il.NewTuple(pair); il.StoreTupleElement(nested, 1);
        il.Emit(OpCode.Ldstr, "updated"); il.StoreTupleElement(nested, 0);
        il.LoadTupleElement(nested, 1); il.LoadTupleElement(pair, 1); il.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("tuple store snapshot differs");
        File.WriteAllBytes(Path.Combine(output, "TupleStores.dll"), image);
        File.WriteAllBytes(Path.Combine(output, "TupleStores.neox"), NativeModuleContainer.WriteBinary(graph.WriteNativeAssembly()));
        Console.WriteLine("PASS tuple store extended/native authoring and exact snapshots");
    }
}
