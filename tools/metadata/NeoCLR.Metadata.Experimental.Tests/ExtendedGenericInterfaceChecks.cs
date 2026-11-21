using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericInterfaceChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("GenericInterfaces", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var root = graph.AddGenericInterface("Example", "Root", ["T"]);
        root.SetVariance(0, GenericVariance.Covariant);
        var slot = root.AddInterfaceMethod("Read", new(SignatureType.TypeParameter(0), []));
        var derived = graph.AddGenericInterface("Example", "Derived", ["T"]);
        derived.SetVariance(0, GenericVariance.Covariant);
        derived.AddBaseInterface(root.MakeGenericInstance(SignatureType.TypeParameter(0)));
        var box = graph.AddClass("Example", "Box");
        box.AddInterfaceImplementation(derived.MakeGenericInstance(PrimitiveType.Int32));
        var ctor = box.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); ctor.Return();
        var read = box.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
        read.LoadConstant(42); read.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(ctor); main.CallVirtual(slot.MakeConstructedReference([PrimitiveType.Int32])); main.Return();
        var animal = graph.AddClass("Example", "Animal");
        var animalCtor = animal.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); animalCtor.Return();
        var dog = graph.AddClass("Example", "Dog", animal);
        var dogCtor = dog.AddConstructor(new MethodSignature(PrimitiveType.Void, []));
        dogCtor.LoadArgument(0); dogCtor.Call(animalCtor); dogCtor.Return();
        var dogBox = graph.AddClass("Example", "DogBox");
        dogBox.AddInterfaceImplementation(derived.MakeGenericInstance(dog));
        var dogBoxCtor = dogBox.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); dogBoxCtor.Return();
        var dogRead = dogBox.AddInstanceMethod("Read", new(dog, [])); dogRead.NewObject(dogCtor); dogRead.Return();
        var covariant = graph.AddFunction("CovariantMain", new(PrimitiveType.Int32, []));
        covariant.NewObject(dogBoxCtor); covariant.CallVirtual(slot.MakeConstructedReference([animal]));
        covariant.Emit(OpCode.Pop); covariant.LoadConstant(42); covariant.Return();
        var sink = graph.AddGenericInterface("Example", "Sink", ["T"]);
        sink.SetVariance(0, GenericVariance.Contravariant);
        var put = sink.AddInterfaceMethod("Put", new(PrimitiveType.Int32, [SignatureType.TypeParameter(0)]));
        var receiver = graph.AddClass("Example", "Receiver"); receiver.AddInterfaceImplementation(sink.MakeGenericInstance(animal));
        var receiverCtor = receiver.AddConstructor(new MethodSignature(PrimitiveType.Void, [])); receiverCtor.Return();
        var putBody = receiver.AddInstanceMethod("Put", new(PrimitiveType.Int32, [animal])); putBody.LoadConstant(42); putBody.Return();
        var contravariant = graph.AddFunction("ContravariantMain", new(PrimitiveType.Int32, []));
        contravariant.NewObject(receiverCtor); contravariant.NewObject(dogCtor);
        contravariant.CallVirtual(put.MakeConstructedReference([dog])); contravariant.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var name in new[] { "Root`1", "Derived`1" })
            if (snapshot.MainModule.Types.Single(t => t.Name == name).GenericParameterVariance![0] != GenericVariance.Covariant)
                throw new Exception("variance lost");
        if (snapshot.MainModule.Types.Single(t => t.Name == "Sink`1").GenericParameterVariance![0] != GenericVariance.Contravariant)
            throw new Exception("contravariance lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("generic interface snapshot changed");
        var cli = Assembly.Load(image);
        foreach (var name in new[] { "Main", "CovariantMain", "ContravariantMain" })
            if ((int)cli.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR generic interface dispatch differs: " + name);
        File.WriteAllBytes(Path.Combine(output, "GenericInterfaces.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var parameterOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.GenericParam);
        var interfaceOffset = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.InterfaceImpl);
        var openSignature = Enumerable.Range(1, md.GetTableRowCount(TableIndex.TypeSpec))
            .Select(i => md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(i)).Signature)
            .Single(h => md.GetBlobBytes(h) is [0x15, 0x12, _, 1, 0x13, 0]);
        var scopeOffset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob)
            + MetadataTokens.GetHeapOffset(openSignature) + 6;
        foreach (var (name, offset, value) in new[] {
            ("InvalidVariance", parameterOffset + 2, (byte)3),
            ("InvalidInterfaceScope", scopeOffset, (byte)1),
            ("BareGenericInterface", interfaceOffset + 2, (byte)(MetadataTokens.GetRowNumber(md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == "Root`1")) << 2))
        })
        {
            var bad = (byte[])image.Clone();
            bad[offset] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed generic interface admitted: " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS generic interface variance, constructed inheritance, dispatch and CLR control");
    }
}
