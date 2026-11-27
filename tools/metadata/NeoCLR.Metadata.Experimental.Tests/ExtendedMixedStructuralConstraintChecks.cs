using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedMixedStructuralConstraintChecks
{
    internal static void Run(string output, string? corePath = null)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = corePath is null ? new AssemblyIdentity(host.Name!, host.Version!)
            : AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(corePath)).Identity;
        var graph = new AssemblyBuilder(new("MixedContracts", new(1, 0, 0, 0)), core);
        var first = graph.AddInterface("Example", "First");
        var second = graph.AddInterface("Example", "Second");
        var root = graph.AddClass("Example", "Root");
        var leaf = graph.AddClass("Example", "Leaf", root);
        leaf.AddInterfaceImplementation(first);
        var right = graph.AddClass("Example", "RightOnly");
        right.AddInterfaceImplementation(second);
        var innerUnion = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, first, second);
        var innerIntersection = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, root, first);
        var all = graph.AddFunction("Example", "ReadAll", new(PrimitiveType.Int32, [], ["T"]));
        all.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Intersection, root, innerUnion);
        all.LoadConstant(21); all.Return();
        var either = graph.AddFunction("Example", "ReadEither", new(PrimitiveType.Int32, [], ["T"]));
        either.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Union, innerIntersection, second);
        either.LoadConstant(21); either.Return();
        foreach (var method in new[] { all, either })
        {
            try { method.MakeGenericInstance(root); throw new Exception("mixed bound admitted incomplete argument"); }
            catch (ArgumentException) { }
        }
        try { all.MakeGenericInstance(right); throw new Exception("intersection admitted second alone"); }
        catch (ArgumentException) { }
        var scalarUnion = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, PrimitiveType.Int32, PrimitiveType.Boolean);
        try { graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, root, scalarUnion); throw new Exception("nested scalar intersection admitted"); }
        catch (ArgumentException) { }
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().Call(all.MakeGenericInstance(leaf));
        main.GetILGenerator().Call(either.MakeGenericInstance(right));
        main.Emit(OpCode.Add); main.Return();
        graph.EntryPoint = main;
        File.WriteAllBytes(Path.Combine(output, "MixedContracts.neox"), NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(graph.WriteNativeAssembly()));
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var name in new[] { "ReadAll", "ReadEither" })
        {
            var shape = snapshot.MainModule.Functions.Single(m => m.Name == name).TypeConstraints.Single().Bound.Composition!;
            if (shape.Constituents.Count != 2 || shape.Constituents.Single(t => t.Composition is not null).Composition!.Kind == shape.Kind)
                throw new Exception("mixed grouping lost");
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("mixed snapshot differs");
        File.WriteAllBytes(Path.Combine(output, "MixedContracts.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var spec = metadata.GetMethodSpecification(MetadataTokens.MethodSpecificationHandle(1));
        var bytes = metadata.GetBlobBytes(spec.Signature);
        if (bytes.Length != 4 || bytes[2] != 0x12) throw new Exception("unexpected instantiation encoding");
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(spec.Signature);
        int rootRow = MetadataTokens.GetRowNumber(metadata.TypeDefinitions.Single(h => metadata.GetString(metadata.GetTypeDefinition(h).Name) == "Root"));
        var invalid = image.ToArray(); invalid[offset + 4] = checked((byte)(rootRow << 2));
        File.WriteAllBytes(Path.Combine(output, "Violated.dll"), invalid);
        var boundHandle = metadata.GetGenericParameterConstraint(MetadataTokens.GenericParameterConstraintHandle(1)).Type;
        var boundSignature = metadata.GetTypeSpecification((TypeSpecificationHandle)boundHandle).Signature;
        var boundBytes = metadata.GetBlobBytes(boundSignature);
        if (boundBytes.Length != 10 || boundBytes[0] != 0x52 || boundBytes[4] != 0x51)
            throw new Exception("unexpected nested intersection encoding");
        int boundOffset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(boundSignature);
        var scalarIntersection = image.ToArray();
        scalarIntersection[boundOffset] = 8;
        new byte[] { 0x52, 2, boundBytes[2], boundBytes[3], 0x51, 2, 8, 2 }.CopyTo(scalarIntersection, boundOffset + 1);
        try { AssemblyDefinition.ReadExtendedCliAssembly(scalarIntersection); throw new Exception("nested scalar intersection decoded"); }
        catch (InvalidDataException error) when (error.Message.Contains("intersection alternatives")) { }
        File.WriteAllBytes(Path.Combine(output, "ScalarIntersection.dll"), scalarIntersection);
        Console.WriteLine("PASS mixed structural grouping, exact snapshots and argument/shape rejection");
    }
}
