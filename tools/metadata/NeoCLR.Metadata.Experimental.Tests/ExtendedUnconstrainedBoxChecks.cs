using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedUnconstrainedBoxChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("UnconstrainedBoxes", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var t = SignatureType.MethodParameter(0);
        var roundtrip = graph.AddFunction("Roundtrip", new(t, [t], ["T"]));
        roundtrip.LoadArgument(0); roundtrip.Emit(OpCode.Box, t); roundtrip.Emit(OpCode.UnboxAny, t); roundtrip.Return();
        foreach (var (name, type) in new[] { ("Main", PrimitiveType.Int32), ("Boolean", PrimitiveType.Boolean), ("Floating", PrimitiveType.Double) })
        {
            var main = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            if (type == PrimitiveType.Boolean) main.Emit(OpCode.Ldc_Bool, true);
            else if (type == PrimitiveType.Double) main.GetILGenerator().LoadConstant(42.0);
            else main.LoadConstant(42);
            main.Call(roundtrip.MakeGenericInstance(type));
            if (type == PrimitiveType.Boolean)
            {
                var yes = main.DefineLabel(); main.Emit(OpCode.Brtrue, yes);
                main.LoadConstant(0); main.Return(); main.MarkLabel(yes); main.LoadConstant(42);
            }
            else if (type == PrimitiveType.Double) main.Emit(OpCode.Conv_I4);
            main.Return();
        }
        var choice = graph.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var enumMain = graph.AddFunction("Enum", new(PrimitiveType.Int32, []));
        enumMain.LoadConstant(42); enumMain.GetILGenerator().ConvertToEnum(choice);
        enumMain.Call(roundtrip.MakeGenericInstance(choice)); enumMain.GetILGenerator().ConvertFromEnum(choice); enumMain.Return();
        var scalar = graph.AddFunction("Scalar", new(PrimitiveType.Int32, []));
        scalar.LoadConstant(42); scalar.Emit(OpCode.Box, PrimitiveType.Int32); scalar.Emit(OpCode.UnboxAny, PrimitiveType.Int32); scalar.Return();
        var mismatch = graph.AddFunction("Mismatch", new(PrimitiveType.Int32, []));
        mismatch.LoadConstant(42); mismatch.Emit(OpCode.Box, PrimitiveType.Int32); mismatch.Emit(OpCode.UnboxAny, PrimitiveType.Int64); mismatch.Emit(OpCode.Conv_I4); mismatch.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("generic boxing snapshot lost");
        var loaded = Assembly.Load(image);
        foreach (var name in new[] { "Main", "Boolean", "Floating", "Scalar" })
            if ((int)loaded.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42) throw new Exception("CLR boxing differs");
        try { loaded.ManifestModule.GetMethod("Mismatch")!.Invoke(null, null); throw new Exception("wrong box admitted"); }
        catch (TargetInvocationException error) when (error.InnerException is InvalidCastException) { }
        var reference = new object();
        var referenceRoundtrip = loaded.ManifestModule.GetMethod("Roundtrip")!.MakeGenericMethod(typeof(object));
        if (!ReferenceEquals(reference, referenceRoundtrip.Invoke(null, new[] { reference })) ||
            referenceRoundtrip.Invoke(null, new object?[] { null }) is not null)
            throw new Exception("CLR reference boxing semantics differ");
        File.WriteAllBytes(Path.Combine(output, "UnconstrainedBoxes.dll"), image);
        Console.WriteLine("PASS unconstrained generic boxing, snapshots, CLR execution and exact-type mismatch");
    }
}
