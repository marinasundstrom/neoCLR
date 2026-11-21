using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedValueOperationChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ValueOperations", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var value = graph.AddValueType("System.Runtime", "Value"); value.SetNativePrimitive(PrimitiveType.Value);
        graph.AddValueType("System", "Int32").SetNativePrimitive(PrimitiveType.Int32);
        graph.AddValueType("System", "Double").SetNativePrimitive(PrimitiveType.Double);
        var t = SignatureType.MethodParameter(0);
        var pack = graph.AddFunction("Pack", new(value, [t], ["T"]));
        pack.LoadArgument(0); pack.Emit(OpCode.ValuePack, t); pack.Return();
        var unpack = graph.AddFunction("Unpack", new(t, [value], ["T"]));
        unpack.LoadArgument(0); unpack.Emit(OpCode.ValueUnpack, t); unpack.Return();
        var test = graph.AddFunction("Is", new(PrimitiveType.Boolean, [value], ["T"]));
        test.LoadArgument(0); test.Emit(OpCode.ValueIs, t); test.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.GetILGenerator().Call(pack.MakeGenericInstance(PrimitiveType.Int32));
        main.GetILGenerator().Call(unpack.MakeGenericInstance(PrimitiveType.Int32)); main.Return();
        var match = graph.AddFunction("Match", new(PrimitiveType.Int32, []));
        match.LoadConstant(42); match.GetILGenerator().Call(pack.MakeGenericInstance(PrimitiveType.Int32));
        match.GetILGenerator().Call(test.MakeGenericInstance(PrimitiveType.Int32));
        match.LoadConstant(42); match.Emit(OpCode.Mul); match.Return();
        var different = graph.AddFunction("Different", new(PrimitiveType.Int32, []));
        different.LoadConstant(42); different.GetILGenerator().Call(pack.MakeGenericInstance(PrimitiveType.Int32));
        different.GetILGenerator().Call(test.MakeGenericInstance(PrimitiveType.Double));
        different.LoadConstant(42); different.Emit(OpCode.Add); different.Return();
        var mismatch = graph.AddFunction("Mismatch", new(PrimitiveType.Int32, []));
        mismatch.LoadConstant(42); mismatch.GetILGenerator().Call(pack.MakeGenericInstance(PrimitiveType.Int32));
        mismatch.GetILGenerator().Call(unpack.MakeGenericInstance(PrimitiveType.Double)); mismatch.Emit(OpCode.Conv_I4); mismatch.Return();
        var tuple = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32]);
        var forward = graph.AddFunction("TupleForward", new(tuple, [tuple]));
        forward.LoadArgument(0); forward.GetILGenerator().Call(pack.MakeGenericInstance(tuple));
        forward.GetILGenerator().Call(unpack.MakeGenericInstance(tuple)); forward.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("Value operation snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ValueOperations.dll"), image);
        int extension = image.AsSpan().IndexOf("NXMD"u8);
        var missingFeature = (byte[])image.Clone(); missingFeature[extension + 9] &= 0xf7;
        File.WriteAllBytes(Path.Combine(output, "MissingFeature.dll"), missingFeature);
        Console.WriteLine("PASS Value operation encoding, generic operands and snapshots");
    }
}
