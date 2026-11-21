using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedExplicitChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ExplicitMethods", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var first = graph.AddInterface("Example", "First");
        var second = graph.AddInterface("Example", "Second");
        var left = first.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var right = second.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var type = graph.AddClass("Example", "Both");
        type.AddInterfaceImplementation(first);
        type.AddInterfaceImplementation(second);
        var ctor = type.AddConstructor(Array.Empty<PrimitiveType>());
        ctor.Return();
        foreach (var (contract, value) in new[] { (first, 17), (second, 25) })
        {
            var body = type.AddInstanceMethod(contract.Name + ".Read", new(PrimitiveType.Int32, []), MethodVisibility.Private);
            body.AddExplicitInterfaceImplementation(contract, "Read");
            body.LoadConstant(value);
            body.Return();
        }
        var main = graph.AddFunction("Main");
        var il = main.GetILGenerator();
        il.NewObject(ctor); il.CallVirtual(left);
        il.NewObject(ctor); il.CallVirtual(right);
        il.Add(); il.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image) ||
            snapshot.MainModule.Types.Single(t => t.Name == "Both").Methods.Count(m => m.ExplicitInterfaceImplementations.Count == 1) != 2)
            throw new Exception("explicit mappings lost");
        if ((int)Assembly.Load(image).ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR explicit dispatch differs");
        var malformed = image.ToArray();
        using (var pe = new PEReader(new MemoryStream(image)))
        {
            var metadata = pe.GetMetadataReader();
            int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetTableMetadataOffset(TableIndex.MethodImpl);
            int size = metadata.GetTableRowSize(TableIndex.MethodImpl);
            Array.Copy(malformed, offset, malformed, offset + size, size);
        }
        try
        {
            AssemblyDefinition.ReadExtendedCliAssembly(malformed);
            throw new Exception("duplicate MethodImpl accepted");
        }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "DuplicateMethodImpl.dll"), malformed);
        File.WriteAllBytes(Path.Combine(output, "ExplicitMethods.dll"), image);
        Console.WriteLine("PASS explicit MethodImpl authoring, facade, snapshot and CLR dispatch");
    }
}
