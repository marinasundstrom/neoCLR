using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedWideIntegerChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("WideIntegers", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var owner = graph.AddClass("Example", "Probes");
        foreach (var (name, conversion, expected) in new[] {
            ("SignExtend", OpCode.Conv_I8, -1L),
            ("ZeroExtend", OpCode.Conv_U8, 4294967295L) })
        {
            var m = owner.AddMethod(name, new(PrimitiveType.Int32, []));
            m.LoadConstant(-1); m.Emit(conversion); m.GetILGenerator().Emit(OpCode.Ldc_I8, expected);
            m.Emit(OpCode.Ceq); m.LoadConstant(42); m.Multiply(); m.Return();
        }
        var shift = owner.AddMethod("Shift", new(PrimitiveType.Int32, []));
        shift.GetILGenerator().Emit(OpCode.Ldc_I8, -1L); shift.LoadConstant(63); shift.Emit(OpCode.Shr_Un);
        shift.GetILGenerator().Emit(OpCode.Ldc_I8, 1L); shift.Emit(OpCode.Ceq); shift.LoadConstant(42); shift.Multiply(); shift.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("wide integer image changed during snapshot round trip");
        File.WriteAllBytes(Path.Combine(output, "WideIntegers.dll"), image);
        var loaded = Assembly.Load(image);
        foreach (var name in new[] { "SignExtend", "ZeroExtend", "Shift" })
            if ((int)loaded.GetType("Example.Probes")!.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR wide integer result differs: " + name);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        foreach (var (name, method, opcode) in new[] { ("MixedWidths", "SignExtend", (byte)0x6a), ("WrongShiftCount", "Shift", (byte)0x20) })
        {
            var definition = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == method);
            var body = pe.GetMethodBody(definition.RelativeVirtualAddress).GetILBytes()!;
            var offset = Array.IndexOf(body, opcode);
            if (offset < 0) throw new Exception("missing mutation opcode");
            var section = pe.PEHeaders.SectionHeaders.Single(s => definition.RelativeVirtualAddress >= s.VirtualAddress && definition.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
            int raw = section.PointerToRawData + definition.RelativeVirtualAddress - section.VirtualAddress;
            int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
            var bad = (byte[])image.Clone();
            bad[raw + header + offset] = name == "MixedWidths" ? (byte)0 : (byte)0x14;
            if (name == "WrongShiftCount") Array.Clear(bad, raw + header + offset + 1, 4);
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var bindings = new AssemblyBuilder(new("WideBindings", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        foreach (var kind in new[] { PrimitiveType.Int64, PrimitiveType.UInt64 })
            bindings.AddValueType("System", kind.ToString()).SetNativePrimitive(kind);
        var bindingImage = bindings.WriteExtendedCliAssembly();
        var bindingView = AssemblyDefinition.ReadExtendedCliAssembly(bindingImage);
        foreach (var kind in new[] { PrimitiveType.Int64, PrimitiveType.UInt64 })
            if (bindingView.MainModule.Types.Single(t => t.Name == kind.ToString()).NativePrimitive != kind)
                throw new Exception("wide primitive binding lost");
        File.WriteAllBytes(Path.Combine(output, "WideBindings.dll"), bindingImage);
        Console.WriteLine("PASS I8 exact snapshot and .NET sign/zero extension and unsigned shift controls");
    }
}
