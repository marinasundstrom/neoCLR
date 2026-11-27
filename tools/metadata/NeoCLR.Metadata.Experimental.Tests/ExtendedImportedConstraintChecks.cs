using System.Reflection;
using System.Runtime.Loader;
using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedImportedConstraintChecks
{
    private sealed class Resolver(AssemblyDefinition provider) : IAssemblyResolver
    {
        public AssemblyDefinition? Resolve(AssemblyIdentity identity) => provider.Identity.Equals(identity) ? provider : null;
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!, "", Convert.ToHexString(host.GetPublicKeyToken()!));
        var provider = new AssemblyBuilder(new("BoundProvider", new(1, 0, 0, 0)), core);
        provider.AddInterface("Example", "Contract");
        provider.AddClass("Example", "Root");
        var providerImage = provider.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "BoundProvider.dll"), providerImage);
        var consumer = new AssemblyBuilder(new("BoundConsumer", new(1, 0, 0, 0)), core);
        var contract = consumer.CreateInterfaceReference(provider.Identity, core, Convert.ToHexString(SHA256.HashData(providerImage)), "Example", "Contract");
        consumer.CompleteInterfaceReference(contract);
        var item = consumer.AddValueType("Example", "Item");
        item.AddInterfaceImplementation(contract);
        var check = consumer.AddFunction("Check", new(PrimitiveType.Int32, [], ["T"]));
        check.AddInterfaceConstraint(0, contract);
        check.LoadConstant(42); check.Return();
        var root = consumer.CreateTypeReference(provider.Identity, core, Convert.ToHexString(SHA256.HashData(providerImage)), "Example", "Root");
        var classCheck = consumer.AddFunction("ClassCheck", new(PrimitiveType.Int32, [], ["T"]));
        classCheck.AddBaseTypeConstraint(0, root);
        classCheck.LoadConstant(42); classCheck.Return();
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().Call(classCheck.MakeGenericInstance(root)); main.Emit(OpCode.Pop);
        main.GetILGenerator().Call(check.MakeGenericInstance(item)); main.Return(); consumer.EntryPoint = main;
        var native = NativeModuleContainer.WriteLibraryBinary(consumer);
        File.WriteAllBytes(Path.Combine(output, "BoundConsumer.neox"), native);
        var image = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("imported constraint snapshot differs");
        var context = new AssemblyLoadContext("ImportedBounds", isCollectible: true);
        try
        {
            context.LoadFromStream(new MemoryStream(providerImage));
            var loaded = context.LoadFromStream(new MemoryStream(image));
            if (!Equals(42, loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)))
                throw new Exception("imported bound .NET control failed");
        }
        finally { context.Unload(); }
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var name in new[] { "Check", "ClassCheck" })
        {
            var bound = snapshot.MainModule.Functions.Single(m => m.Name == name).TypeConstraints.Single().Bound;
            if (bound.ReferencedType is not { } reference ||
                !reference.Resolve(new Resolver(AssemblyDefinition.ReadExtendedCliAssembly(providerImage))).Module.Assembly.Identity.Equals(provider.Identity))
                throw new Exception("imported constraint facade lost provider identity");
        }
        File.WriteAllBytes(Path.Combine(output, "BoundConsumer.dll"), image);
        var bad = new AssemblyBuilder(provider.Identity, core);
        bad.AddValueType("Example", "Contract"); bad.AddClass("Example", "Root");
        var badImage = bad.WriteExtendedCliAssembly();
        File.WriteAllBytes(Path.Combine(output, "ValueProvider.dll"), badImage);
        var importedBound = snapshot.MainModule.Functions.Single(m => m.Name == "Check").TypeConstraints.Single().Bound.ReferencedType!;
        try
        {
            importedBound.Resolve(new Resolver(AssemblyDefinition.ReadExtendedCliAssembly(badImage)));
            throw new Exception("value provider accepted as nominal bound");
        }
        catch (InvalidDataException) { }
        Console.WriteLine("PASS imported nominal method constraint and .NET execution");
    }
}
