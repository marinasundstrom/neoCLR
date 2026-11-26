using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedProjectedBoxingChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ProjectedBoxing", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var projected = SignatureType.FunctionReturn(SignatureType.MethodParameter(0));
        var roundtrip = graph.AddFunction("Roundtrip", new(graph.CoreObjectType, [graph.CoreObjectType], ["T"]));
        roundtrip.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        roundtrip.LoadArgument(0);
        roundtrip.Emit(OpCode.UnboxAny, projected);
        roundtrip.Emit(OpCode.Box, projected);
        roundtrip.Return();
        var owner = graph.AddGenericClass("Example", "Projector", ["T"]);
        owner.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        var extract = owner.AddMethod("Extract", new(SignatureType.FunctionReturn(SignatureType.TypeParameter(0)), [graph.CoreObjectType]));
        extract.LoadArgument(0);
        extract.Emit(OpCode.UnboxAny, SignatureType.FunctionReturn(SignatureType.TypeParameter(0)));
        extract.Return();
        var item = graph.AddClass("Example", "Item");
        var ctor = item.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); ctor.Return();
        foreach (var name in new[] { "Main", "Owner", "Reference", "Null", "Mismatch" })
        {
            var il = graph.AddFunction(name, new(PrimitiveType.Int32, [])).GetILGenerator();
            var saved = il.DeclareLocal(graph.CoreObjectType);
            if (name == "Reference") { il.NewObject(ctor); il.Emit(OpCode.Castclass, graph.CoreObjectType); }
            else if (name == "Null") il.LoadDefault(graph.CoreObjectType);
            else { il.LoadConstant(42); il.Emit(OpCode.Box, PrimitiveType.Int32); }
            il.StoreLocal(saved); il.LoadLocal(saved);
            SignatureType result = name is "Reference" or "Null" ? item : name == "Mismatch" ? PrimitiveType.Boolean : PrimitiveType.Int32;
            var shape = SignatureType.Function(new(result, []));
            if (name == "Owner") { il.Call(extract.MakeConstructedReference([shape])); il.Return(); continue; }
            il.Call(roundtrip.MakeGenericInstance(shape));
            if (name is "Reference" or "Null")
            {
                il.LoadLocal(saved); il.Emit(OpCode.Ceq);
                var ok = il.DefineLabel(); il.Emit(OpCode.Brtrue, ok);
                il.LoadConstant(0); il.Return(); il.MarkLabel(ok); il.LoadConstant(42);
            }
            else il.Emit(OpCode.UnboxAny, PrimitiveType.Int32);
            il.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("projected boxing snapshot differs");
        File.WriteAllBytes(Path.Combine(output, "ProjectedBoxing.dll"), image);
        Console.WriteLine("PASS projected box/unbox authoring and immutable snapshot");
    }
}
