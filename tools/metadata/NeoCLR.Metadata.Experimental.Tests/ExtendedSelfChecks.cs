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
    internal static void RunInheritanceContracts()
    {
        var output = Path.Combine(Path.GetTempPath(), "neoclr-inheritance-" + Guid.NewGuid().ToString("N"));
        try { Run(output, true); } finally { if (Directory.Exists(output)) Directory.Delete(output, true); }
    }
    internal static void Run(string output, bool inheritance = false)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("SelfContracts", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var contract = graph.AddInterface("Example", "Factory");
        contract.AddInterfaceMethod("Create", new(SignatureType.Self, []), isStatic: true);
        contract.AddInterfaceMethod("Copy", new(SignatureType.Self, [SignatureType.Self]));
        var array = SignatureType.ArrayOf(SignatureType.Self);
        contract.AddInterfaceMethod("Many", new(array, [array]));
        if (inheritance)
        {
            var left = graph.AddInterface("Example", "Left"); left.AddBaseInterface(contract);
            var right = graph.AddInterface("Example", "Right"); right.AddBaseInterface(contract);
            var derived = graph.AddInterface("Example", "Derived");
            derived.AddBaseInterface(left); derived.AddBaseInterface(right);
        }
        var run = graph.AddFunction("Example", "Answer", new(PrimitiveType.Int32, []));
        run.LoadConstant(42); run.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("Self snapshot changed");
        var type = snapshot.MainModule.Types.Single(t => t.Name == "Factory");
        if (type.Methods.Count != 3 || snapshot.MainModule.Functions.Count != 1) throw new Exception("method ownership lost");
        var info = new MetadataLoadContext([snapshot]).Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == "Factory");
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
        int edges = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.InterfaceImpl);
        if (inheritance)
        {
            var derived = snapshot.MainModule.Types.Single(t => t.Name == "Derived");
            var derivedInfo = new MetadataLoadContext([snapshot]).Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == "Derived");
            if (derivedInfo.GetInterfaces().Count != 3 || derivedInfo.GetMethods().Count != 0)
                throw new Exception("inherited closure or declaration ownership lost");
            if (derived.Interfaces.Count != 2 || md.GetTableRowCount(TableIndex.InterfaceImpl) != 4)
                throw new Exception("interface edges lost");
            foreach (var (position, value) in new[] { (edges, (byte)1), (edges + 2, (byte)12), (edges + 2, (byte)20), (edges + 14, (byte)12), (edges + 2, (byte)9) })
            {
                var bad = (byte[])image.Clone(); bad[position] = value;
                try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid inheritance accepted"); }
                catch (InvalidDataException) { }
            }
        }
        File.WriteAllBytes(Path.Combine(output, "Contracts.dll"), image);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Blob = blob, GlobalBlob = globalBlob, Feature = feature, Method = methodOffset, Edges = edges }) + "\n");
        if (inheritance) Console.WriteLine("PASS standard InterfaceImpl diamond, transitive introspection and invalid owner/base/duplicate/cycle rejection");
        Console.WriteLine("PASS interface ownership, bodyless static/instance methods, Self/array signatures, introspection and invalid scope");
    }
}
