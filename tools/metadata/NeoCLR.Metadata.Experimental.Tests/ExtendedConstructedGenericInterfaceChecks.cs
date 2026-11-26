using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedConstructedGenericInterfaceChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ConstructedInterfaceProvider", new(1, 0, 0, 0)), core);
        var ownerParameter = SignatureType.TypeParameter(0);
        var methodParameter = SignatureType.MethodParameter(0);
        var contract = provider.AddGenericInterface("Example", "IBox", ["T"]);
        contract.AddInterfaceMethod("Pick", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        contract.AddInterfaceMethod("Choose", new(methodParameter, [ownerParameter, methodParameter], ["U"]));
        var box = provider.AddGenericClass("Example", "Box", ["T"]);
        box.AddInterfaceImplementation(contract.MakeGenericInstance(ownerParameter));
        var ctor = box.AddConstructor([]); ctor.Return();
        var pick = box.AddInstanceMethod("Pick", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        pick.LoadArgument(1); pick.Return();
        var choose = box.AddInstanceMethod("Choose", new(methodParameter, [ownerParameter, methodParameter], ["U"]));
        choose.LoadArgument(2); choose.Return();
        var create = provider.AddFunction("Create", new(contract.MakeGenericInstance(methodParameter), [], ["T"]));
        create.NewObject(ctor.MakeConstructedReference([methodParameter])); create.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var consumer = new AssemblyBuilder(new("ConstructedInterfaceConsumer", new(1, 0, 0, 0)), core);
        var source = loaded.MainModule.Types.Single(t => t.Name == "IBox`1");
        ImportedMethodReference Import(string name) => consumer.ImportReference(source.Methods.Single(m => m.Name == name), core);
        var importedType = consumer.ImportReference(source, core);
        var factory = consumer.ImportReference(loaded.MainModule.Functions.Single(), core);
        var a = SignatureType.MethodParameter(0);
        var b = SignatureType.MethodParameter(1);
        foreach (var name in new[] { "Pick", "Choose" })
        {
            var forward = consumer.AddFunction(name + "Forward", new(name == "Choose" ? b : a, [importedType.MakeGenericInstance(a), a, b], ["A", "B"]));
            forward.LoadArgument(0); forward.LoadArgument(1); forward.LoadArgument(2);
            forward.CallVirtual(Import(name).MakeConstructedReference([a], [b])); forward.Return();
            var entry = consumer.AddFunction(name, new(PrimitiveType.Int32, []));
            entry.Call(factory.MakeGenericInstance(PrimitiveType.Int32));
            entry.LoadConstant(42); entry.GetILGenerator().LoadConstant(42.5);
            entry.Call(forward.MakeGenericInstance(PrimitiveType.Int32, PrimitiveType.Double));
            if (name == "Choose") entry.Emit(OpCode.Conv_I4);
            entry.Return();
        }
        var local = consumer.AddGenericInterface("Example", "Local", ["T"]);
        var localPick = local.AddInterfaceMethod("Pick", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        var localBox = consumer.AddGenericClass("Example", "LocalBox", ["T"]);
        localBox.AddInterfaceImplementation(local.MakeGenericInstance(ownerParameter));
        var localCtor = localBox.AddConstructor([]); localCtor.Return();
        var localBody = localBox.AddInstanceMethod("Pick", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        localBody.LoadArgument(1); localBody.Return();
        var localEntry = consumer.AddFunction("Local", new(PrimitiveType.Int32, []));
        localEntry.NewObject(localCtor.MakeConstructedReference([PrimitiveType.Int32]));
        localEntry.LoadConstant(42); localEntry.GetILGenerator().LoadConstant(42.5);
        localEntry.CallVirtual(localPick.MakeConstructedReference([PrimitiveType.Int32], [PrimitiveType.Double])); localEntry.Return();
        var nullEntry = consumer.AddFunction("Null", new(PrimitiveType.Int32, []));
        nullEntry.LoadDefault(importedType.MakeGenericInstance(PrimitiveType.Int32));
        nullEntry.LoadConstant(42); nullEntry.GetILGenerator().LoadConstant(42.5);
        nullEntry.CallVirtual(Import("Pick").MakeConstructedReference([PrimitiveType.Int32], [PrimitiveType.Double])); nullEntry.Return();
        var image = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("constructed generic snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var specs = Enumerable.Range(1, md.GetTableRowCount(TableIndex.MethodSpec)).Select(i => md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(i))).Where(s => s.Method.Kind == HandleKind.MemberReference).ToArray();
        var constructedSpecs = specs.Where(s => md.GetString(md.GetMemberReference((MemberReferenceHandle)s.Method).Name) != "Create").ToArray();
        if (constructedSpecs.Length != 4 || constructedSpecs.Any(s => md.GetMemberReference((MemberReferenceHandle)s.Method).Parent.Kind != HandleKind.TypeSpecification) || constructedSpecs.Count(s => md.GetBlobBytes(s.Signature).SequenceEqual(new byte[] { 0x0a, 1, 0x1e, 1 })) != 2)
            throw new Exception("constructed interface MethodSpec lost caller method scope");
        var forwardRow = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "PickForward"));
        var code = pe.GetMethodBody(forwardRow.RelativeVirtualAddress).GetILBytes()!;
        int callOffset = Array.IndexOf(code, (byte)0x6f);
        var spec = md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle((int)(BitConverter.ToUInt32(code, callOffset + 1) & 0xffffff)));
        var section = pe.PEHeaders.SectionHeaders.Single(s => forwardRow.RelativeVirtualAddress >= s.VirtualAddress && forwardRow.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int offset = section.PointerToRawData + forwardRow.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[offset] & 3) == 2 ? 1 : (image[offset + 1] >> 4) * 4;
        var missing = image.ToArray();
        BitConverter.GetBytes(MetadataTokens.GetToken(spec.Method)).CopyTo(missing, offset + header + callOffset + 1);
        File.WriteAllBytes(Path.Combine(output, "MissingMethodSpec.dll"), missing);
        var wrongArity = image.ToArray();
        int blobOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(spec.Signature);
        wrongArity[blobOffset + 2] = 0;
        try { AssemblyDefinition.ReadExtendedCliAssembly(wrongArity); throw new Exception("incorrect constructed method arity accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongArity.dll"), wrongArity);
        File.WriteAllBytes(Path.Combine(output, "ConstructedInterfaceProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "ConstructedInterfaceConsumer.dll"), image);
        Console.WriteLine("PASS constructed generic interface dispatch and snapshot");
    }
}
