using NeoCLR.Metadata.Experimental.Model;
using System.Security.Cryptography;

internal static class ExtendedImportedInterfaceEdgeChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("InterfaceEdgeProvider", new(1, 0, 0, 0)), core);
        var contract = provider.AddInterface("Example", "Reader");
        contract.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var providerBytes = provider.WriteExtendedCliAssembly();
        var consumer = new AssemblyBuilder(new("InterfaceEdgeConsumer", new(1, 0, 0, 0)), core);
        var imported = consumer.CreateInterfaceReference(provider.Identity, core, Convert.ToHexString(SHA256.HashData(providerBytes)), "Example", "Reader");
        var read = consumer.CreateMethodReference(imported, "Read", new(PrimitiveType.Int32, []));
        consumer.CompleteInterfaceReference(imported);
        var child = consumer.AddInterface("Example", "Child");
        child.AddBaseInterface(imported);
        var direct = consumer.AddClass("Example", "Direct");
        direct.AddInterfaceImplementation(imported);
        var inherited = consumer.AddClass("Example", "Inherited");
        inherited.AddInterfaceImplementation(child);
        foreach (var type in new[] { direct, inherited })
        {
            var ctor = type.AddConstructor(Array.Empty<PrimitiveType>());
            ctor.Return();
            var implementation = type.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
            implementation.LoadConstant(42);
            implementation.Return();
            var main = consumer.AddFunction(type.Name + "Main", new(PrimitiveType.Int32, []));
            main.NewObject(ctor);
            main.CallVirtual(read);
            main.Return();
            var test = consumer.AddFunction(type.Name + "Test", new(PrimitiveType.Int32, []));
            test.NewObject(ctor);
            test.Emit(OpCode.Isinst, (SignatureType)imported);
            test.CallVirtual(read);
            test.Return();
        }
        var other = consumer.AddClass("Example", "Other");
        var otherCtor = other.AddConstructor(Array.Empty<PrimitiveType>());
        otherCtor.Return();
        var badCast = consumer.AddFunction("BadCast", new(PrimitiveType.Int32, []));
        badCast.NewObject(otherCtor);
        badCast.CastReference(imported);
        badCast.CallVirtual(read);
        badCast.Return();
        var missing = consumer.AddFunction("MissingTest", new(PrimitiveType.Int32, []));
        missing.NewObject(otherCtor);
        missing.Emit(OpCode.Isinst, (SignatureType)imported);
        missing.CallVirtual(read);
        missing.Return();
        var nullCast = consumer.AddFunction("NullCast", new(PrimitiveType.Int32, []));
        nullCast.LoadDefault(imported);
        nullCast.CastReference(imported);
        nullCast.CallVirtual(read);
        nullCast.Return();
        var bytes = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
            throw new Exception("imported interface relationship snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "InterfaceEdgeProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "InterfaceEdgeConsumer.dll"), bytes);
        var wrong = new AssemblyBuilder(provider.Identity, core);
        var wrongType = wrong.AddClass("Example", "Reader");
        var wrongRead = wrongType.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        wrongRead.LoadConstant(42);
        wrongRead.Return();
        File.WriteAllBytes(Path.Combine(output, "NotInterfaceProvider.dll"), wrong.WriteExtendedCliAssembly());
        Console.WriteLine("PASS imported interface inheritance/implementation and snapshot");
    }
}
