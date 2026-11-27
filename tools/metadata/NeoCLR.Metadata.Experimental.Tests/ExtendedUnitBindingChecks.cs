using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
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
        var consumer = new AssemblyBuilder(new("ImportedUnit", new(1, 0, 0, 0)), graph.CoreLibrary);
        var importedUnit = consumer.ImportReference(view.MainModule.Types.Single(t => t.Name == "Void"), graph.CoreLibrary);
        var importedEcho = consumer.AddFunction("ImportedEcho", new(importedUnit, [importedUnit]));
        importedEcho.LoadArgument(0);
        importedEcho.Return();
        var importedMain = consumer.AddFunction("ImportedMain", new(PrimitiveType.Int32, []));
        var importedValue = consumer.ImportReference(view.MainModule.Functions.Single(m => m.Name == "Unit"), graph.CoreLibrary);
        importedMain.Call(importedValue);
        importedMain.Call(importedEcho);
        importedMain.Emit(OpCode.Pop);
        importedMain.LoadDefault(importedUnit);
        importedMain.Call(importedEcho);
        importedMain.Emit(OpCode.Pop);
        var importedNoResult = consumer.ImportReference(view.MainModule.Functions.Single(m => m.Name == "NoResult"), graph.CoreLibrary);
        importedMain.Call(importedNoResult);
        importedMain.LoadConstant(42);
        importedMain.Return();
        var importedImage = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(importedImage).WriteExtendedCliAssembly().SequenceEqual(importedImage))
            throw new Exception("imported unit snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ImportedUnit.dll"), importedImage);
        using var importedPe = new PEReader(new MemoryStream(importedImage));
        var importedMetadata = importedPe.GetMetadataReader();
        var echoHandle = importedMetadata.MethodDefinitions.Single(h => importedMetadata.GetString(importedMetadata.GetMethodDefinition(h).Name) == "ImportedEcho");
        var echoSignature = importedMetadata.GetMethodDefinition(echoHandle).Signature;
        var signatureBytes = importedMetadata.GetBlobBytes(echoSignature);
        if (signatureBytes.Length != 6 || signatureBytes[2] != 0x11 || signatureBytes[4] != 0x11)
            throw new Exception("imported unit must use VALUETYPE signatures");
        int signatureOffset = importedPe.PEHeaders.MetadataStartOffset + importedMetadata.GetHeapMetadataOffset(System.Reflection.Metadata.Ecma335.HeapIndex.Blob)
            + System.Reflection.Metadata.Ecma335.MetadataTokens.GetHeapOffset(echoSignature) + 1;
        var wrongCategory = importedImage.ToArray();
        wrongCategory[signatureOffset + 2] = 0x12;
        wrongCategory[signatureOffset + 4] = 0x12;
        File.WriteAllBytes(Path.Combine(output, "ImportedUnitWrongCategory.dll"), wrongCategory);
        Console.WriteLine("PASS unit binding, value/no-result distinction, exact snapshot and CLR nominal control");
    }
}
