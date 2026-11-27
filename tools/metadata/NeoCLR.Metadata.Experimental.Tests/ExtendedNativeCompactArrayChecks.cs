using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNativeCompactArrayChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        foreach (var element in new[] { PrimitiveType.IntPtr, PrimitiveType.UIntPtr, PrimitiveType.UInt32 })
        {
            bool native = element != PrimitiveType.UInt32;
            var graph = new AssemblyBuilder(new("Compact" + element, new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            var array = main.DeclareLocal(SignatureType.ArrayOf(element));
            main.LoadConstant(1);
            main.NewArray(element);
            main.StoreLocal(array);
            main.LoadConstant(1);
            long[] values = native ? [long.MinValue, long.MaxValue, -1, 0, 4294967338L] : [0, int.MaxValue, 2147483648L, 4294967295L];
            foreach (long value in values)
            {
                main.LoadLocal(array);
                main.LoadConstant(0);
                main.Emit(OpCode.Ldc_I8, value);
                main.Emit(element == PrimitiveType.UIntPtr ? OpCode.Conv_U : native ? OpCode.Conv_I : OpCode.Conv_U4);
                main.StoreArrayElement(element);
                main.LoadLocal(array);
                main.LoadConstant(0);
                main.LoadArrayElement(element);
                main.Emit(native ? OpCode.Conv_I8 : OpCode.Conv_U8);
                long expected = native ? (IntPtr.Size == 8 ? value : (int)value) : value;
                main.Emit(OpCode.Ldc_I8, expected);
                main.Emit(OpCode.Ceq);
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
            var image = ExtendedCompactArrayChecks.Compact(graph.WriteExtendedCliAssembly(), out var count, native ? (byte)0x97 : (byte)0x95, native ? (byte)0x9b : (byte)0x9e);
            if (count != values.Length * 2 + 2) throw new Exception("native array operation count differs");
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("native compact snapshot differs");
            var loaded = Assembly.Load(image);
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR native array differs: " + element);
            foreach (var (name, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
            {
                try { loaded.ManifestModule.GetMethod(name)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
                catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
            }
            File.WriteAllBytes(Path.Combine(output, element + ".dll"), image);
        }
        Console.WriteLine("PASS native/U4 compact arrays, high bits, unsigned widening, faults and snapshots");
    }
}
