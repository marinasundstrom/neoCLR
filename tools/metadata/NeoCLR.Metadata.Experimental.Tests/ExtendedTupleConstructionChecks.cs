using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTupleConstructionChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("TupleConstruction", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
        var pair = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Int32], ["left", "right"]);
        var nested = graph.CreateExperimentalTuple([PrimitiveType.Boolean, pair], ["enabled", "pair"]);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, [])).GetILGenerator();
        main.LoadConstant(7); main.LoadConstant(42); main.NewTuple(pair);
        main.LoadTupleElement(pair, 1); main.Return();
        var check = graph.AddFunction("Nested", new(PrimitiveType.Int32, [])).GetILGenerator();
        check.LoadConstant(1); check.LoadConstant(7); check.LoadConstant(42);
        check.NewTuple(pair); check.NewTuple(nested);
        check.LoadTupleElement(nested, 1); check.LoadTupleElement(pair, 1); check.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("tuple construction snapshot differs");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var ctor = md.MemberReferences.Select(md.GetMemberReference).First(m => md.GetString(m.Name) == ".ctor");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(ctor.Signature);
        if (image[offset] >= 128) throw new Exception("unexpected constructor blob length");
        var bad = image.ToArray();
        bad[offset + 1] = 0; // Static signature cannot be a tuple constructor.
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid tuple constructor accepted"); }
        catch (InvalidDataException) { }
        var mainDefinition = md.GetMethodDefinition(md.MethodDefinitions.First(h => md.GetString(md.GetMethodDefinition(h).Name) == "Main"));
        var section = pe.PEHeaders.SectionHeaders.Single(s => mainDefinition.RelativeVirtualAddress >= s.VirtualAddress && mainDefinition.RelativeVirtualAddress < s.VirtualAddress + s.VirtualSize);
        int bodyOffset = section.PointerToRawData + mainDefinition.RelativeVirtualAddress - section.VirtualAddress;
        int codeOffset = bodyOffset + ((image[bodyOffset] & 3) == 2 ? 1 : (image[bodyOffset + 1] >> 4) * 4);
        if (image[codeOffset + 10] != 0x73) throw new Exception("tuple construction must use newobj");
        var wrongCall = image.ToArray(); wrongCall[codeOffset + 10] = 0x28;
        File.WriteAllBytes(Path.Combine(output, "InvalidCall.dll"), wrongCall);
        File.WriteAllBytes(Path.Combine(output, "TupleConstruction.dll"), image);
        File.WriteAllBytes(Path.Combine(output, "InvalidConstructor.dll"), bad);
        Console.WriteLine("PASS tuple construction snapshots, nested elements, malformed constructor rejection");
    }
}
