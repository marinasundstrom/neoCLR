using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNativeIntegerChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("NativeIntegers", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var owner = graph.AddClass("Example", "Probes");
        foreach (var (name, conversion, expected) in new[] {
            ("SignExtend", OpCode.Conv_I, -1L),
            ("ZeroExtend", OpCode.Conv_U, IntPtr.Size == 8 ? (long)uint.MaxValue : -1L) })
        {
            var m = owner.AddMethod(name, new(PrimitiveType.Int32, []));
            m.LoadConstant(-1); m.Emit(conversion); m.Emit(OpCode.Conv_I8);
            m.GetILGenerator().Emit(OpCode.Ldc_I8, expected);
            m.Emit(OpCode.Ceq); m.LoadConstant(42); m.Multiply(); m.Return();
        }
        var truncation = owner.AddMethod("Truncate", new(PrimitiveType.Int32, []));
        truncation.GetILGenerator().Emit(OpCode.Ldc_I8, 4294967338L);
        truncation.Emit(OpCode.Conv_I); truncation.Emit(OpCode.Conv_I4); truncation.Return();
        foreach (var (name, op, left, right, expected) in new[] {
            ("Add", OpCode.Add, 40, 2, 42),
            ("Subtract", OpCode.Sub, 44, 2, 42),
            ("Multiply", OpCode.Mul, 21, 2, 42),
            ("Divide", OpCode.Div, -84, -2, 42),
            ("Remainder", OpCode.Rem, 127, 85, 42),
            ("DivideUnsigned", OpCode.Div_Un, -1, 1, -1),
            ("RemainderUnsigned", OpCode.Rem_Un, -1, 2, 1),
            ("And", OpCode.And, 42, 63, 42),
            ("Or", OpCode.Or, 40, 2, 42),
            ("Xor", OpCode.Xor, 43, 1, 42) })
        {
            var m = owner.AddMethod(name, new(PrimitiveType.Int32, []));
            m.LoadConstant(left); m.Emit(OpCode.Conv_I);
            m.LoadConstant(right); m.Emit(OpCode.Conv_I); m.Emit(op);
            m.LoadConstant(expected); m.Emit(OpCode.Conv_I); m.Emit(OpCode.Ceq);
            m.LoadConstant(42); m.Multiply(); m.Return();
        }
        foreach (var (name, op, input, count, expected) in new[] {
            ("Left", OpCode.Shl, 21, 1, 42),
            ("Right", OpCode.Shr, -84, 1, -42),
            ("RightUnsigned", OpCode.Shr_Un, -1, IntPtr.Size * 8 - 1, 1) })
        {
            var m = owner.AddMethod(name, new(PrimitiveType.Int32, []));
            m.LoadConstant(input); m.Emit(OpCode.Conv_I); m.LoadConstant(count); m.Emit(op);
            m.LoadConstant(expected); m.Emit(OpCode.Conv_I); m.Emit(OpCode.Ceq);
            m.LoadConstant(42); m.Multiply(); m.Return();
        }
        foreach (var (name, op, input, expected) in new[] {
            ("Negate", OpCode.Neg, -42, 42), ("Complement", OpCode.Not, -43, 42) })
        {
            var m = owner.AddMethod(name, new(PrimitiveType.Int32, []));
            m.LoadConstant(input); m.Emit(OpCode.Conv_I); m.Emit(op);
            m.LoadConstant(expected); m.Emit(OpCode.Conv_I); m.Emit(OpCode.Ceq);
            m.LoadConstant(42); m.Multiply(); m.Return();
        }
        var branch = owner.AddMethod("NativeBranch", new(PrimitiveType.Int32, []));
        var target = branch.DefineLabel();
        branch.LoadConstant(1); branch.Emit(OpCode.Conv_I); branch.Emit(OpCode.Brtrue, target);
        branch.LoadConstant(1); branch.Return(); branch.MarkLabel(target); branch.LoadConstant(42); branch.Return();
        var comparison = owner.AddMethod("NativeComparison", new(PrimitiveType.Int32, []));
        comparison.LoadConstant(-1); comparison.Emit(OpCode.Conv_I);
        comparison.LoadConstant(1); comparison.Emit(OpCode.Conv_I); comparison.Emit(OpCode.Cgt_Un);
        comparison.LoadConstant(42); comparison.Multiply(); comparison.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("native integer snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "NativeIntegers.dll"), image);
        foreach (var name in new[] { "SignExtend", "ZeroExtend", "Truncate", "Add", "Subtract", "Multiply", "Divide", "Remainder", "DivideUnsigned", "RemainderUnsigned", "And", "Or", "Xor", "Left", "Right", "RightUnsigned", "Negate", "Complement", "NativeBranch", "NativeComparison" })
            if ((int)Assembly.Load(image).GetType("Example.Probes")!.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR native integer control differs: " + name);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var add = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "Add");
        var body = pe.GetMethodBody(add.RelativeVirtualAddress).GetILBytes()!;
        var section = pe.PEHeaders.SectionHeaders.Single(s => add.RelativeVirtualAddress >= s.VirtualAddress && add.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + add.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var mixed = (byte[])image.Clone();
        mixed[raw + header + Array.IndexOf(body, (byte)0xd3)] = 0x6a;
        File.WriteAllBytes(Path.Combine(output, "MixedWidths.dll"), mixed);
        var bindings = new AssemblyBuilder(new("NativeBindings", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var kind in new[] { PrimitiveType.IntPtr, PrimitiveType.UIntPtr })
            bindings.AddValueType("System", kind.ToString()).SetNativePrimitive(kind);
        var bytes = bindings.WriteExtendedCliAssembly();
        var view = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        foreach (var kind in new[] { PrimitiveType.IntPtr, PrimitiveType.UIntPtr })
            if (view.MainModule.Types.Single(t => t.Name == kind.ToString()).NativePrimitive != kind)
                throw new Exception("native integer binding lost");
        File.WriteAllBytes(Path.Combine(output, "NativeBindings.dll"), bytes);
        Console.WriteLine("PASS native integer bindings, exact snapshot and CLR conversion controls");
    }
}
