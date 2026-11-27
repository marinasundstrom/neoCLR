using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedInterfaceChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("InterfaceProvider", new(1, 0, 0, 0)), core);
        var contract = provider.AddInterface("Example", "Reader");
        contract.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var concrete = provider.AddClass("Example", "Concrete");
        concrete.AddInterfaceImplementation(contract);
        var ctor = concrete.AddConstructor(Array.Empty<PrimitiveType>());
        ctor.Return();
        var read = concrete.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadConstant(42);
        read.Return();
        var factory = provider.AddFunction("CreateReader", new(contract, []));
        factory.NewObject(ctor);
        factory.Return();
        var concreteFactory = provider.AddFunction("CreateConcrete", new(concrete, []));
        concreteFactory.NewObject(ctor);
        concreteFactory.Return();
        var genericContract = provider.AddGenericInterface("Example", "Echoer", ["T"]);
        genericContract.AddInterfaceMethod("Echo", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        concrete.AddInterfaceImplementation(genericContract.MakeGenericInstance(PrimitiveType.Int32));
        var echo = concrete.AddInstanceMethod("Echo", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        echo.LoadArgument(1);
        echo.Return();
        var genericFactory = provider.AddFunction("CreateEchoer", new(genericContract.MakeGenericInstance(PrimitiveType.Int32), []));
        genericFactory.NewObject(ctor);
        genericFactory.Return();
        var providerBytes = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(providerBytes);
        var consumer = new AssemblyBuilder(new("InterfaceConsumer", new(1, 0, 0, 0)), core);
        var importedRead = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Reader").Methods.Single(), core);
        if (!importedRead.IsInterfaceMethod || !importedRead.RequiresVirtualDispatch)
            throw new Exception("interface method category lost");
        var importedFactory = consumer.ImportReference(snapshot.MainModule.Functions.Single(m => m.Name == "CreateReader"), core);
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.Call(importedFactory);
        main.CallVirtual(importedRead);
        main.Return();
        var importedType = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Reader"), core);
        var nullCall = consumer.AddFunction("Null", new(PrimitiveType.Int32, []));
        nullCall.LoadDefault(importedType);
        nullCall.CallVirtual(importedRead);
        nullCall.Return();
        try
        {
            main.Call(importedRead);
            throw new Exception("interface reference accepted a direct call");
        }
        catch (ArgumentException) { }
        var concreteRead = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Concrete").Methods.Single(m => m.Name == "Read"), core);
        var makeConcrete = consumer.ImportReference(snapshot.MainModule.Functions.Single(m => m.Name == "CreateConcrete"), core);
        var classCall = consumer.AddFunction("ClassMain", new(PrimitiveType.Int32, []));
        classCall.Call(makeConcrete);
        classCall.CallVirtual(concreteRead);
        classCall.Return();
        var importedEcho = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Echoer`1").Methods.Single(), core)
            .MakeConstructedReference([PrimitiveType.Int32]);
        var makeEchoer = consumer.ImportReference(snapshot.MainModule.Functions.Single(m => m.Name == "CreateEchoer"), core);
        var genericCall = consumer.AddFunction("GenericMain", new(PrimitiveType.Int32, []));
        genericCall.Call(makeEchoer);
        genericCall.LoadConstant(42);
        genericCall.CallVirtual(importedEcho);
        genericCall.Return();
        var genericNull = consumer.AddFunction("GenericNull", new(PrimitiveType.Int32, []));
        genericNull.LoadDefault(importedEcho.DeclaringType);
        genericNull.LoadConstant(42);
        genericNull.CallVirtual(importedEcho);
        genericNull.Return();
        consumer.EntryPoint = genericCall;
        var bytes = consumer.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var member = metadata.MemberReferences.Select(metadata.GetMemberReference)
            .First(m => metadata.GetString(m.Name) == "Read");
        if (member.Parent.Kind != HandleKind.TypeReference ||
            !metadata.GetBlobBytes(member.Signature).SequenceEqual(new byte[] { 0x20, 0, 8 }))
            throw new Exception("interface import must retain a standard HASTHIS MemberRef");
        var genericMember = metadata.MemberReferences.Select(metadata.GetMemberReference)
            .Single(m => metadata.GetString(m.Name) == "Echo");
        if (genericMember.Parent.Kind != HandleKind.TypeSpecification ||
            !metadata.GetBlobBytes(genericMember.Signature).SequenceEqual(new byte[] { 0x20, 1, 0x13, 0, 0x13, 0 }))
            throw new Exception("generic interface import must retain open VAR parameter/result signatures");
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
            throw new Exception("interface import snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "InterfaceProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "InterfaceConsumer.dll"), bytes);
        Console.WriteLine("PASS imported interface dispatch and snapshot");
    }
}
