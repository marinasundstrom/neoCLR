using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedArrayCastChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ArrayCasts", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var (name, element) in new[] {
            ("Main", (SignatureType)PrimitiveType.Int32),
            ("References", graph.CoreObjectType),
            ("Jagged", SignatureType.ArrayOf(PrimitiveType.Int32)) })
        {
            var array = SignatureType.ArrayOf(element);
            var probe = graph.AddFunction(name + "Probe", new(array, [graph.CoreObjectType]));
            probe.LoadArgument(0); probe.Emit(OpCode.Isinst, array); probe.Return();
            var cast = graph.AddFunction(name + "Cast", new(array, [graph.CoreObjectType]));
            cast.LoadArgument(0); cast.Emit(OpCode.Castclass, array); cast.Return();
            var bad = graph.AddFunction(name + "BadCast", new(PrimitiveType.Int32, []));
            bad.LoadConstant(1); bad.NewArray(PrimitiveType.Boolean);
            bad.Emit(OpCode.Castclass, graph.CoreObjectType); bad.Call(cast);
            bad.LoadArrayLength(); bad.Return();
            var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            var il = method.GetILGenerator();
            var saved = il.DeclareLocal(array);
            il.LoadConstant(1); il.NewArray(element); il.StoreLocal(saved);
            il.LoadLocal(saved); il.Emit(OpCode.Castclass, graph.CoreObjectType); il.Call(probe); il.Emit(OpCode.Castclass, graph.CoreObjectType); il.Call(cast); il.LoadLocal(saved); il.Emit(OpCode.Ceq);
            var ok = il.DefineLabel(); il.Emit(OpCode.Brtrue, ok);
            il.LoadConstant(0); il.Return();
            il.MarkLabel(ok); il.LoadConstant(42); il.Return();
            foreach (var suffix in new[] { "Null", "Mismatch" })
            {
                var check = graph.AddFunction(name + suffix, new(PrimitiveType.Int32, [])).GetILGenerator();
                if (suffix == "Null") check.LoadDefault(graph.CoreObjectType);
                else { check.LoadConstant(1); check.NewArray(PrimitiveType.Boolean); check.Emit(OpCode.Castclass, graph.CoreObjectType); }
                check.Call(probe); check.Emit(OpCode.Castclass, graph.CoreObjectType); check.Call(cast); check.LoadDefault(array); check.Emit(OpCode.Ceq);
                var done = check.DefineLabel(); check.Emit(OpCode.Brtrue, done);
                check.LoadConstant(0); check.Return();
                check.MarkLabel(done); check.LoadConstant(42); check.Return();
            }
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("array cast snapshot differs");
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var assembly = Assembly.Load(bytes);
            foreach (var name in new[] { "Main", "References", "Jagged" })
            {
                foreach (var suffix in new[] { "", "Null", "Mismatch" })
                    if (!Equals(assembly.ManifestModule.GetMethod(name + suffix)!.Invoke(null, null), 42))
                        throw new Exception("CLR array cast control differs");
                var cast = assembly.ManifestModule.GetMethod(name + "Cast")!;
                if (cast.Invoke(null, [null]) is not null) throw new Exception("null cast changed");
                try { cast.Invoke(null, [new bool[1]]); throw new Exception("mismatch accepted"); }
                catch (TargetInvocationException error) when (error.InnerException is InvalidCastException) { }
            }
        }
        File.WriteAllBytes(Path.Combine(output, "ArrayCasts.dll"), image);
        Console.WriteLine("PASS array casts: exact snapshots and CLR identity/null/mismatch/jagged controls");
    }
}
