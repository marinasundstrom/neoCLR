using NeoCLR.Metadata.Experimental.Model;
using System.Security.Cryptography;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedInterfaceEdgeChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("InterfaceEdgeProvider", new(1, 0, 0, 0)), core);
        var contract = provider.AddInterface("Example", "Reader");
        contract.AddInterfaceMethod("Read", new(PrimitiveType.Int32, []));
        var echoContract = provider.AddGenericInterface("Example", "Echoer", ["T"]);
        echoContract.AddInterfaceMethod("Echo", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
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
        var openEcho = consumer.CreateInterfaceReference(provider.Identity, core, Convert.ToHexString(SHA256.HashData(providerBytes)), "Example", "Echoer`1", 1);
        var openEchoMember = consumer.CreateMethodReference(openEcho, "Echo", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        consumer.CompleteInterfaceReference(openEcho);
        var importedEcho = openEcho.MakeGenericInstance(PrimitiveType.Int32);
        var echoMember = openEchoMember.MakeConstructedReference([PrimitiveType.Int32]);
        var genericChild = consumer.AddGenericInterface("Example", "GenericChild", ["T"]);
        genericChild.AddBaseInterface(openEcho.MakeGenericInstance(SignatureType.TypeParameter(0)));
        foreach (var inheritedEdge in new[] { false, true })
        {
            var type = consumer.AddClass("Example", inheritedEdge ? "GenericInherited" : "GenericDirect");
            if (inheritedEdge) type.AddInterfaceImplementation(genericChild.MakeGenericInstance(PrimitiveType.Int32));
            else type.AddInterfaceImplementation(importedEcho);
            var ctor = type.AddConstructor(Array.Empty<PrimitiveType>());
            ctor.Return();
            var method = type.AddInstanceMethod("Echo", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
            method.LoadArgument(1);
            method.Return();
            foreach (var test in new[] { false, true })
            {
                var entry = consumer.AddFunction(type.Name + (test ? "Test" : "Main"), new(PrimitiveType.Int32, []));
                entry.NewObject(ctor);
                if (test) entry.Emit(OpCode.Isinst, (SignatureType)importedEcho);
                else entry.CastReference(importedEcho);
                entry.LoadConstant(42);
                entry.CallVirtual(echoMember);
                entry.Return();
            }
        }
        foreach (var kind in new[] { "BadCast", "MissingTest", "NullCast" })
        {
            var entry = consumer.AddFunction("Generic" + kind, new(PrimitiveType.Int32, []));
            if (kind == "NullCast") entry.LoadDefault(importedEcho);
            else entry.NewObject(otherCtor);
            if (kind == "MissingTest") entry.Emit(OpCode.Isinst, (SignatureType)importedEcho);
            else entry.CastReference(importedEcho);
            entry.LoadConstant(42);
            entry.CallVirtual(echoMember);
            entry.Return();
        }
        var bytes = consumer.WriteExtendedCliAssembly();
        using var pe = new PEReader(new MemoryStream(bytes));
        var metadata = pe.GetMetadataReader();
        var constructedEdges = metadata.TypeDefinitions.SelectMany(handle =>
            metadata.GetTypeDefinition(handle).GetInterfaceImplementations())
            .Select(handle => metadata.GetInterfaceImplementation(handle).Interface)
            .Where(handle => handle.Kind == HandleKind.TypeSpecification)
            .Select(handle => metadata.GetBlobBytes(metadata.GetTypeSpecification((TypeSpecificationHandle)handle).Signature))
            .ToArray();
        if (!constructedEdges.Any(signature => signature.Length >= 5 && signature[0] == 0x15 && signature[1] == 0x12 &&
            (signature[2] & 3) == 1 && signature[^1] == 8) ||
            !constructedEdges.Any(signature => signature.Length >= 6 && signature[0] == 0x15 && signature[1] == 0x12 &&
            (signature[2] & 3) == 1 && signature[^2] == 0x13 && signature[^1] == 0))
            throw new Exception("imported interface edges must retain closed/open GENERICINST TypeSpecs");
        if (!AssemblyDefinition.ReadExtendedCliAssembly(bytes).WriteExtendedCliAssembly().SequenceEqual(bytes))
            throw new Exception("imported interface relationship snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "InterfaceEdgeProvider.dll"), providerBytes);
        File.WriteAllBytes(Path.Combine(output, "InterfaceEdgeConsumer.dll"), bytes);
        var wrong = new AssemblyBuilder(provider.Identity, core);
        var wrongType = wrong.AddClass("Example", "Reader");
        var wrongEcho = wrong.AddGenericClass("Example", "Echoer", ["T"]);
        var wrongEchoMethod = wrongEcho.AddInstanceMethod("Echo", new(SignatureType.TypeParameter(0), [SignatureType.TypeParameter(0)]));
        wrongEchoMethod.LoadArgument(1);
        wrongEchoMethod.Return();
        var wrongRead = wrongType.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        wrongRead.LoadConstant(42);
        wrongRead.Return();
        File.WriteAllBytes(Path.Combine(output, "NotInterfaceProvider.dll"), wrong.WriteExtendedCliAssembly());
        Console.WriteLine("PASS imported interface inheritance/implementation and snapshot");
    }
}
