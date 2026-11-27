using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedUnitBoxChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("UnitBoxes", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var unit = graph.AddValueType("System", "Void");
        unit.SetNativePrimitive(PrimitiveType.Void);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadDefault(unit); main.Emit(OpCode.Box, unit);
        main.Emit(OpCode.Isinst, unit); main.Emit(OpCode.UnboxAny, unit);
        main.Emit(OpCode.Pop); main.LoadConstant(42); main.Return();
        var identity = graph.AddFunction("Identity", new(PrimitiveType.Int32, []));
        identity.LoadDefault(unit); identity.Emit(OpCode.Box, unit);
        identity.LoadDefault(unit); identity.Emit(OpCode.Box, unit);
        identity.Emit(OpCode.Ceq);
        var distinct = identity.DefineLabel();
        identity.Emit(OpCode.Brfalse, distinct); identity.LoadConstant(0); identity.Return();
        identity.MarkLabel(distinct); identity.LoadConstant(42); identity.Return();
        var mismatch = graph.AddFunction("Mismatch", new(PrimitiveType.Int32, []));
        mismatch.LoadConstant(42); mismatch.Emit(OpCode.Box, PrimitiveType.Int32);
        mismatch.Emit(OpCode.UnboxAny, unit); mismatch.Emit(OpCode.Pop);
        mismatch.LoadConstant(42); mismatch.Return();
        var nullValue = graph.AddFunction("Null", new(PrimitiveType.Int32, []));
        nullValue.LoadDefault(graph.CoreObjectType); nullValue.Emit(OpCode.UnboxAny, unit);
        nullValue.Emit(OpCode.Pop); nullValue.LoadConstant(42); nullValue.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("unit box snapshot changed");
        var loaded = Assembly.Load(image);
        foreach (var name in new[] { "Main", "Identity" })
            if ((int)loaded.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR boxed fieldless value control failed");
        foreach (var (name, exception) in new[] { ("Mismatch", typeof(InvalidCastException)), ("Null", typeof(NullReferenceException)) })
        {
            try { loaded.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("invalid unbox accepted"); }
            catch (TargetInvocationException error) when (error.InnerException?.GetType() == exception) { }
        }
        File.WriteAllBytes(Path.Combine(output, "UnitBoxes.dll"), image);
        Console.WriteLine("PASS unit boxing, exact snapshot and CLR value-box controls");
    }
}
