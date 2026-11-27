using System.Runtime.Loader;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedExternalBaseChecks
{
    internal static void Run(string output)
    {
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ExternalBaseProvider", new(1, 0, 0, 0)), core);
        var grand = provider.AddClass("Example", "Ancestor");
        grand.AddField("prefix", PrimitiveType.Int32, FieldVisibility.Private);
        var grandCtor = grand.AddConstructor([]);
        grandCtor.Return();
        var parent = provider.AddClass("Example", "Base", grand);
        var stored = parent.AddField("stored", PrimitiveType.Int32, FieldVisibility.Private);
        var ctor = parent.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32]));
        ctor.LoadArgument(0); ctor.Call(grandCtor);
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(stored); ctor.Return();
        var read = parent.AddVirtualMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadArgument(0); read.LoadField(stored); read.Return();
        var library = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(library);
        var app = new AssemblyBuilder(new("ExternalBaseConsumer", new(1, 0, 0, 0)), core);
        var imported = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Base"), core);
        var importedRead = app.CreateMethodReference(imported, "Read", new(PrimitiveType.Int32, []), isVirtual: true);
        var importedCtor = app.ImportReference(source.MainModule.Methods.Single(m => m.Name == ".ctor" && m.DeclaringType!.Name == "Base"), core);
        var importedGrand = app.ImportReference(source.MainModule.Types.Single(t => t.Name == "Ancestor"), core);
        app.CompleteClassBaseReference(importedGrand, [], 1);
        app.DeclareClassBase(imported, importedGrand);
        app.CompleteClassBaseReference(imported, [importedRead], 1);
        var derived = app.AddClass("Example", "Derived", imported);
        var extra = derived.AddField("extra", PrimitiveType.Int32, FieldVisibility.Private);
        var derivedCtor = derived.AddConstructor([]);
        derivedCtor.LoadArgument(0); derivedCtor.LoadConstant(40); derivedCtor.Call(importedCtor);
        derivedCtor.LoadArgument(0); derivedCtor.LoadConstant(2); derivedCtor.StoreField(extra); derivedCtor.Return();
        var derivedRead = derived.AddOverride("Read", new(PrimitiveType.Int32, []));
        derivedRead.LoadArgument(0); derivedRead.Call(importedRead);
        derivedRead.LoadArgument(0); derivedRead.LoadField(extra); derivedRead.Add(); derivedRead.Return();
        var main = app.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(derivedCtor); main.CallVirtual(importedRead); main.Return();
        var image = app.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { library, image })
            if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
                throw new Exception("external base snapshot differs");
        var context = new AssemblyLoadContext("extended-external-base", true);
        try
        {
            context.LoadFromStream(new MemoryStream(library));
            var loaded = context.LoadFromStream(new MemoryStream(image));
            if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
                throw new Exception("CLR external base result differs");
            if (loaded.GetType("Example.Derived")!.BaseType!.Assembly.GetName().Name != "ExternalBaseProvider")
                throw new Exception("base scope lost");
        }
        finally { context.Unload(); }
        Directory.CreateDirectory(output);
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), library);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        parent.SetSealedClass();
        File.WriteAllBytes(Path.Combine(output, "SealedProvider.dll"), provider.WriteExtendedCliAssembly());
        var invalidInterface = new AssemblyBuilder(provider.Identity, core);
        invalidInterface.AddInterface("Example", "Base");
        File.WriteAllBytes(Path.Combine(output, "InterfaceProvider.dll"), invalidInterface.WriteExtendedCliAssembly());
        var invalidValue = new AssemblyBuilder(provider.Identity, core);
        invalidValue.AddValueType("Example", "Base");
        File.WriteAllBytes(Path.Combine(output, "ValueProvider.dll"), invalidValue.WriteExtendedCliAssembly());
        // A same-spelled name outside System is an ordinary reference base.
        var names = new AssemblyBuilder(new("ExternalBaseNames", new(1, 0, 0, 0)), core);
        var namedBase = names.CreateTypeReference(provider.Identity, core,
            Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(library)), "Example", "ValueType");
        names.DeclareFieldlessClassBase(namedBase);
        names.AddClass("Example", "NamedChild", namedBase);
        AssemblyDefinition.ReadExtendedCliAssembly(names.WriteExtendedCliAssembly());
        Console.WriteLine("PASS extended external constructor, inherited/private storage, override, scope and snapshots");
    }
}
