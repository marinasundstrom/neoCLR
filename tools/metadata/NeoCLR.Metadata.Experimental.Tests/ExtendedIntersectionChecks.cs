using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedIntersectionChecks
{
    internal static void Run(string output, bool typeSpecs = false)
    {
        Directory.CreateDirectory(output);
        var library = new AssemblyBuilder(new("IntersectionLibrary", new Version(1, 0, 0, 0)), new("Core", new Version(1, 0, 0, 0)));
        var left = library.AddInterface("Example", "ILeft");
        var right = library.AddInterface("Example", "IRight");
        var input = library.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, left, right);
        var result = library.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, right, left);
        var echo = library.AddFunction("Example.Views", "Echo", new MethodSignature(result, [input]));
        if (typeSpecs)
        {
            echo.GetILGenerator().LoadTypeToken(input); echo.Emit(OpCode.Pop);
            echo.GetILGenerator().LoadTypeToken(input); echo.Emit(OpCode.Pop);
        }
        echo.LoadArgument(0);
        echo.Return();
        var image = library.Definition.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadAssembly(image);
        if (snapshot.MainModule.Types.Count != 2 || snapshot.MainModule.Types.Any(t => (t.Attributes & 0x20) == 0) ||
            !snapshot.MainModule.Functions.Single().TryGetSignature(out var signature) ||
            signature!.ReturnType != signature.ParameterTypes[0] ||
            signature.ReturnType.Composition?.Kind != ReferenceCompositionKind.Intersection)
            throw new Exception("intersection identity/interface declarations lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int signatureOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) +
            MetadataTokens.GetHeapOffset(md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1)).Signature);
        int typeOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.TypeDef) + md.GetTableRowSize(TableIndex.TypeDef);
        File.WriteAllBytes(Path.Combine(output, "intersection-library.dll"), image);
        File.WriteAllText(Path.Combine(output, "intersection-report.json"), JsonSerializer.Serialize(new { SignatureOffset = signatureOffset, TypeOffset = typeOffset }) + "\n");
        foreach (var change in new[] { (signatureOffset + 4, (byte)1), (signatureOffset + 5, (byte)8),
            (signatureOffset + 6, (byte)4), (typeOffset, (byte)1), (image.AsSpan().IndexOf("NXMD"u8) + 8, (byte)3) })
        {
            var bad = image.ToArray(); bad[change.Item1] = change.Item2;
            try { AssemblyDefinition.ReadAssembly(bad); } catch (InvalidDataException) { continue; }
            throw new Exception("invalid intersection/interface accepted");
        }
        var helper = left.AddMethod("Helper", 0);
        helper.LoadConstant(0);
        helper.Return();
        var helperImage = library.WriteExtendedCliAssembly();
        var helperSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(helperImage);
        var retained = helperSnapshot.MainModule.Types.Single(t => t.Name == "ILeft").Methods.Single();
        if (retained.Name != "Helper" || (retained.Attributes & 0x10) == 0 ||
            !helperSnapshot.WriteExtendedCliAssembly().SequenceEqual(helperImage))
            throw new Exception("static interface helper was not preserved");
        Console.WriteLine("PASS extended intersection signatures, empty interface TypeDefs, reordered identity, snapshot and malformed input");
    }
}
