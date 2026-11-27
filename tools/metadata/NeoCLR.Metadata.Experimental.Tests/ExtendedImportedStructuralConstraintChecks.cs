using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;

internal static class ExtendedImportedStructuralConstraintChecks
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
        var provider = new AssemblyBuilder(new("StructuralContracts", new(1, 0, 0, 0)), core);
        var first = provider.AddInterface("Example", "First");
        var root = provider.AddClass("Example", "Root");
        var leaf = provider.AddClass("Example", "Leaf", root);
        leaf.AddInterfaceImplementation(first);
        var image = provider.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), image);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var graph = new AssemblyBuilder(new("StructuralConsumer", new(1, 0, 0, 0)), core);
        ImportedTypeReference Import(string name) => graph.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == name), core);
        var importedRoot = Import("Root");
        var importedFirst = Import("First");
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
            foreach (var part in bound.Constituents)
                if (!part.ReferencedType!.Resolve(new Resolver(snapshot)).Module.Assembly.Identity.Equals(provider.Identity))
                    throw new Exception("imported structural identity lost");
        }
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), consumer);
        var invalidProvider = new AssemblyBuilder(provider.Identity, core);
        invalidProvider.AddValueType("Example", "First");
        invalidProvider.AddClass("Example", "Root");
        invalidProvider.AddClass("Example", "Leaf");
        var invalid = invalidProvider.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "ValueProvider.dll"), invalid);
        var imported = loaded.MainModule.Functions.Single(m => m.Name == "Intersection").TypeConstraints.Single().Bound.Composition!.Constituents.Single(p => p.ReferencedType!.Name == "First");
        try { imported.ReferencedType!.Resolve(new Resolver(AssemblyDefinition.ReadExtendedCliAssembly(invalid))); throw new Exception("value constituent accepted"); }
        catch (InvalidDataException) { }
        var unused = new AssemblyBuilder(new("UnusedStructuralBound", new(1, 0, 0, 0)), core);
        var unusedRoot = unused.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Root"), core);
        var unusedFirst = unused.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "First"), core);
        var constrained = unused.AddFunction("Unused", new(PrimitiveType.Int32, [], ["T"]));
        constrained.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Intersection, unusedRoot, unusedFirst);
        constrained.LoadConstant(42); constrained.Return();
        var entry = unused.AddFunction("Main", new(PrimitiveType.Int32, []));
        entry.LoadConstant(42); entry.Return(); unused.EntryPoint = entry;
        File.WriteAllBytes(Path.Combine(output, "UnusedConsumer.dll"), unused.WriteExtendedCliAssembly());
        var sealedProvider = new AssemblyBuilder(provider.Identity, core);
        sealedProvider.AddInterface("Example", "First");
        sealedProvider.AddClass("Example", "Root").SetSealedClass();
        File.WriteAllBytes(Path.Combine(output, "SealedProvider.dll"), sealedProvider.WriteExtendedCliAssembly());
        Console.WriteLine("PASS scoped structural constituents, exact snapshot and provider category rejection");
    }
}
