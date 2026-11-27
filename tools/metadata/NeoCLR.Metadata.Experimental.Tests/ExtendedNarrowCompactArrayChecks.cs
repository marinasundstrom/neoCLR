using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNarrowCompactArrayChecks
{
    internal static void Run(string output)
        => Run(output, [PrimitiveType.SByte, PrimitiveType.Byte, PrimitiveType.Int16, PrimitiveType.UInt16]);

    internal static void RunBoolean(string output)
        => Run(output, [PrimitiveType.Boolean]);

    private static void Run(string output, PrimitiveType[] elements)
    {
        Directory.CreateDirectory(output);
        foreach (var element in elements)
        foreach (bool signed in new[] { false, true })
        {
            bool small = element is PrimitiveType.SByte or PrimitiveType.Byte or PrimitiveType.Boolean;
            byte load = small ? (signed ? (byte)0x90 : (byte)0x91) : (signed ? (byte)0x92 : (byte)0x93);
            byte store = small ? (byte)0x9c : (byte)0x9d;
            var name = element + (signed ? "Signed" : "Unsigned");
            var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
            var graph = new AssemblyBuilder(new("Compact" + name, new(1, 0, 0, 0)), core);
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            var array = main.DeclareLocal(SignatureType.ArrayOf(element));
            main.LoadConstant(1);
            main.NewArray(element);
            main.StoreLocal(array);
            main.LoadConstant(1);
            int[] values = [int.MinValue, -65537, -1, 0, 127, 128, 255, 256, 32767, 32768, 65535, 65536, int.MaxValue];
            if (element == PrimitiveType.Boolean) values = [.. values, 2, 257, 511];
            foreach (int value in values)
            {
                main.LoadLocal(array);
                main.LoadConstant(0);
                main.LoadConstant(value);
                main.StoreArrayElement(element);
                main.LoadLocal(array);
                main.LoadConstant(0);
                main.LoadArrayElement(element);
                int expected = small ? (signed ? unchecked((sbyte)value) : unchecked((byte)value))
                    : (signed ? unchecked((short)value) : unchecked((ushort)value));
                main.LoadConstant(expected);
                main.Emit(OpCode.Ceq);
                main.Emit(OpCode.And);
            }
            main.LoadConstant(42);
            main.Emit(OpCode.Mul);
            main.Return();
            foreach (var methodName in new[] { "Null", "Bounds" })
            {
                var method = graph.AddFunction(methodName, new(PrimitiveType.Int32, []));
                if (methodName == "Null") method.LoadDefault(SignatureType.ArrayOf(element));
                else { method.LoadConstant(0); method.NewArray(element); }
                method.LoadConstant(0);
                method.LoadArrayElement(element);
                method.Return();
            }
            var image = ExtendedCompactArrayChecks.Compact(graph.WriteExtendedCliAssembly(), out var count, load, store);
            if (count != values.Length * 2 + 2) throw new Exception("narrow instruction count differs");
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("narrow snapshot differs");
            var loaded = Assembly.Load(image);
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR narrow array differs: " + name);
            foreach (var (methodName, error) in new[] { ("Null", typeof(NullReferenceException)), ("Bounds", typeof(IndexOutOfRangeException)) })
            {
                try { loaded.ManifestModule.GetMethod(methodName)!.Invoke(null, null); throw new Exception("expected " + error.Name); }
                catch (TargetInvocationException e) when (e.InnerException?.GetType() == error) { }
            }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), image);
        }
        Console.WriteLine("PASS compact narrow array controls, signed/unsigned extension, truncation, faults and snapshots");
    }
}
