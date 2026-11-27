using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedWideCompactArrayChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var (element, load, store) in new[] {
            (PrimitiveType.Int64, (byte)0x96, (byte)0x9f),
            (PrimitiveType.UInt64, (byte)0x96, (byte)0x9f),
            (PrimitiveType.Single, (byte)0x98, (byte)0xa0),
            (PrimitiveType.Double, (byte)0x99, (byte)0xa1) })
        {
            var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
            var graph = new AssemblyBuilder(new("WideCompact" + element, new(1, 0, 0, 0)), core);
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            var array = main.DeclareLocal(SignatureType.ArrayOf(element));
            main.LoadConstant(1);
            main.NewArray(element);
            main.StoreLocal(array);
            bool wide = element is PrimitiveType.Int64 or PrimitiveType.UInt64;
            double[] floats = [1.25, 16777216.0, double.PositiveInfinity, double.NegativeInfinity, double.NaN];
            long[] integers = [long.MinValue, long.MaxValue, -1, 0, 42];
            main.LoadConstant(1);
            for (int i = 0; i < integers.Length; i++)
            {
                void Constant()
                {
                    if (wide) main.Emit(OpCode.Ldc_I8, integers[i]);
                    else if (element == PrimitiveType.Single) main.GetILGenerator().LoadConstant((float)floats[i]);
                    else main.GetILGenerator().LoadConstant(floats[i]);
                }
                main.LoadLocal(array);
                main.LoadConstant(0);
                Constant();
                main.StoreArrayElement(element);
                main.LoadLocal(array);
                main.LoadConstant(0);
                main.LoadArrayElement(element);
                Constant();
                main.Emit(OpCode.Ceq);
                if (!wide && double.IsNaN(floats[i]))
                {
                    main.LoadConstant(0);
                    main.Emit(OpCode.Ceq);
                }
                main.Emit(OpCode.And);
            }
            main.LoadConstant(42);
            main.Emit(OpCode.Mul);
            main.Return();
            foreach (var name in new[] { "Null", "Bounds" })
            {
                var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
                if (name == "Null") method.LoadDefault(SignatureType.ArrayOf(element));
                else { method.LoadConstant(0); method.NewArray(element); }
                method.LoadConstant(0);
                method.LoadArrayElement(element);
                method.Emit(OpCode.Pop);
                method.LoadConstant(42);
                method.Return();
            }
            var image = ExtendedCompactArrayChecks.Compact(graph.WriteExtendedCliAssembly(), out var count, load, store);
            if (count != 12) throw new Exception("unexpected array instruction count");
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("wide compact snapshot differs");
            var loaded = Assembly.Load(image);
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR wide compact differs: " + element);
            foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
            {
                try { loaded.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
                catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
            }
            File.WriteAllBytes(Path.Combine(output, element + ".dll"), image);
        }
        Console.WriteLine("PASS compact I8/R4/R8 storage, integer extremes, NaN/infinities, null/bounds and snapshots");
    }
}
