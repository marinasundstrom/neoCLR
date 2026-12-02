using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Runtime.Loader;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericUpcastChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(10, 0, 0, 0));
        var provider = new AssemblyBuilder(new("GenericUpcastProvider", new(1, 0, 0, 0)), core);
        var parent = provider.AddGenericInterface("Example", "Parent", ["T"]);
        var middle = provider.AddGenericInterface("Example", "Middle", ["T"]);
        middle.AddBaseInterface(parent.MakeGenericInstance(SignatureType.TypeParameter(0)));
        var leaf = provider.AddGenericInterface("Example", "Leaf", ["T"]);
        leaf.AddBaseInterface(middle.MakeGenericInstance(SignatureType.TypeParameter(0)));
        var library = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(library);
        var app = new AssemblyBuilder(new("GenericUpcastConsumer", new(1, 0, 0, 0)), core);
        ImportedTypeReference Import(string name) => app.ImportReference(source.MainModule.Types.Single(t => t.Name == name + "`1"), core);
        var importedParent = Import("Parent");
        var importedMiddle = Import("Middle");
        var importedLeaf = Import("Leaf");
        var from = importedLeaf.MakeGenericInstance(PrimitiveType.Int32);
        var to = importedParent.MakeGenericInstance(PrimitiveType.Int32);
        var upcast = app.AddFunction("Upcast", new(to, [from]));
        upcast.LoadArgument(0); upcast.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().LoadDefault(from); main.Call(upcast);
        main.StoreLocal(main.DeclareLocal(to)); main.LoadConstant(42); main.Return();
        app.EntryPoint = main;
        var image = app.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), library);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var method = metadata.MethodDefinitions.Select(metadata.GetMethodDefinition)
            .Single(m => metadata.GetString(m.Name) == "Upcast");
        var signature = metadata.GetBlobBytes(method.Signature);
        if (signature.Length != 12 || signature[2] != 0x15 || signature[7] != 0x15 || signature[6] != 8 || signature[11] != 8)
            throw new Exception("unexpected generic upcast signature");
        int offset = image.AsSpan().IndexOf(signature);
        if (offset < 0 || image.AsSpan(offset + signature.Length).IndexOf(signature) >= 0)
            throw new Exception("signature must be unique");
        var bad = (byte[])image.Clone();
        (bad[offset + 4], bad[offset + 9]) = (bad[offset + 9], bad[offset + 4]);
        File.WriteAllBytes(Path.Combine(output, "InvalidDowncast.dll"), bad);
        bad = (byte[])image.Clone(); bad[offset + 6] = 10;
        File.WriteAllBytes(Path.Combine(output, "InvalidArgument.dll"), bad);
        var runtime = new AssemblyLoadContext("generic-upcast", isCollectible: true);
        try
        {
            var dependency = runtime.LoadFromStream(new MemoryStream(library));
            runtime.Resolving += (_, name) => name.Name == dependency.GetName().Name ? dependency : null;
            var consumer = runtime.LoadFromStream(new MemoryStream(image));
            if ((int)consumer.EntryPoint!.Invoke(null, null)! != 42) throw new Exception("CLR generic upcast differs");
        }
        finally { runtime.Unload(); }
        Console.WriteLine("PASS generic interface upcast fixture and CLR behavior");
    }
}
