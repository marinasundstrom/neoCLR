using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Runtime.Loader;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedExplicitChecks
{
    internal static void InspectProperties(string path)
    {
        var image = File.ReadAllBytes(path);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var properties = snapshot.MainModule.Types.Single(t => t.Name == "Both").Properties;
        if (properties.Count != 2 || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("explicit property metadata snapshot differs");
        var arguments = properties.Select(p => p.GetMethod!.ExplicitInterfaceImplementations.Single()
            .Interface.TypeArguments.Single().Primitive).ToHashSet();
        if (!arguments.SetEquals(new PrimitiveType?[] { PrimitiveType.Int32, PrimitiveType.Boolean }) ||
            properties.Any(p => p.GetMethod!.ExplicitInterfaceImplementations.Single().MemberName != "get_Count"))
            throw new Exception("constructed imported property slots collapsed");
        Console.WriteLine("PASS imported explicit property snapshots and distinct constructed slots");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var provider = new AssemblyBuilder(new("ExplicitContracts", new(1, 0, 0, 0)), core);
        var plain = provider.AddInterface("Contracts", "Plain");
        plain.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var generic = provider.AddGenericInterface("Contracts", "Reader", ["T"]);
        generic.AddInterfaceMethod("Read", new(SignatureType.TypeParameter(0), []));
        var derived = provider.AddGenericInterface("Contracts", "Derived", ["T"]);
        derived.AddBaseInterface(generic.MakeGenericInstance(SignatureType.TypeParameter(0)));
        var providerImage = provider.WriteExtendedCliAssembly();
        var app = new AssemblyBuilder(new("ExplicitConsumer", new(1, 0, 0, 0)), core);
        var box = app.AddClass("Example", "Box");
        var ctor = box.AddConstructor(Array.Empty<PrimitiveType>()); ctor.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        foreach (var name in new[] { "Plain", "Reader" })
        {
            var imported = app.CreateInterfaceReference(provider.Identity, core,
                Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(providerImage)),
                "Contracts", name == "Plain" ? name : name + "`1", name == "Plain" ? 0 : 1);
            var read = app.CreateMethodReference(imported, "Read", new(name == "Plain" ? PrimitiveType.Int32 : SignatureType.TypeParameter(0), []));
            app.CompleteInterfaceReference(imported);
            if (name == "Plain") box.AddInterfaceImplementation(imported);
            else
            {
                var importedDerived = app.CreateInterfaceReference(provider.Identity, core,
                    Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(providerImage)), "Contracts", "Derived`1", 1);
                app.AddInterfaceConversion(importedDerived, imported.MakeGenericInstance(SignatureType.TypeParameter(0)));
                app.CompleteInterfaceReference(importedDerived);
                box.AddInterfaceImplementation(importedDerived.MakeGenericInstance(PrimitiveType.Int32));
            }
            var body = box.AddInstanceMethod(name + ".Read", new(PrimitiveType.Int32, []), MethodVisibility.Private);
            if (name == "Plain") body.AddExplicitInterfaceImplementation(imported, "Read");
            else body.AddExplicitInterfaceImplementation(imported.MakeGenericInstance(PrimitiveType.Int32), "Read");
            body.LoadConstant(21); body.Return();
            main.NewObject(ctor);
            if (name == "Plain") main.CallVirtual(read);
            else main.CallVirtual(read.MakeConstructedReference([PrimitiveType.Int32]));
        }
        main.Emit(OpCode.Add); main.Return();
        var image = app.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image) ||
            loaded.MainModule.Types.Single(t => t.Name == "Box").Methods.Sum(m => m.ExplicitInterfaceImplementations.Count) != 2)
            throw new Exception("imported explicit mappings lost");
        var context = new AssemblyLoadContext("extended-imported-explicit", isCollectible: true);
        try
        {
            var contracts = context.LoadFromStream(new MemoryStream(providerImage));
            context.Resolving += (_, name) => name.Name == contracts.GetName().Name ? contracts : null;
            var executable = context.LoadFromStream(new MemoryStream(image));
            if (!Equals(executable.ManifestModule.GetMethod("Main")!.Invoke(null, null), 42))
                throw new Exception("CLR imported explicit dispatch differs");
        }
        finally { context.Unload(); }
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.MethodImpl);
        int size = md.GetTableRowSize(TableIndex.MethodImpl);
        var duplicate = image.ToArray();
        Array.Copy(image, offset, duplicate, offset + size, size);
        var noBody = image.ToArray();
        noBody[offset + 2] = 0; noBody[offset + 3] = 0;
        var mapping = md.GetMethodImplementation(MetadataTokens.MethodImplementationHandle(1));
        var member = md.GetMemberReference((MemberReferenceHandle)mapping.MethodDeclaration);
        int signature = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(member.Signature) + 1;
        var wrongReturn = image.ToArray(); wrongReturn[signature + 2] = 2;
        foreach (var (name, invalid) in new[] { ("Duplicate", duplicate), ("NoBody", noBody), ("WrongReturn", wrongReturn) })
        {
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), invalid);
        }
        Console.WriteLine("PASS imported TypeRef/TypeSpec MethodImpl, snapshots, CLR dispatch and malformed mappings");
    }
}
