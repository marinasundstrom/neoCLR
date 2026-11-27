using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedMultipleConstraintChecks
{
    internal static void Run(string output, string? corePath = null)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = corePath is null ? new AssemblyIdentity(host.Name!, host.Version!)
            : AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(corePath)).Identity;
        var graph = new AssemblyBuilder(new("MultipleBounds", new(1, 0, 0, 0)), core);
        var first = graph.AddInterface("Example", "First");
        var second = graph.AddInterface("Example", "Second");
        var root = graph.AddClass("Example", "Root");
        var leaf = graph.AddClass("Example", "Leaf", root);
        leaf.AddInterfaceImplementation(first); leaf.AddInterfaceImplementation(second);
        var check = graph.AddFunction("Example", "Check", new(PrimitiveType.Int32, [], ["T"]));
        check.AddBaseTypeConstraint(0, root);
        check.AddInterfaceConstraint(0, first); check.AddInterfaceConstraint(0, second);
        check.LoadConstant(42); check.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        if (corePath is null) graph.EntryPoint = main;
        main.GetILGenerator().Call(check.MakeGenericInstance(leaf)); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (snapshot.MainModule.Functions.Single(m => m.Name == "Check").TypeConstraints.Count != 3 ||
            !snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("multiple bounds snapshot differs");
        if (corePath is null && !Equals(42, Assembly.Load(image).ManifestModule.GetMethod("Main")!.Invoke(null, null)))
            throw new Exception("multiple bounds .NET control differs");
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetTableMetadataOffset(TableIndex.GenericParamConstraint);
        if (metadata.GetTableRowCount(TableIndex.GenericParamConstraint) != 3) throw new Exception("expected three bounds");
        var duplicate = image.ToArray();
        duplicate.AsSpan(offset, 4).CopyTo(duplicate.AsSpan(offset + 4, 4));
        try { AssemblyDefinition.ReadExtendedCliAssembly(duplicate); throw new Exception("duplicate bound accepted"); }
        catch (InvalidDataException) { }
        var twoClasses = image.ToArray();
        int leafRow = MetadataTokens.GetRowNumber(metadata.TypeDefinitions.Single(h => metadata.GetString(metadata.GetTypeDefinition(h).Name) == "Leaf"));
        System.Buffers.Binary.BinaryPrimitives.WriteUInt16LittleEndian(twoClasses.AsSpan(offset + 6, 2), (ushort)(leafRow << 2));
        try { AssemblyDefinition.ReadExtendedCliAssembly(twoClasses); throw new Exception("multiple class bounds accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "MultipleClasses.dll"), twoClasses);
        var spec = metadata.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(1));
        var signature = metadata.GetBlobBytes(spec.Signature);
        if (signature.Length != 4 || signature[0] != 0x0a || signature[2] != 0x12) throw new Exception("unexpected MethodSpec signature");
        int specOffset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(spec.Signature);
        int rootRow = MetadataTokens.GetRowNumber(metadata.TypeDefinitions.Single(h => metadata.GetString(metadata.GetTypeDefinition(h).Name) == "Root"));
        var violated = image.ToArray(); violated[specOffset + 4] = checked((byte)(rootRow << 2));
        File.WriteAllBytes(Path.Combine(output, "Violated.dll"), violated);
        File.WriteAllBytes(Path.Combine(output, "MultipleBounds.dll"), image);
        File.WriteAllBytes(Path.Combine(output, "DuplicateBound.dll"), duplicate);
        Console.WriteLine("PASS multiple method bounds, .NET execution, exact snapshots and duplicate rejection");
    }
}
