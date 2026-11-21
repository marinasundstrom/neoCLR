using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedUnitBindingChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("UnitBinding", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var unit = graph.AddValueType("System", "Void"); unit.SetNativePrimitive(PrimitiveType.Void);
        SignatureType shape = unit;
        var callback = SignatureType.Function(new MethodSignature(shape, [shape]));
        var value = graph.AddFunction("Unit", new(shape, []));
        value.LoadDefault(shape); value.Return();
        var echo = graph.AddFunction("Echo", new(shape, [shape]));
        echo.LoadArgument(0); echo.Return();
        var owner = graph.AddClass("Example", "Box");
        var stored = owner.AddField("Value", shape, FieldVisibility.Public);
        var ctor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, [shape]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(stored); ctor.Return();
        var empty = graph.AddFunction("NoResult", new(PrimitiveType.Void, [])); empty.Return();
        var control = graph.AddFunction("Control", new(PrimitiveType.Int32, []));
        control.Call(value); control.Call(echo); control.NewObject(ctor); control.LoadField(stored); control.Emit(OpCode.Pop); control.LoadConstant(42); control.Return();
        var controlImage = graph.WriteExtendedCliAssembly();
        if ((int)Assembly.Load(controlImage).ManifestModule.GetMethod("Control")!.Invoke(null, null)! != 42)
            throw new Exception("CLR nominal unit control differs");
        File.WriteAllBytes(Path.Combine(output, "UnitControl.dll"), controlImage);
        var apply = graph.AddFunction("Apply", new(shape, [callback, shape]));
        apply.LoadArgument(0); apply.LoadArgument(1); apply.GetILGenerator().InvokeFunction(callback); apply.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().BindFunction(callback, echo); main.Call(value); main.Call(apply); main.Call(echo);
        main.NewObject(ctor); main.LoadField(stored); main.Emit(OpCode.Pop); main.LoadConstant(42); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var view = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!view.WriteExtendedCliAssembly().SequenceEqual(image) || view.MainModule.Types.Single(t => t.Name == "Void").NativePrimitive != PrimitiveType.Void)
            throw new Exception("unit binding snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "UnitBinding.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var method = md.MethodDefinitions.Select(md.GetMethodDefinition).Single(m => md.GetString(m.Name) == "Unit");
        var body = pe.GetMethodBody(method.RelativeVirtualAddress).GetILBytes()!;
        int load = -1;
        for (int i = 0; i + 3 < body.Length; i++) if (body[i] == 0xfe && body[i + 1] == 0x0c) load = i;
        if (load < 0) throw new Exception("missing unit local load");
        var section = pe.PEHeaders.SectionHeaders.Single(s => method.RelativeVirtualAddress >= s.VirtualAddress && method.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int raw = section.PointerToRawData + method.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[raw] & 3) == 2 ? 1 : (image[raw + 1] >> 4) * 4;
        var bad = (byte[])image.Clone(); Array.Clear(bad, raw + header + load, 4); bad[raw + header + load] = 0x14;
        File.WriteAllBytes(Path.Combine(output, "BadNull.dll"), bad);
        var badEntry = (byte[])image.Clone();
        var unitHandle = md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Unit");
        System.Buffers.Binary.BinaryPrimitives.WriteInt32LittleEndian(
            badEntry.AsSpan(pe.PEHeaders.CorHeaderStartOffset + 20, 4),
            System.Reflection.Metadata.Ecma335.MetadataTokens.GetToken(unitHandle));
        try
        {
            AssemblyDefinition.ReadExtendedCliAssembly(badEntry);
            throw new Exception("unit-valued CLI entry accepted");
        }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "BadEntry.dll"), badEntry);
        Console.WriteLine("PASS unit binding, value/no-result distinction, exact snapshot and CLR nominal control");
    }
}
