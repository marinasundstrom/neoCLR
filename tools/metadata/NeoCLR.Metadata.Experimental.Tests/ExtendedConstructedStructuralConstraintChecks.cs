using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedConstructedStructuralConstraintChecks
{
    private sealed class Resolver(AssemblyDefinition provider) : IAssemblyResolver
    {
        public AssemblyDefinition? Resolve(AssemblyIdentity identity) => identity.Equals(provider.Identity) ? provider : null;
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var provider = new AssemblyBuilder(new("ConstructedContracts", new(1, 0, 0, 0)), core);
        var first = provider.AddGenericInterface("Example", "First", ["T"]);
        var root = provider.AddClass("Example", "Root");
        var leaf = provider.AddClass("Example", "Leaf", root);
        leaf.AddInterfaceImplementation(first.MakeGenericInstance(PrimitiveType.Int32));
        var local = provider.AddFunction("Local", new(PrimitiveType.Int32, [], ["T"]));
        local.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Intersection, root, first.MakeGenericInstance(PrimitiveType.Int32));
        local.LoadConstant(42); local.Return();
        var image = provider.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), image);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var graph = new AssemblyBuilder(new("ConstructedConsumer", new(1, 0, 0, 0)), core);
        ImportedTypeReference Import(string name) => graph.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == name), core);
        var importedRoot = Import("Root");
        var importedFirst = Import("First`1").MakeGenericInstance(PrimitiveType.Int32);
        var importedLeaf = Import("Leaf");
        graph.DeclareClassBase(importedLeaf, importedRoot);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        graph.EntryPoint = main;
        foreach (var kind in new[] { ReferenceCompositionKind.Intersection, ReferenceCompositionKind.Union })
        {
            var method = graph.AddFunction(kind.ToString(), new(PrimitiveType.Int32, [], ["T"]));
            method.AddExperimentalStructuralConstraint(0, kind, importedRoot, importedFirst);
            method.LoadConstant(42); method.Return();
            main.GetILGenerator().Call(method.MakeGenericInstance(kind == ReferenceCompositionKind.Union ? importedRoot : importedLeaf));
            if (kind == ReferenceCompositionKind.Intersection) main.Emit(OpCode.Pop);
        }
        main.Return();
        var consumer = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(consumer);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(consumer)) throw new Exception("imported structural snapshot differs");
        foreach (var method in loaded.MainModule.Functions.Where(m => m.GenericArity == 1))
        {
            var bound = method.TypeConstraints.Single().Bound.Composition!;
            if (bound.Kind.ToString() != method.Name || bound.Constituents.Count != 2)
                throw new Exception("imported structural grouping lost");
            if (bound.Constituents.Single(p => p.ReferencedGenericInstance is not null).ReferencedGenericInstance!.TypeArguments.Single().Primitive != PrimitiveType.Int32)
                throw new Exception("constructed bound argument lost");
            foreach (var part in bound.Constituents)
                if (!(part.ReferencedType ?? part.ReferencedGenericInstance!.Definition).Resolve(new Resolver(snapshot)).Module.Assembly.Identity.Equals(provider.Identity))
                    throw new Exception("imported structural identity lost");
        }
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), consumer);
        var invalidProvider = new AssemblyBuilder(provider.Identity, core);
        invalidProvider.AddGenericValueType("Example", "First", ["T"]);
        invalidProvider.AddClass("Example", "Root");
        invalidProvider.AddClass("Example", "Leaf");
        var invalid = invalidProvider.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "ValueProvider.dll"), invalid);
        var imported = loaded.MainModule.Functions.Single(m => m.Name == "Intersection").TypeConstraints.Single().Bound.Composition!.Constituents.Single(p => p.ReferencedGenericInstance is not null);
        try { imported.ReferencedGenericInstance!.Definition.Resolve(new Resolver(AssemblyDefinition.ReadExtendedCliAssembly(invalid))); throw new Exception("value constituent accepted"); }
        catch (InvalidDataException) { }
        var unused = new AssemblyBuilder(new("UnusedConstructedBound", new(1, 0, 0, 0)), core);
        var unusedRoot = unused.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Root"), core);
        var unusedFirst = unused.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "First`1"), core).MakeGenericInstance(PrimitiveType.Int32);
        var constrained = unused.AddFunction("Unused", new(PrimitiveType.Int32, [], ["T"]));
        constrained.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Intersection, unusedRoot, unusedFirst);
        constrained.LoadConstant(42); constrained.Return();
        var entry = unused.AddFunction("Main", new(PrimitiveType.Int32, []));
        entry.LoadConstant(42); entry.Return(); unused.EntryPoint = entry;
        File.WriteAllBytes(Path.Combine(output, "UnusedConsumer.dll"), unused.WriteExtendedCliAssembly());
        var sealedProvider = new AssemblyBuilder(provider.Identity, core);
        sealedProvider.AddGenericInterface("Example", "First", ["T"]);
        sealedProvider.AddClass("Example", "Root").SetSealedClass();
        File.WriteAllBytes(Path.Combine(output, "SealedProvider.dll"), sealedProvider.WriteExtendedCliAssembly());
        using var pe = new System.Reflection.PortableExecutable.PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var implementation = metadata.GetInterfaceImplementation(System.Reflection.Metadata.Ecma335.MetadataTokens.InterfaceImplementationHandle(1));
        var signature = metadata.GetTypeSpecification((System.Reflection.Metadata.TypeSpecificationHandle)implementation.Interface).Signature;
        var bytes = metadata.GetBlobBytes(signature);
        if (bytes[^1] != 8) throw new Exception("expected Int32 construction argument");
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(System.Reflection.Metadata.Ecma335.HeapIndex.Blob)
            + System.Reflection.Metadata.Ecma335.MetadataTokens.GetHeapOffset(signature);
        var mismatch = image.ToArray(); mismatch[offset + bytes.Length] = 10;
        File.WriteAllBytes(Path.Combine(output, "WrongArgumentProvider.dll"), mismatch);
        var open = new AssemblyBuilder(new("OpenStructuralBound", new(1, 0, 0, 0)), core);
        var openContract = open.AddGenericInterface("Example", "Contract", ["T"]);
        var other = open.AddInterface("Example", "Other");
        var openMethod = open.AddFunction("Open", new(PrimitiveType.Int32, [], ["T"]));
        openMethod.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Intersection,
            openContract.MakeGenericInstance(SignatureType.MethodParameter(0)), other);
        openMethod.LoadConstant(42); openMethod.Return();
        try { open.WriteExtendedCliAssembly(); throw new Exception("open structural bound emitted"); }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS constructed structural constituents, exact snapshot and provider category rejection");
    }
}
