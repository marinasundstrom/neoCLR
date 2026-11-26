using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericValueReceiverChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("GenericValueProvider", new(1, 0, 0, 0)), core);
        var counter = provider.AddValueType("Example", "Counter");
        var field = counter.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = counter.AddConstructor([PrimitiveType.Int32]);
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
        var t = SignatureType.MethodParameter(0);
        var add = counter.AddInstanceMethod("Add", new(PrimitiveType.Int32, [PrimitiveType.Int32, t], ["T"]));
        add.LoadArgument(0); add.LoadArgument(0); add.LoadField(field); add.LoadArgument(1);
        add.Emit(OpCode.Add); add.StoreField(field);
        add.LoadArgument(0); add.LoadField(field); add.Return();
        var cell = provider.AddGenericValueType("Example", "Cell", ["T"]);
        var ownerParameter = SignatureType.TypeParameter(0);
        var pick = cell.AddInstanceMethod("Pick", new(ownerParameter, [ownerParameter, t], ["U"]));
        pick.LoadArgument(1); pick.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var consumer = new AssemblyBuilder(new("GenericValueConsumer", new(1, 0, 0, 0)), core);
        var source = snapshot.MainModule.Types.Single(type => type.Name == "Counter");
        var type = consumer.ImportReference(source, core);
        var importedCtor = consumer.ImportReference(source.Methods.Single(m => m.Name == ".ctor"), core);
        var importedAdd = consumer.ImportReference(source.Methods.Single(m => m.Name == "Add"), core);
        if (!importedAdd.RequiresManagedReceiver) throw new Exception("value receiver must remain managed-address based");
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(type);
        main.LoadConstant(40); main.NewObject(importedCtor); main.StoreLocal(local);
        main.LoadLocalAddress(local); main.LoadConstant(2); main.GetILGenerator().LoadConstant(42.5);
        main.Call(importedAdd.MakeGenericInstance(PrimitiveType.Double)); main.Emit(OpCode.Pop);
        main.LoadLocal(local); main.LoadField(consumer.ImportReference(source.Fields.Single(), core)); main.Return();
        var cellSource = snapshot.MainModule.Types.Single(type => type.Name == "Cell`1");
        var importedCell = consumer.ImportReference(cellSource, core);
        var importedPick = consumer.ImportReference(cellSource.Methods.Single(), core);
        var a = SignatureType.MethodParameter(0);
        var b = SignatureType.MethodParameter(1);
        var forward = consumer.AddFunction("Forward", new(a, [a, b], ["A", "B"]));
        var cellLocal = forward.DeclareLocal(importedCell.MakeGenericInstance(a));
        forward.LoadDefault(importedCell.MakeGenericInstance(a)); forward.StoreLocal(cellLocal);
        forward.LoadLocalAddress(cellLocal); forward.LoadArgument(0); forward.LoadArgument(1);
        forward.Call(importedPick.MakeConstructedReference([a], [b])); forward.Return();
        var generic = consumer.AddFunction("Generic", new(PrimitiveType.Int32, []));
        generic.LoadConstant(42); generic.GetILGenerator().LoadConstant(42.5);
        generic.Call(forward.MakeGenericInstance(PrimitiveType.Int32, PrimitiveType.Double)); generic.Return();
        var image = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("generic value receiver snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var mainRow = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Main"));
        var code = pe.GetMethodBody(mainRow.RelativeVirtualAddress).GetILBytes()!;
        int address = -1;
        for (int i = 0; i + 1 < code.Length; i++) if (code[i] == 0xfe && code[i + 1] == 0x0d) { address = i; break; }
        if (address < 0) throw new Exception("generic value call must take local address");
        var section = pe.PEHeaders.SectionHeaders.Single(s => mainRow.RelativeVirtualAddress >= s.VirtualAddress && mainRow.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int offset = section.PointerToRawData + mainRow.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[offset] & 3) == 2 ? 1 : (image[offset + 1] >> 4) * 4;
        var badReceiver = image.ToArray();
        badReceiver[offset + header + address + 1] = 0x0c; // ldloc instead of ldloca: same operand width.
        File.WriteAllBytes(Path.Combine(output, "ValueInsteadOfAddress.dll"), badReceiver);
        File.WriteAllBytes(Path.Combine(output, "GenericValueProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "GenericValueConsumer.dll"), image);
        Console.WriteLine("PASS generic value receiver mutation, constructed forwarding and snapshot");
    }
}
