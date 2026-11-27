using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedNominalConstraintChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("NominalConstraints", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var root = graph.AddClass("Example", "Root");
        var contract = graph.AddInterface("Example", "Contract");
        var leaf = graph.AddClass("Example", "Leaf", root);
        leaf.AddInterfaceImplementation(contract);
        var unrelated = graph.AddClass("Example", "Unrelated");
        foreach (var (name, bound) in new[] { ("ClassBound", root), ("InterfaceBound", contract) })
        {
            var owner = graph.AddGenericClass("Example", name, ["T"]);
            owner.AddBaseTypeConstraint(0, bound);
            var read = owner.AddMethod("Read", new(PrimitiveType.Int32, []));
            read.LoadConstant(42); read.Return();
            var entry = graph.AddFunction(name + "Main", new(PrimitiveType.Int32, []));
            entry.Call(read.MakeConstructedReference([leaf])); entry.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var importing = new AssemblyBuilder(new("InspectBounds", new(1, 0, 0, 0)), graph.CoreLibrary);
        var context = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([snapshot]);
        foreach (var (name, boundName) in new[] { ("ClassBound`1", "Root"), ("InterfaceBound`1", "Contract") })
        {
            var parameter = (NeoCLR.Metadata.Experimental.Introspection.GenericParameterTypeInfo)
                context.Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == name)
                    .GetGenericArguments().Single();
            if (parameter.GetTypeConstraints().Single().DisplayName != "Example." + boundName)
                throw new Exception("introspection lost the declared nominal constraint");
            var imported = importing.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == name), graph.CoreLibrary);
            if (imported.TypeConstraints[0].ImportedType?.Name != boundName) throw new Exception("loaded nominal bound lost");
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("constraint snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "ClassBound", "InterfaceBound" })
        {
            if ((int)cli.ManifestModule.GetMethod(name + "Main")!.Invoke(null, null)! != 42) throw new Exception("CLR constrained call differs");
            try { cli.GetType("Example." + name + "`1")!.MakeGenericType(cli.GetType("Example.Unrelated")!); throw new Exception("invalid CLR argument admitted"); }
            catch (ArgumentException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "NominalConstraints.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParamConstraint);
        foreach (var (name, position, value) in new[] { ("WrongOwner", 0, (byte)0), ("WrongTarget", 2, (byte)4), ("DuplicateOwner", 4, (byte)1), ("Violated", 2, (byte)20) })
        {
            var bad = (byte[])image.Clone(); bad[offset + position] = value;
            if (name == "DuplicateOwner") bad[offset + 6] = bad[offset + 2]; // Repeat the bound, not merely its valid shared owner.
            if (name != "Violated")
            {
                try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed bound admitted"); }
                catch (InvalidDataException) { }
            }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS local class/interface bounds, CLR controls, exact snapshots and malformed owner/target rejection");
    }
}
