using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedLocalChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var assembly = new AssemblyBuilder(new("LocalLibrary", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var answer = assembly.AddFunction("Answer");
        var slot = answer.DeclareInt32Local();
        answer.LoadConstant(42); answer.StoreLocal(slot); answer.LoadLocal(slot); answer.Return();
        var tuple = assembly.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32]);
        foreach (var (name, type) in new[] { ("Tuple", tuple), ("Array", SignatureType.ArrayOf(PrimitiveType.Int32)) })
        {
            var method = assembly.AddFunction(name, new MethodSignature(type, [type]));
            var local = method.DeclareLocal(type);
            method.LoadArgument(0); method.StoreLocal(local); method.LoadLocal(local); method.Return();
        }
        var image = assembly.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("local snapshot lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        if (md.GetTableRowCount(TableIndex.StandAloneSig) != 3) throw new Exception("missing local signatures");
        var methodDef = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
        var body = pe.GetMethodBody(methodDef.RelativeVirtualAddress);
        if (body.LocalVariablesInitialized || body.LocalSignature.IsNil ||
            !md.GetBlobBytes(md.GetStandaloneSignature(body.LocalSignature).Signature).SequenceEqual(new byte[] { 7, 1, 8 }))
            throw new Exception("incorrect LOCAL_SIG or initialization policy");
        var section = pe.PEHeaders.SectionHeaders.Single(s => methodDef.RelativeVirtualAddress >= s.VirtualAddress && methodDef.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int bodyOffset = section.PointerToRawData + methodDef.RelativeVirtualAddress - section.VirtualAddress;
        int code = bodyOffset + (image[bodyOffset + 1] >> 4) * 4;
        int blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(md.GetStandaloneSignature(body.LocalSignature).Signature);
        File.WriteAllBytes(Path.Combine(output, "local-library.dll"), image);
        File.WriteAllText(Path.Combine(output, "local-report.json"), JsonSerializer.Serialize(new { BodyOffset = bodyOffset, BlobOffset = blob, CodeOffset = code }) + "\n");
        foreach (var (offset, value) in new[] { (blob + 1, (byte)0), (blob + 2, (byte)2), (blob + 3, (byte)1) })
        {
            var bad = image.ToArray(); bad[offset] = value; Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(bad));
        }
        foreach (uint token in new[] { 0x1100ffffu, 0x02000001u })
        {
            var badToken = image.ToArray(); BinaryPrimitives.WriteUInt32LittleEndian(badToken.AsSpan(bodyOffset + 8), token);
            Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(badToken));
        }
        answer.ClearBody(); answer.LoadLocal(slot); answer.Return();
        Reject(() => assembly.WriteExtendedCliAssembly());
        Console.WriteLine("PASS scalar/tuple/vector LOCAL_SIG persistence, snapshot, invalid metadata and unassigned-local rejection");
    }
    private static void Reject(Action action)
    {
        try { action(); } catch (InvalidDataException) { return; }
        throw new Exception("expected invalid metadata/body rejection");
    }
}
