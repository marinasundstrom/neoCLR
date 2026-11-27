using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedReferenceUpcastChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("UpcastProvider", new(1, 0, 0, 0)), core);
        var parent = provider.AddClass("Example", "Base");
        var middle = provider.AddClass("Example", "Middle", parent);
        provider.AddClass("Example", "Leaf", middle);
        var library = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(library);
        var app = new AssemblyBuilder(new("UpcastConsumer", new(1, 0, 0, 0)), core);
        var importedBase = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Base"), core);
        var importedLeaf = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Leaf"), core);
        var importedMiddle = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Middle"), core);
        app.DeclareClassBase(importedLeaf, importedMiddle);
        app.DeclareClassBase(importedMiddle, importedBase);
        var upcast = app.AddFunction("Upcast", new(importedBase, [importedLeaf]));
        upcast.LoadArgument(0); upcast.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().LoadDefault(importedLeaf); main.Call(upcast);
        main.StoreLocal(main.DeclareLocal(importedBase)); main.LoadConstant(42); main.Return();
        var image = app.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), library);

        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var method = metadata.MethodDefinitions.Select(metadata.GetMethodDefinition)
            .Single(m => metadata.GetString(m.Name) == "Upcast");
        var signature = metadata.GetBlobBytes(method.Signature);
        // DEFAULT, one argument, CLASS TypeRef result, CLASS TypeRef argument.
        if (signature.Length != 6 || signature[2] != 0x12 || signature[4] != 0x12)
            throw new Exception("unexpected upcast signature");
        int offset = image.AsSpan().IndexOf(signature);
        if (offset < 0 || image.AsSpan(offset + signature.Length).IndexOf(signature) >= 0)
            throw new Exception("signature must be unique");
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        var bad = (byte[])image.Clone();
        (bad[offset + 3], bad[offset + 5]) = (bad[offset + 5], bad[offset + 3]);
        File.WriteAllBytes(Path.Combine(output, "InvalidDowncast.dll"), bad);
        Console.WriteLine("PASS authored imported transitive upcast and downcast control");
    }
}
