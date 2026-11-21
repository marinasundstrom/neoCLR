using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedArithmeticChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ArithmeticContracts", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var owner = graph.AddClass("Example", "Numbers");
        foreach (var (name, op) in new[] { ("Add", OpCode.Add), ("Subtract", OpCode.Sub), ("Multiply", OpCode.Mul), ("Divide", OpCode.Div), ("Remainder", OpCode.Rem) })
        {
            var method = owner.AddMethod(name, new(PrimitiveType.Double, [PrimitiveType.Double, PrimitiveType.Double]));
            var il = method.GetILGenerator();
            il.LoadArgument(0);
            il.LoadArgument(1);
            il.Emit(op);
            il.Return();
        }
        var negate = owner.AddMethod("Negate", new(PrimitiveType.Double, [PrimitiveType.Double]));
        negate.GetILGenerator().LoadArgument(0);
        negate.Emit(OpCode.Neg);
        negate.Return();
        var mixed = owner.AddMethod("Mixed", new(PrimitiveType.Double, [PrimitiveType.Single, PrimitiveType.Double]));
        mixed.GetILGenerator().LoadArgument(0);
        mixed.GetILGenerator().LoadArgument(1);
        mixed.Emit(OpCode.Add);
        mixed.Return();
        var single = owner.AddMethod("Single", new(PrimitiveType.Single, [PrimitiveType.Single]));
        single.GetILGenerator().LoadArgument(0);
        single.GetILGenerator().LoadConstant(1.0f);
        single.Emit(OpCode.Add);
        single.Return();
        var singleRem = owner.AddMethod("SingleRemainder", new(PrimitiveType.Single, [PrimitiveType.Single, PrimitiveType.Single]));
        singleRem.GetILGenerator().LoadArgument(0);
        singleRem.GetILGenerator().LoadArgument(1);
        singleRem.Emit(OpCode.Rem);
        singleRem.Return();
        var main = owner.AddMethod("Main", new(PrimitiveType.Int32, []));
        var mainIl = main.GetILGenerator();
        var failed = mainIl.DefineLabel();
        var remainder = owner.Methods.Single(m => m.Name == "Remainder");
        foreach (var (left, right, expected) in new[] {
            (-10.0, 6.0, -4.0), (10.0, double.NegativeInfinity, 10.0),
            (double.MaxValue, BitConverter.Int64BitsToDouble(0x0010000000000000), 0.0),
            (BitConverter.Int64BitsToDouble(3), BitConverter.Int64BitsToDouble(2), double.Epsilon) })
        {
            mainIl.LoadConstant(left);
            mainIl.LoadConstant(right);
            mainIl.Call(remainder);
            mainIl.LoadConstant(expected);
            mainIl.Emit(OpCode.Ceq);
            mainIl.Emit(OpCode.Brfalse, failed);
        }
        mainIl.LoadConstant(1.5f);
        mainIl.LoadConstant(2.5);
        mainIl.Call(mixed);
        mainIl.LoadConstant(4.0);
        mainIl.Emit(OpCode.Ceq);
        mainIl.Emit(OpCode.Brfalse, failed);
        mainIl.LoadConstant(16777216.0f);
        mainIl.Call(single);
        mainIl.LoadConstant(16777216.0f);
        mainIl.Emit(OpCode.Ceq);
        mainIl.Emit(OpCode.Brfalse, failed);
        mainIl.LoadConstant(1.0);
        mainIl.LoadConstant(-0.0);
        mainIl.LoadConstant(2.0);
        mainIl.Call(remainder);
        mainIl.Divide();
        mainIl.LoadConstant(double.NegativeInfinity);
        mainIl.Emit(OpCode.Ceq);
        mainIl.Emit(OpCode.Brfalse, failed);
        mainIl.LoadConstant(-10.0f);
        mainIl.LoadConstant(6.0f);
        mainIl.Call(singleRem);
        mainIl.LoadConstant(-4.0f);
        mainIl.Emit(OpCode.Ceq);
        mainIl.Emit(OpCode.Brfalse, failed);
        mainIl.LoadConstant(42);
        mainIl.Return();
        mainIl.MarkLabel(failed);
        mainIl.LoadConstant(1);
        mainIl.Return();
        var image = graph.WriteExtendedCliAssembly();
        var clr = Assembly.Load(graph.Write()).GetType("Example.Numbers")!;
        double Run(string name, params object[] args) => (double)clr.GetMethod(name)!.Invoke(null, args)!;
        if ((int)clr.GetMethod("Main")!.Invoke(null, null)! != 42 || Run("Add", 10.0, 6.0) != 16 || Run("Subtract", 10.0, 6.0) != 4 ||
            Run("Multiply", 10.0, 6.0) != 60 || Run("Divide", 10.0, 2.0) != 5 ||
            Run("Remainder", -10.0, 6.0) != -4 || Run("Mixed", 1.5f, 2.5) != 4 ||
            Run("Divide", 1.0, -0.0) != double.NegativeInfinity ||
            !double.IsNaN(Run("Remainder", 1.0, 0.0)) ||
            !double.IsNaN(Run("Remainder", double.PositiveInfinity, 2.0)) ||
            Run("Remainder", 10.0, double.NegativeInfinity) != 10 ||
            BitConverter.DoubleToInt64Bits(Run("Negate", 0.0)) != long.MinValue ||
            (float)clr.GetMethod("Single")!.Invoke(null, [16777216.0f])! != 16777216.0f)
            throw new Exception("CLR arithmetic contract differs");
        File.WriteAllBytes(Path.Combine(output, "ArithmeticContracts.dll"), image);
        // Legacy NEOX preserves explicit Single stack values rather than CLI F widening.
        var native = new AssemblyBuilder(new("SingleRemainderContracts", new(1, 0, 0, 0)), graph.CoreLibrary);
        var nativeMain = native.AddFunction("Main");
        var nativeIl = nativeMain.GetILGenerator();
        var nativeFailed = nativeIl.DefineLabel();
        nativeIl.LoadConstant(-10.0f);
        nativeIl.LoadConstant(6.0f);
        nativeIl.Emit(OpCode.Rem);
        nativeIl.LoadConstant(-4.0f);
        nativeIl.Emit(OpCode.Ceq);
        nativeIl.Emit(OpCode.Brfalse, nativeFailed);
        nativeIl.LoadConstant(42);
        nativeIl.Return();
        nativeIl.MarkLabel(nativeFailed);
        nativeIl.LoadConstant(1);
        nativeIl.Return();
        File.WriteAllBytes(Path.Combine(output, "ArithmeticContracts.neox"), NeoCLR.Metadata.Experimental.RuntimeAssemblyContainer.WriteBinary(native));
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var rva = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).RelativeVirtualAddress;
        var section = pe.PEHeaders.SectionHeaders.Single(s => rva >= s.VirtualAddress && rva < s.VirtualAddress + s.SizeOfRawData);
        int body = section.PointerToRawData + rva - section.VirtualAddress;
        int header = (image[body] & 3) == 2 ? 1 : (image[body + 1] >> 4) * 4;
        var ilBytes = pe.GetMethodBody(rva).GetILBytes()!;
        int add = Array.IndexOf(ilBytes, (byte)0x58);
        if (add < 0) throw new Exception("missing add");
        foreach (var (name, opcode) in new[] { ("FloatShift", (byte)0x62), ("FloatNot", (byte)0x66) })
        {
            var bad = (byte[])image.Clone();
            bad[body + header + add] = opcode;
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var mixedInteger = (byte[])image.Clone();
        // Replace the first argument load with ldc.i4.0 and padding nops.
        int argumentSize = ilBytes[0] == 0x02 ? 1 : ilBytes[0] == 0x0e ? 2 :
            ilBytes[0] == 0xfe && ilBytes[1] == 0x09 ? 4 : throw new Exception("expected ldarg.0");
        Array.Clear(mixedInteger, body + header, argumentSize);
        mixedInteger[body + header] = 0x16;
        File.WriteAllBytes(Path.Combine(output, "MixedInteger.dll"), mixedInteger);
        Console.WriteLine("PASS floating arithmetic authoring and CLR comparison; wrote malformed operand fixtures");
    }
}
