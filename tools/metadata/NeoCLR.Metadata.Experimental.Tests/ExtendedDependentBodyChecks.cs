using NeoCLR.Metadata.Experimental.Model;
using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedDependentBodyChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("DependentBody", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        var owner = graph.AddGenericClass("Example", "Forwarder", ["T"]);
        owner.SetSpecialConstraints(0, TypeParameterConstraints.FunctionType);
        var ctor = owner.AddConstructor([]); ctor.Return();
        var method = owner.AddInstanceMethod("Invoke", MethodSignature.InteropFunction(SignatureType.TypeParameter(0), graph.CoreObjectType));
        method.LoadArgument(1); method.LoadConstant(0); method.GetILGenerator().LoadArrayElement(graph.CoreObjectType); method.Return();
        var shape = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(ctor.MakeConstructedReference([shape]));
        main.LoadConstant(42); main.Call(method.MakeConstructedReference([shape])); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var definition = loaded.MainModule.Types.Single(t => t.Name == "Forwarder`1");
        if (!definition.Methods.Single(m => m.Name == "Invoke").TryGetSignature(out var signature) || signature is null) throw new Exception("signature missing");
        if (!signature.IsDependent || signature.FunctionType.TypeParameterIndex != 0 || signature.InteropObjectType is null)
            throw new Exception("dependent public signature or boxed transport lost");
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("dependent snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        uint methodToken = (uint)MetadataTokens.GetToken(metadata.MethodDefinitions.Single(h => metadata.GetString(metadata.GetMethodDefinition(h).Name) == "Invoke"));
        uint typeToken = (uint)(0x1b000000 | Enumerable.Range(1, metadata.GetTableRowCount(TableIndex.TypeSpec)).Single(i =>
            metadata.GetBlobBytes(metadata.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(i)).Signature).SequenceEqual(new byte[] { 0x13, 0 })));
        var record = new byte[12];
        BinaryPrimitives.WriteUInt32LittleEndian(record, methodToken);
        BinaryPrimitives.WriteUInt32LittleEndian(record.AsSpan(4), typeToken);
        BinaryPrimitives.WriteUInt32LittleEndian(record.AsSpan(8), 1);
        int offset = image.AsSpan().IndexOf(record);
        if (offset < 0) throw new Exception("dependent relationship absent");
        foreach (var (file, position, value) in new[] { ("InvalidMethod.dll", 0, 0x06000000u), ("InvalidType.dll", 4, 0x02000001u), ("InvalidMode.dll", 8, 2u), ("WrongAbi.dll", 8, 0u) })
        {
            var invalid = (byte[])image.Clone();
            BinaryPrimitives.WriteUInt32LittleEndian(invalid.AsSpan(offset + position), value);
            Reject(invalid); File.WriteAllBytes(Path.Combine(output, file), invalid);
        }
        var invoke = metadata.MemberReferences.Single(h => metadata.GetString(metadata.GetMemberReference(h).Name) == "Invoke");
        var memberSignature = metadata.GetBlobBytes(metadata.GetMemberReference(invoke).Signature);
        int memberOffset = image.AsSpan().IndexOf(memberSignature);
        if (memberSignature is not [0x20, 1, 8, 8] || memberOffset < 0) throw new Exception("unexpected typed member signature");
        var wrongCall = (byte[])image.Clone(); wrongCall[memberOffset + 3] = 2;
        Reject(wrongCall); File.WriteAllBytes(Path.Combine(output, "WrongCall.dll"), wrongCall);
        var missingFeature = (byte[])image.Clone();
        int extension = missingFeature.AsSpan().IndexOf("NXMD"u8);
        uint features = BinaryPrimitives.ReadUInt32LittleEndian(missingFeature.AsSpan(extension + 8));
        BinaryPrimitives.WriteUInt32LittleEndian(missingFeature.AsSpan(extension + 8), features & ~65536u);
        Reject(missingFeature); File.WriteAllBytes(Path.Combine(output, "MissingFeature.dll"), missingFeature);
        Console.WriteLine("PASS dependent boxed body and public signature snapshot");
    }
    private static void Reject(byte[] image)
    {
        try { AssemblyDefinition.ReadExtendedCliAssembly(image); }
        catch (InvalidDataException) { return; }
        throw new Exception("invalid dependent signature accepted");
    }
}
