using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedImportedInitChecks
{
    internal static void RunRaven(string providerPath, string output)
    {
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = AssemblyDefinition.ReadExtendedCliAssembly(File.ReadAllBytes(providerPath));
        var type = provider.MainModule.Types.Single(t => t.Name == "Settings`1");
        var graph = new AssemblyBuilder(new("RavenInitHarness", new(1, 0, 0, 0)), core);
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var ctor = graph.ImportReference(type.Methods.Single(m => m.Name == ".ctor"), core);
        var setter = graph.ImportReference(type.Methods.Single(m => m.Name == "set_Value"), core);
        var getter = graph.ImportReference(type.Methods.Single(m => m.Name == "get_Value"), core);
        main.LoadConstant(0);
        main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        main.Emit(OpCode.Dup);
        main.LoadConstant(42);
        main.Call(setter.MakeConstructedReference([PrimitiveType.Int32]));
        main.Call(getter.MakeConstructedReference([PrimitiveType.Int32]));
        main.Return();
        graph.EntryPoint = main;
        File.WriteAllBytes(output, graph.WriteExtendedCliAssembly());
        Console.WriteLine("PASS authored harness retains Raven provider init modifier");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        byte[] Provider(bool init)
        {
            var graph = new AssemblyBuilder(new("InitProvider", new(1, 0, 0, 0)), core);
            foreach (bool generic in new[] { false, true })
            {
                var owner = generic ? graph.AddGenericClass("Example", "Box", ["T"]) : graph.AddClass("Example", "Plain");
                SignatureType t = generic ? SignatureType.TypeParameter(0) : PrimitiveType.Int32;
                var field = owner.AddField("Stored", t);
                var ctor = owner.AddConstructor([]);
                ctor.Return();
                var setter = owner.AddInstanceMethod("set_Value", new(PrimitiveType.Void, [t]));
                setter.LoadArgument(0);
                setter.LoadArgument(1);
                if (generic) setter.StoreField(field.MakeConstructedReference(t)); else setter.StoreField(field);
                setter.Return();
                var getter = owner.AddInstanceMethod("get_Value", new(t, []));
                getter.LoadArgument(0);
                if (generic) getter.LoadField(field.MakeConstructedReference(t)); else getter.LoadField(field);
                getter.Return();
                owner.AddProperty("Value", t, getter, setter, isInitOnly: init);
            }
            return graph.WriteExtendedCliAssembly();
        }
        byte[] Consumer(byte[] provider)
        {
            var graph = new AssemblyBuilder(new("InitConsumer", new(1, 0, 0, 0)), core);
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(provider);
            foreach (var type in snapshot.MainModule.Types)
            {
                var main = graph.AddFunction(type.Name == "Plain" ? "PlainMain" : "GenericMain", new(PrimitiveType.Int32, []));
                var ctor = graph.ImportReference(type.Methods.Single(m => m.Name == ".ctor"), core);
                var setter = graph.ImportReference(type.Methods.Single(m => m.Name == "set_Value"), core);
                var getter = graph.ImportReference(type.Methods.Single(m => m.Name == "get_Value"), core);
                if (type.Name == "Plain") main.NewObject(ctor);
                else main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
                main.Emit(OpCode.Dup);
                main.LoadConstant(42);
                if (type.Name == "Plain") { main.Call(setter); main.Call(getter); }
                else { main.Call(setter.MakeConstructedReference([PrimitiveType.Int32])); main.Call(getter.MakeConstructedReference([PrimitiveType.Int32])); }
                main.Return();
            }
            var image = graph.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("imported init snapshot changed");
            return image;
        }
        var provider = Provider(true);
        var ordinary = Provider(false);
        var consumer = Consumer(provider);
        File.WriteAllBytes(Path.Combine(output, "Provider.dll"), provider);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), consumer);
        File.WriteAllBytes(Path.Combine(output, "OrdinaryProvider.dll"), ordinary);
        File.WriteAllBytes(Path.Combine(output, "MissingModifier.dll"), Consumer(ordinary));
        using var pe = new PEReader(new MemoryStream(consumer));
        var metadata = pe.GetMetadataReader();
        foreach (var handle in metadata.MemberReferences)
        {
            var member = metadata.GetMemberReference(handle);
            if (metadata.GetString(member.Name) != "set_Value") continue;
            var signature = metadata.GetBlobBytes(member.Signature);
            if (signature[2] != 0x1f) throw new Exception("missing imported init modifier");
            string owner = member.Parent.Kind == HandleKind.TypeReference ? "Plain" : "Generic";
            int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob)
                + MetadataTokens.GetHeapOffset(member.Signature) + 1;
            foreach (var (name, position, value) in new[] {
                ("Optional", 2, (byte)0x20), ("WrongMarker", 3, (byte)5),
                ("NonVoid", 4, (byte)8), ("Static", 0, (byte)0) })
            {
                var bad = consumer.ToArray();
                bad[offset + position] = value;
                try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
                catch (InvalidDataException) { }
                File.WriteAllBytes(Path.Combine(output, name + owner + ".dll"), bad);
            }
        }
        var runtimeProvider = System.Reflection.Assembly.Load(provider);
        System.Runtime.Loader.AssemblyLoadContext.Default.Resolving += (_, name) => name.Name == "InitProvider" ? runtimeProvider : null;
        var runtimeConsumer = System.Reflection.Assembly.Load(consumer);
        foreach (var name in new[] { "PlainMain", "GenericMain" })
            if ((int)runtimeConsumer.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("CLR imported init result differs");
        Console.WriteLine("PASS imported plain/generic init snapshots and CLR execution");
    }
}
