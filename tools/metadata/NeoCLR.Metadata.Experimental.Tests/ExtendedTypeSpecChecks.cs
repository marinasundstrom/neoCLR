using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTypeSpecChecks
{
    internal static void Run(string output)
    {
        ExtendedCliChecks.Run(output, true);
        ExtendedUnionChecks.Run(output, true);
        ExtendedIntersectionChecks.Run(output, true);
        foreach (var name in new[] { "tuple", "union", "intersection" })
        {
            var image = File.ReadAllBytes(Path.Combine(output, name + "-library.dll"));
            var snapshot = AssemblyDefinition.ReadAssembly(image);
            var spec = snapshot.MainModule.TypeSpecifications.Single();
            var echo = snapshot.MainModule.Functions.First();
            if (!echo.TryGetSignature(out var signature) || spec.Signature != signature!.ParameterTypes[0] ||
                spec.MetadataToken != 0x1b000001 || snapshot.MainModule.GetTypeSpecification(spec.MetadataToken) != spec ||
                snapshot.MainModule.GetTypeSpecification(0x02000001) is not null || snapshot.MainModule.GetTypeSpecification(0x1b000002) is not null)
                throw new Exception("TypeSpec view differs from inline signature");
            if (name == "tuple" && spec.Signature.Tuple?.ElementNames[0] != "data") throw new Exception("TypeSpec tuple names lost");
            using var pe = new PEReader(new MemoryStream(image));
            var md = pe.GetMetadataReader();
            int row = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.TypeSpec);
            int blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) +
                MetadataTokens.GetHeapOffset(md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature);
            var method = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
            int rva = method.RelativeVirtualAddress;
            var section = pe.PEHeaders.SectionHeaders.Single(s => rva >= s.VirtualAddress && rva < s.VirtualAddress + s.VirtualSize);
            int body = section.PointerToRawData + rva - section.VirtualAddress;
            int code = body + ((image[body] & 3) == 2 ? 1 : (image[body + 1] >> 4) * 4);
            File.WriteAllText(Path.Combine(output, name + "-typespec-report.json"), JsonSerializer.Serialize(new { RowOffset = row, BlobOffset = blob, CodeOffset = code }) + "\n");
            foreach (var change in new[] { (row, (byte)0), (blob + 1, (byte)1), (blob + 2, (byte)0) })
            {
                var bad = image.ToArray(); bad[change.Item1] = change.Item2;
                try { AssemblyDefinition.ReadAssembly(bad); } catch (InvalidDataException) { continue; }
                throw new Exception("invalid TypeSpec accepted");
            }
        }
        Console.WriteLine("PASS TypeSpec views, shared inline identity, repeated-token deduplication and malformed blobs");
    }
}
