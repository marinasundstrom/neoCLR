using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedDependentArityChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("DependentArities", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        var owner = graph.AddGenericClass("Example", "Constant", ["T"]);
        owner.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        var constructor = owner.AddConstructor([]);
        constructor.Return();
        var invoke = owner.AddInstanceMethod("Invoke", MethodSignature.InteropFunction(SignatureType.TypeParameter(0), graph.CoreObjectType));
        invoke.LoadConstant(42);
        invoke.Emit(OpCode.Box, PrimitiveType.Int32);
        invoke.Return();
        foreach (int arity in new[] { 0, 2 })
        {
            var shape = SignatureType.Function(new(PrimitiveType.Int32, Enumerable.Repeat<SignatureType>(PrimitiveType.Int32, arity)));
            var main = graph.AddFunction("Arity" + arity, new(PrimitiveType.Int32, []));
            main.NewObject(constructor.MakeConstructedReference([shape]));
            for (int i = 0; i < arity; i++)
                main.LoadConstant(i);
            main.Call(invoke.MakeConstructedReference([shape]));
            main.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("dependent arity snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "Arities.dll"), image);
        Console.WriteLine("PASS dependent zero/two-parameter call snapshots");
    }
}
