using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Runtime.Loader;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedConstructedBaseChecks
{
    internal static void Run(string output)
    {
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("GenericBaseProvider", new(1, 0, 0, 0)), core);
        var t = SignatureType.TypeParameter(0);
        var ancestor = provider.AddGenericClass("Example", "Ancestor", ["T"]);
        ancestor.AddField("prefix", PrimitiveType.Int32, FieldVisibility.Private);
        var ancestorCtor = ancestor.AddConstructor([]); ancestorCtor.Return();
        var parent = provider.AddGenericClass("Example", "Base", ["T"]);
        parent.SetBaseType(ancestor.MakeGenericInstance(t));
        var stored = parent.AddField("stored", t, FieldVisibility.Private);
        var ctor = parent.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        ctor.LoadArgument(0); ctor.Call(ancestorCtor.MakeConstructedReference([t]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(stored); ctor.Return();
        var read = parent.AddVirtualMethod("Read", new(t, []));
        read.LoadArgument(0); read.LoadField(stored); read.Return();
        var library = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(library);
        var app = new AssemblyBuilder(new("GenericBaseConsumer", new(1, 0, 0, 0)), core);
        var imported = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Base`1"), core);
        var importedAncestor = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Ancestor`1"), core);
        app.CompleteClassBaseReference(importedAncestor, [], 1);
        app.DeclareClassBase(imported, importedAncestor.MakeGenericInstance(t));
        var importedRead = app.CreateMethodReference(imported, "Read", new(t, []), isVirtual: true);
        var importedCtor = app.CreateMethodReference(imported, ".ctor", new(PrimitiveType.Void, [t]));
        app.CompleteClassBaseReference(imported, [importedRead], 1);
        var derived = app.AddGenericClass("Example", "Derived", ["Unused", "T"]);
        var second = SignatureType.TypeParameter(1);
        derived.SetBaseType(imported.MakeGenericInstance(second));
        var extra = derived.AddField("extra", PrimitiveType.Int32, FieldVisibility.Public);
        var derivedCtor = derived.AddConstructor(new MethodSignature(PrimitiveType.Void, [second]));
        derivedCtor.LoadArgument(0); derivedCtor.LoadArgument(1); derivedCtor.Call(importedCtor.MakeConstructedReference([second]));
        derivedCtor.LoadArgument(0); derivedCtor.LoadConstant(2); derivedCtor.StoreField(extra); derivedCtor.Return();
        var leaf = app.AddClass("Example", "Leaf", derived.MakeGenericInstance(PrimitiveType.Boolean, PrimitiveType.Int32));
        var leafCtor = leaf.AddConstructor([]);
        leafCtor.LoadArgument(0); leafCtor.LoadConstant(40); leafCtor.Call(derivedCtor.MakeConstructedReference([PrimitiveType.Boolean, PrimitiveType.Int32])); leafCtor.Return();
        var implementation = leaf.AddOverride("Read", new(PrimitiveType.Int32, []));
        implementation.LoadArgument(0); implementation.Call(importedRead.MakeConstructedReference([PrimitiveType.Int32]));
        implementation.LoadArgument(0); implementation.LoadField(extra.MakeConstructedReference(PrimitiveType.Boolean, PrimitiveType.Int32)); implementation.Add(); implementation.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(leafCtor); main.CallVirtual(importedRead.MakeConstructedReference([PrimitiveType.Int32])); main.Return();
        var image = app.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { library, image })
            if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
                throw new Exception("imported constructed base snapshot differs");
        var context = new AssemblyLoadContext("imported-constructed-base", true);
        try
        {
            context.LoadFromStream(new MemoryStream(library));
            var loaded = context.LoadFromStream(new MemoryStream(image));
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR generic imported ancestry differs");
            var baseType = loaded.GetType("Example.Leaf")!.BaseType!.BaseType!;
            if (baseType.Assembly.GetName().Name != "GenericBaseProvider" || baseType.GetGenericArguments().Single() != typeof(int))
                throw new Exception("provider base scope/argument lost");
        }
        finally { context.Unload(); }
        Directory.CreateDirectory(output);
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), library);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        parent.SetSealedClass();
        File.WriteAllBytes(Path.Combine(output, "SealedProvider.dll"), provider.WriteExtendedCliAssembly());
        var interfaceProvider = new AssemblyBuilder(provider.Identity, core);
        interfaceProvider.AddGenericInterface("Example", "Base", ["T"]);
        File.WriteAllBytes(Path.Combine(output, "InterfaceProvider.dll"), interfaceProvider.WriteExtendedCliAssembly());
        var valueProvider = new AssemblyBuilder(provider.Identity, core);
        valueProvider.AddGenericValueType("Example", "Base", ["T"]);
        File.WriteAllBytes(Path.Combine(output, "ValueProvider.dll"), valueProvider.WriteExtendedCliAssembly());
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var definition = md.TypeDefinitions.Select(md.GetTypeDefinition).Single(d => md.GetString(d.Name) == "Derived`2");
        var signature = md.GetTypeSpecification((TypeSpecificationHandle)definition.BaseType).Signature;
        var bytesOfSignature = md.GetBlobBytes(signature);
        if (bytesOfSignature.Length != 6 || bytesOfSignature[4] != 0x13 || bytesOfSignature[5] != 1)
            throw new Exception("owner parameter origin lost");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature) + 1;
        var bad = (byte[])image.Clone(); bad[offset + 5] = 2;
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("out-of-scope imported base admitted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "OutOfScope.dll"), bad);
        Console.WriteLine("PASS imported constructed ancestry, VAR origin, provider layout, override and snapshots");
    }
}
