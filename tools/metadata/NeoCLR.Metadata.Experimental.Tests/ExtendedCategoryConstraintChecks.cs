using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCategoryConstraintChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("CategoryConstraints", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var bound = graph.AddClass("Example", "Bound");
        var ctor = bound.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        ctor.Return();
        foreach (var (name, flags, argument) in new (string, TypeParameterConstraints, SignatureType)[] {
            ("ValueOnly", TypeParameterConstraints.ValueType | TypeParameterConstraints.DefaultConstructor, PrimitiveType.Int32),
            ("ReferenceOnly", TypeParameterConstraints.ReferenceType, PrimitiveType.String),
            ("Constructible", TypeParameterConstraints.DefaultConstructor, bound),
            ("ReferenceConstructor", TypeParameterConstraints.ReferenceType | TypeParameterConstraints.DefaultConstructor, bound) })
        {
            var owner = graph.AddGenericClass("Example", name, ["T"]);
            owner.SetSpecialConstraints(0, flags);
            var method = owner.AddMethod("Read", new(PrimitiveType.Int32, []));
            method.LoadConstant(42); method.Return();
            var entry = graph.AddFunction("Example", name + "Main", new(PrimitiveType.Int32, []));
            entry.Call(method.MakeConstructedReference([argument])); entry.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var owner in graph.Types.Where(t => t.GenericParameterNames.Count != 0))
            if (snapshot.MainModule.Types.Single(t => t.Name == owner.Name).SpecialConstraints[0] != owner.SpecialConstraints[0])
                throw new Exception("category flags lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("category snapshot changed");
        var context = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([snapshot]);
        foreach (var owner in graph.Types.Where(t => t.GenericParameterNames.Count != 0))
        {
            var parameter = (NeoCLR.Metadata.Experimental.Introspection.GenericParameterTypeInfo)
                context.Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == owner.Name)
                    .GetGenericArguments().Single();
            if (parameter.GetTypeConstraints().Count != 0 ||
                parameter.SpecialConstraints != owner.SpecialConstraints[0])
                throw new Exception("special-only parameter bounds must be empty, with flags preserved");
        }
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "ValueOnly", "ReferenceOnly", "Constructible", "ReferenceConstructor" })
            if ((int)cli.ManifestModule.GetMethod(name + "Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR constrained invocation differs");
        foreach (var (name, invalid) in new[] { ("ValueOnly", typeof(string)), ("ReferenceOnly", typeof(int)), ("Constructible", typeof(string)), ("ReferenceConstructor", typeof(int)) })
        {
            try { cli.GetType("Example." + name + "`1")!.MakeGenericType(invalid); throw new Exception("CLR invalid constraint accepted"); }
            catch (ArgumentException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "CategoryConstraints.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParam) + 2;
        foreach (var (name, flags, row) in new[] { ("Conflicting", 12, 0), ("Unsupported", 32, 0), ("Violated", 4, 0), ("ViolatedValue", 8, 1), ("ViolatedConstructor", 16, 1) })
        {
            var bad = (byte[])image.Clone(); bad[offset + row * md.GetTableRowSize(TableIndex.GenericParam)] = (byte)flags;
            if (!name.StartsWith("Violated", StringComparison.Ordinal))
            {
                try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid flags accepted"); }
                catch (InvalidDataException) { }
            }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS standard category constraints, exact snapshot, CLR execution and rejections");
    }
}
