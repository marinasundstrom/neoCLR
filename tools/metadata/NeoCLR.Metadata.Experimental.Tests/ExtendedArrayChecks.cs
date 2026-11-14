using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedArrayChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var assembly = new AssemblyBuilder(new("ArrayLibrary", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var vector = SignatureType.ArrayOf(PrimitiveType.Int32);
        var jagged = SignatureType.ArrayOf(vector);
        var tuple = SignatureType.ArrayOf(assembly.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Boolean], ["values", "enabled"]));
        foreach (var (name, type) in new[] { ("Echo", vector), ("EchoJagged", jagged), ("EchoTuple", tuple) })
        {
            var method = assembly.AddFunction("Example.Arrays", name, new MethodSignature(type, [type]));
            method.SetParameterName(0, "value");
            method.GetILGenerator().LoadTypeToken(type); method.Emit(OpCode.Pop);
            method.GetILGenerator().LoadTypeToken(type); method.Emit(OpCode.Pop);
            method.LoadArgument(0); method.Return();
        }
        var image = assembly.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadAssembly(image);
        var specs = snapshot.MainModule.TypeSpecifications.ToArray();
        if (specs.Length != 3) throw new Exception("array TypeSpec deduplication failed");
        for (int i = 0; i < 3; i++)
        {
            if (!snapshot.MainModule.Functions[i].TryGetSignature(out var signature) ||
                signature!.ReturnType != signature.ParameterTypes[0] || specs[i].Signature != signature.ReturnType ||
                signature.ReturnType.ArrayElement is null) throw new Exception("array signature identity lost");
        }
        if (specs[1].Signature.ArrayElement?.ArrayElement?.Primitive != PrimitiveType.Int32 ||
            specs[2].Signature.ArrayElement?.Tuple?.ElementNames[0] != "values") throw new Exception("nested array shape lost");
        File.WriteAllBytes(Path.Combine(output, "array-library.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) +
            MetadataTokens.GetHeapOffset(md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature);
        // An ordinary vector TypeSpec is exactly SZARRAY I4, with no neoCLR opcode.
        var raw = md.GetBlobBytes(md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature);
        if (!raw.SequenceEqual(new byte[] { 0x1d, 8 })) throw new Exception("nonstandard vector encoding");
        File.WriteAllText(Path.Combine(output, "array-report.json"), JsonSerializer.Serialize(new { BlobOffset = blob }) + "\n");
        foreach (var (offset, value) in new[] { (blob + 1, (byte)0x14), (blob + 2, (byte)1), (blob + 2, (byte)0x1d) })
        {
            var bad = image.ToArray(); bad[offset] = value;
            try { AssemblyDefinition.ReadAssembly(bad); } catch (InvalidDataException) { continue; }
            throw new Exception("invalid or unsupported array accepted");
        }
        Console.WriteLine("PASS standard SZARRAY signatures, jagged/tuple nesting, TypeSpec identity and malformed arrays");
    }
}
