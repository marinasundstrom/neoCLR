using System.Reflection;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedClosedHierarchyChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ClosedHierarchies", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var root = graph.AddClosedClass("Example", "Root");
        var field = root.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var initialize = root.AddConstructor([PrimitiveType.Int32], MethodVisibility.Protected);
        initialize.LoadArgument(0); initialize.LoadArgument(1); initialize.StoreField(field); initialize.Return();
        var read = root.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadArgument(0); read.LoadField(field); read.Return();
        var reader = graph.AddInterface("Example", "Reader");
        var readSlot = reader.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var contract = graph.AddClosedInterface("Example", "Contract");
        var branch = graph.AddInterface("Example", "OpenContract"); branch.AddBaseInterface(contract);
        var child = graph.AddClass("Example", "Child", root); child.AddInterfaceImplementation(contract);
        child.AddInterfaceImplementation(reader);
        var ctor = child.AddConstructor(Array.Empty<PrimitiveType>());
        ctor.LoadArgument(0); ctor.LoadConstant(42); ctor.Call(initialize); ctor.Return();
        var indirect = graph.AddClass("Example", "Indirect"); indirect.AddInterfaceImplementation(branch);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(ctor); main.CallVirtual(readSlot); main.Return();
        // Exercise the preceding optional section together with the new section.
        graph.AddGenericValueType("System", "Memory", ["T"]).SetMemoryView(MemoryViewKind.Memory);
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("closed snapshot changed");
        var coreGraph = new AssemblyBuilder(graph.CoreLibrary, graph.CoreLibrary);
        var objectRoot = coreGraph.AddNativeObjectRoot();
        coreGraph.AddClass("System", "ValueType", objectRoot).SetAbstractClass();
        var context = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([snapshot, AssemblyDefinition.ReadExtendedCliAssembly(coreGraph.WriteExtendedCliAssembly())]);
        var views = context.Assemblies.Single(a => a.Name == "ClosedHierarchies").GetTypes();
        var rootView = views.Single(t => t.Name == "Root");
        var contractView = views.Single(t => t.Name == "Contract");
        if (!rootView.IsClosedHierarchy || !rootView.IsAbstract || rootView.IsSealed ||
            !rootView.GetPermittedDirectSubtypes().Select(t => t.Name).SequenceEqual(["Child"]) ||
            !contractView.IsClosedHierarchy || !contractView.GetPermittedDirectSubtypes().Select(t => t.Name).SequenceEqual(["OpenContract", "Child"]))
            throw new Exception("closed hierarchy facade lost");
        var cli = Assembly.Load(image);
        if ((int)cli.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42 || !cli.GetType("Example.Root")!.IsAbstract || cli.GetType("Example.Root")!.IsSealed)
            throw new Exception("ordinary CLR inheritance control differs");
        File.WriteAllBytes(Path.Combine(output, "ClosedHierarchies.dll"), image);
        int extension = image.AsSpan().IndexOf("NXMD"u8);
        int countOffset = extension + 16; // no namespace/declaration/primitive section
        countOffset += 4 + BitConverter.ToInt32(image, countOffset) * 8; // memory views
        foreach (var (name, offset, value) in new[] {
            ("Duplicate", countOffset + 8, image[countOffset + 4]),
            ("WrongToken", countOffset + 7, (byte)6),
            ("WrongCategory", countOffset + 4, checked((byte)(cli.GetType("Example.Child")!.MetadataToken & 0xffffff))),
            ("MissingFeature", extension + 9, (byte)(image[extension + 9] & ~4)) })
        {
            var bad = (byte[])image.Clone(); bad[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS closed class/interface metadata, direct-child facade, mixed extension sections, CLR control and malformed rejection");
    }
}
