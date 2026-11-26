using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedConstructedGenericMethodChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ConstructedMethodProvider", new(1, 0, 0, 0)), core);
        var ownerParameter = SignatureType.TypeParameter(0);
        var methodParameter = SignatureType.MethodParameter(0);
        var box = provider.AddGenericClass("Example", "Box", ["T"]);
        var ctor = box.AddConstructor([]); ctor.Return();
        var pick = box.AddMethod("Pick", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        pick.LoadArgument(0); pick.Return();
        var choose = box.AddMethod("Choose", new(methodParameter, [ownerParameter, methodParameter], ["U"]));
        choose.LoadArgument(1); choose.Return();
        var instance = box.AddInstanceMethod("Echo", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        instance.LoadArgument(1); instance.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var consumer = new AssemblyBuilder(new("ConstructedMethodConsumer", new(1, 0, 0, 0)), core);
        var source = loaded.MainModule.Types.Single(t => t.Name == "Box`1");
        ImportedMethodReference Import(string name) => consumer.ImportReference(source.Methods.Single(m => m.Name == name), core);
        var a = SignatureType.MethodParameter(0);
        var b = SignatureType.MethodParameter(1);
        foreach (var name in new[] { "Pick", "Choose", "Echo" })
        {
            var forward = consumer.AddFunction(name + "Forward", new(name == "Choose" ? b : a, [a, b], ["A", "B"]));
            if (name == "Echo") forward.NewObject(Import(".ctor").MakeConstructedReference([a]));
            forward.LoadArgument(0); forward.LoadArgument(1);
            forward.Call(Import(name).MakeConstructedReference([a], [b])); forward.Return();
            var entry = consumer.AddFunction(name, new(PrimitiveType.Int32, []));
            entry.LoadConstant(42); entry.GetILGenerator().LoadConstant(42.5);
            entry.Call(forward.MakeGenericInstance(PrimitiveType.Int32, PrimitiveType.Double));
            if (name == "Choose") entry.Emit(OpCode.Conv_I4);
            entry.Return();
        }
        var local = consumer.AddGenericClass("Example", "Local", ["T"]);
        var localPick = local.AddMethod("Pick", new(ownerParameter, [ownerParameter, methodParameter], ["U"]));
        localPick.LoadArgument(0); localPick.Return();
        var localForward = consumer.AddFunction("LocalForward", new(a, [a, b], ["A", "B"]));
        localForward.LoadArgument(0); localForward.LoadArgument(1);
        localForward.Call(localPick.MakeConstructedReference([a], [b])); localForward.Return();
        var localEntry = consumer.AddFunction("Local", new(PrimitiveType.Int32, []));
        localEntry.LoadConstant(42); localEntry.GetILGenerator().LoadConstant(42.5);
        localEntry.Call(localForward.MakeGenericInstance(PrimitiveType.Int32, PrimitiveType.Double)); localEntry.Return();
        var image = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("constructed generic snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var specs = Enumerable.Range(1, md.GetTableRowCount(TableIndex.MethodSpec)).Select(i => md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(i))).Where(s => s.Method.Kind == HandleKind.MemberReference).ToArray();
        if (specs.Length != 4 || specs.Any(s => md.GetMemberReference((MemberReferenceHandle)s.Method).Parent.Kind != HandleKind.TypeSpecification ||
            !md.GetBlobBytes(s.Signature).SequenceEqual(new byte[] { 0x0a, 1, 0x1e, 1 })))
            throw new Exception("constructed MethodSpec must preserve separate caller MVAR1");
        var forwardRow = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "PickForward"));
        var code = pe.GetMethodBody(forwardRow.RelativeVirtualAddress).GetILBytes()!;
        int callOffset = Array.IndexOf(code, (byte)0x28);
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
        File.WriteAllBytes(Path.Combine(output, "ConstructedMethodProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "ConstructedMethodConsumer.dll"), image);
        Console.WriteLine("PASS constructed generic owner/method scopes and snapshot");
    }
}
