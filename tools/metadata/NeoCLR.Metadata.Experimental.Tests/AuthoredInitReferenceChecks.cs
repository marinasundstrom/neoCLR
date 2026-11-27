using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Security.Cryptography;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class AuthoredInitReferenceChecks
{
    internal static void RunRaven(string providerPath, string output)
    {
        var bytes = File.ReadAllBytes(providerPath);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(bytes);
        var type = snapshot.MainModule.Types.Single(t => t.Name == "Settings`1");
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(new("SymbolRavenInitHarness", new(1, 0, 0, 0)), core);
        var owner = graph.CreateTypeReference(snapshot.Identity, core, Convert.ToHexString(SHA256.HashData(bytes)), type.Namespace, type.Name, 1);
        var t = SignatureType.TypeParameter(0);
        var ctor = graph.CreateMethodReference(owner, ".ctor", new(PrimitiveType.Void, [t]));
        var setter = graph.CreateMethodReference(owner, "set_Value", new(PrimitiveType.Void, [t]), isInitOnly: true);
        var getter = graph.CreateMethodReference(owner, "get_Value", new(t, []));
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(0);
        main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        main.Emit(OpCode.Dup);
        main.LoadConstant(42);
        main.Call(setter.MakeConstructedReference([PrimitiveType.Int32]));
        main.Call(getter.MakeConstructedReference([PrimitiveType.Int32]));
        main.Return();
        graph.EntryPoint = main;
        File.WriteAllBytes(output, graph.WriteExtendedCliAssembly());
        Console.WriteLine("PASS symbol-only Raven init harness emission");
    }

    internal static void Run(string output)
    {
        ExtendedImportedInitChecks.Run(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var dependency = new AssemblyIdentity("InitProvider", new(1, 0, 0, 0));
        var hash = Convert.ToHexString(SHA256.HashData(File.ReadAllBytes(Path.Combine(output, "Provider.dll"))));
        var graph = new AssemblyBuilder(new("SymbolInitConsumer", new(1, 0, 0, 0)), core);
        foreach (bool generic in new[] { false, true })
        {
            var owner = graph.CreateTypeReference(dependency, core, hash, "Example", generic ? "Box`1" : "Plain", generic ? 1 : 0);
            SignatureType t = generic ? SignatureType.TypeParameter(0) : PrimitiveType.Int32;
            var signature = new MethodSignature(PrimitiveType.Void, [t]);
            var setter = graph.CreateMethodReference(owner, "set_Value", signature, isInitOnly: true);
            if (!ReferenceEquals(setter, graph.CreateMethodReference(owner, "set_Value", signature, isInitOnly: true)))
                throw new Exception("init reference was not interned");
            Reject<InvalidDataException>(() => graph.CreateMethodReference(owner, "set_Value", signature));
            graph.CreateMethodReference(owner, "set_Ordinary", signature);
            Reject<InvalidDataException>(() => graph.CreateMethodReference(owner, "set_Ordinary", signature, isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, "Static", signature, isStatic: true, isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, ".ctor", signature, isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, "Empty", new(PrimitiveType.Void, []), isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, "Result", new(PrimitiveType.Int32, [t]), isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, "Unit", new(PrimitiveType.Void, [t], noResult: false), isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, "Generic", new(PrimitiveType.Void, [t], ["U"]), isInitOnly: true));
            Reject<ArgumentException>(() => graph.CreateMethodReference(owner, "ByRef", new(PrimitiveType.Void, [SignatureType.ByReference(t)]), isInitOnly: true));
            var ctor = graph.CreateMethodReference(owner, ".ctor", new(PrimitiveType.Void, []));
            var getter = graph.CreateMethodReference(owner, "get_Value", new(t, []));
            var main = graph.AddFunction(generic ? "GenericMain" : "PlainMain", new(PrimitiveType.Int32, []));
            if (generic) main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32])); else main.NewObject(ctor);
            main.Emit(OpCode.Dup);
            main.LoadConstant(42);
            if (generic) { main.Call(setter.MakeConstructedReference([PrimitiveType.Int32])); main.Call(getter.MakeConstructedReference([PrimitiveType.Int32])); }
            else { main.Call(setter); main.Call(getter); }
            main.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("symbol-only init snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var setters = metadata.MemberReferences.Select(metadata.GetMemberReference).Where(m => metadata.GetString(m.Name) == "set_Value").ToArray();
        if (setters.Length != 2 || setters.Any(m => metadata.GetBlobBytes(m.Signature)[2] != 0x1f))
            throw new Exception("symbol-only setter modifier missing");
        File.WriteAllBytes(Path.Combine(output, "SymbolConsumer.dll"), image);
        var runtime = System.Reflection.Assembly.Load(image);
        foreach (var name in new[] { "PlainMain", "GenericMain" })
            if ((int)runtime.ManifestModule.GetMethod(name)!.Invoke(null, null)! != 42)
                throw new Exception("symbol-only CLR execution differs");
        Console.WriteLine("PASS symbol-only init contracts, conflicts, snapshots and CLR execution");
    }

    private static void Reject<T>(Action action) where T : Exception
    {
        try { action(); }
        catch (T) { return; }
        throw new Exception("expected " + typeof(T).Name);
    }
}
