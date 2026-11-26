using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedGenericInterfaceChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("GenericInterfaceProvider", new(1, 0, 0, 0)), core);
        provider.AddClass("Example", "Anchor");
        var parameter = SignatureType.MethodParameter(0);
        var contract = provider.AddInterface("Example", "Echo");
        contract.AddInterfaceMethod("Apply", new(parameter, [parameter], ["T"]));
        var concrete = provider.AddClass("Example", "Identity");
        concrete.AddInterfaceImplementation(contract);
        var ctor = concrete.AddConstructor([]); ctor.Return();
        var echo = concrete.AddInstanceMethod("Apply", new(parameter, [parameter], ["T"]));
        echo.LoadArgument(1); echo.Return();
        var factory = provider.AddFunction("Create", new(contract, []));
        factory.NewObject(ctor); factory.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var consumer = new AssemblyBuilder(new("GenericInterfaceConsumer", new(1, 0, 0, 0)), core);
        var imported = consumer.ImportReference(loaded.MainModule.Types.Single(t => t.Name == "Echo").Methods.Single(), core);
        var create = consumer.ImportReference(loaded.MainModule.Functions.Single(), core);
        var importedType = consumer.ImportReference(loaded.MainModule.Types.Single(t => t.Name == "Echo"), core);
        var relay = consumer.AddFunction("Relay", new(parameter, [importedType, parameter], ["U"]));
        relay.LoadArgument(0); relay.LoadArgument(1); relay.Emit(OpCode.Callvirt, imported.MakeGenericInstance(parameter)); relay.Return();
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.Call(create); main.LoadConstant(42); main.Call(relay.MakeGenericInstance(PrimitiveType.Int32)); main.Return();
        var direct = consumer.AddFunction("Direct", new(PrimitiveType.Int32, []));
        direct.Call(create); direct.GetILGenerator().LoadConstant(42.5); direct.Emit(OpCode.Callvirt, imported.MakeGenericInstance(PrimitiveType.Double)); direct.Emit(OpCode.Conv_I4); direct.Return();
        var nullCall = consumer.AddFunction("Null", new(PrimitiveType.Int32, []));
        nullCall.LoadDefault(importedType); nullCall.LoadConstant(42);
        nullCall.Emit(OpCode.Callvirt, imported.MakeGenericInstance(PrimitiveType.Int32)); nullCall.Return();
        var image = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("imported generic snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var specs = Enumerable.Range(1, md.GetTableRowCount(TableIndex.MethodSpec)).Select(i => md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(i))).ToArray();
        if (specs.Count(s => s.Method.Kind == HandleKind.MemberReference) != 3 ||
            !specs.Any(s => s.Method.Kind == HandleKind.MemberReference && md.GetBlobBytes(s.Signature).SequenceEqual(new byte[] { 0x0a, 1, 0x1e, 0 })))
            throw new Exception("imported MethodSpec owner or forwarded MVAR lost");
        var member = md.MemberReferences.Select(md.GetMemberReference)
            .Single(m => md.GetString(m.Name) == "Apply");
        if (member.Parent.Kind != HandleKind.TypeReference ||
            !md.GetBlobBytes(member.Signature).SequenceEqual(new byte[] { 0x30, 1, 1, 0x1e, 0, 0x1e, 0 }))
            throw new Exception("generic interface import lost HASTHIS/GENERIC or MVAR signature");
        var directRow = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Direct"));
        var directCode = pe.GetMethodBody(directRow.RelativeVirtualAddress).GetILBytes()!;
        int callOffset = Array.IndexOf(directCode, (byte)0x6f);
        var spec = md.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle((int)(BitConverter.ToUInt32(directCode, callOffset + 1) & 0xffffff)));
        var section = pe.PEHeaders.SectionHeaders.Single(s => directRow.RelativeVirtualAddress >= s.VirtualAddress && directRow.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int bodyOffset = section.PointerToRawData + directRow.RelativeVirtualAddress - section.VirtualAddress;
        int header = (image[bodyOffset] & 3) == 2 ? 1 : (image[bodyOffset + 1] >> 4) * 4;
        var missing = image.ToArray();
        BitConverter.GetBytes(MetadataTokens.GetToken(spec.Method)).CopyTo(missing, bodyOffset + header + callOffset + 1);
        File.WriteAllBytes(Path.Combine(output, "MissingMethodSpec.dll"), missing);
        var arity = image.ToArray();
        int blobOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(spec.Signature);
        arity[blobOffset + 2] = 0;
        try { AssemblyDefinition.ReadExtendedCliAssembly(arity); throw new Exception("wrong imported arity accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "WrongArity.dll"), arity);
        File.WriteAllBytes(Path.Combine(output, "GenericInterfaceProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "GenericInterfaceConsumer.dll"), image);
        Console.WriteLine("PASS imported generic interface MemberRef/MethodSpec, forwarded MVAR and snapshot");
    }
}
