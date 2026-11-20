using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental.Introspection;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedSelfChecks
{
    internal static void RunContracts()
    {
        var output = Path.Combine(Path.GetTempPath(), "neoclr-self-" + Guid.NewGuid().ToString("N"));
        try { Run(output); } finally { if (Directory.Exists(output)) Directory.Delete(output, true); }
    }
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("SelfContracts", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var contract = graph.AddInterface("Example", "Factory");
        contract.AddInterfaceMethod("Create", new(SignatureType.Self, []), isStatic: true);
        contract.AddInterfaceMethod("Copy", new(SignatureType.Self, [SignatureType.Self]));
        var array = SignatureType.ArrayOf(SignatureType.Self);
        contract.AddInterfaceMethod("Many", new(array, [array]));
        var run = graph.AddFunction("Example", "Answer", new(PrimitiveType.Int32, []));
        run.LoadConstant(42); run.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("Self snapshot changed");
        var type = snapshot.MainModule.Types.Single();
        if (type.Methods.Count != 3 || snapshot.MainModule.Functions.Count != 1) throw new Exception("method ownership lost");
        var info = new MetadataLoadContext([snapshot]).Resolve(snapshot.Identity).GetTypes().Single();
        var create = info.GetMethods().Single(m => m.Name == "Create");
        if (create.ReturnType is not SelfTypeInfo self || !ReferenceEquals(self.DeclaringType, info)) throw new Exception("Self owner lost");
        foreach (var method in type.Methods)
            if ((method.Attributes & 0x400) == 0 || !method.TryGetSignature(out var sig) || !(sig!.ReturnType.IsSelf || sig.ReturnType.ArrayElement?.IsSelf == true))
                throw new Exception("abstract Self declaration lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var methodRow = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(2));
        if (methodRow.RelativeVirtualAddress != 0) throw new Exception("abstract method has body");
        var blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(methodRow.Signature);
        var answer = md.GetMethodDefinition(MetadataTokens.MethodDefinitionHandle(1));
        var globalBlob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(answer.Signature);
        var methodOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodDef) + md.GetTableRowSize(TableIndex.MethodDef);
        var feature = image.AsSpan().IndexOf("NXMD"u8) + 8;
        foreach (var (position, value) in new[] { (feature, (byte)(image[feature] & ~64)), (globalBlob + 3, (byte)0x54), (blob + 1, (byte)0x20), (methodOffset, (byte)1), (methodOffset + 7, (byte)1) })
        {
            var bad = (byte[])image.Clone(); bad[position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid Self ownership/feature accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "Contracts.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Blob = blob, GlobalBlob = globalBlob, Feature = feature, Method = methodOffset }) + "\n");
        Console.WriteLine("PASS interface ownership, bodyless static/instance methods, Self/array signatures, introspection and invalid scope");
    }
}
