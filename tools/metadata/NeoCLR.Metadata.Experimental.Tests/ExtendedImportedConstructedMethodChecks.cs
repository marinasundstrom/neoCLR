using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Reflection.Metadata;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedConstructedMethodChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ConstructedProvider", new(1, 0, 0, 0)), core);
        var owner = provider.AddGenericClass("Example", "Operations", ["T"]);
        var identity = owner.AddMethod("Identity", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        identity.LoadArgument(0);
        identity.Return();
        var constructor = owner.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        constructor.Return();
        var echo = owner.AddInstanceMethod("Echo", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        echo.LoadArgument(1);
        echo.Return();
        var providerBytes = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var app = new AssemblyBuilder(new("ConstructedConsumer", new(1, 0, 0, 0)), core);
        var imported = app.ImportReference(snapshot.MainModule.Types.Single().Methods.Single(m => m.Name == "Identity"), core)
            .MakeConstructedReference([PrimitiveType.Int32]);
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42);
        main.Call(imported);
        main.Return();
        var importedConstructor = app.ImportReference(snapshot.MainModule.Types.Single().Methods.Single(m => m.Name == ".ctor"), core)
            .MakeConstructedReference([PrimitiveType.Int32]);
        var importedEcho = app.ImportReference(snapshot.MainModule.Types.Single().Methods.Single(m => m.Name == "Echo"), core)
            .MakeConstructedReference([PrimitiveType.Int32]);
        var instanceMain = app.AddFunction("InstanceMain", new(PrimitiveType.Int32, []));
        instanceMain.NewObject(importedConstructor);
        instanceMain.LoadConstant(42);
        instanceMain.Call(importedEcho);
        instanceMain.Return();
        var bytes = app.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var member = metadata.MemberReferences.Select(metadata.GetMemberReference)
            .Single(m => metadata.GetString(m.Name) == "Identity");
        if (member.Parent.Kind != HandleKind.TypeSpecification ||
            !metadata.GetBlobBytes(member.Signature).SequenceEqual(new byte[] { 0, 1, 0x13, 0, 0x13, 0 }))
            throw new Exception("import must retain open VAR signature on TypeSpec owner");
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(bytes)) throw new Exception("constructed import snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ConstructedProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "ConstructedConsumer.dll"), bytes);
        Console.WriteLine("PASS imported constructed static/instance/constructor MemberRefs and snapshot round-trip");
    }
}
