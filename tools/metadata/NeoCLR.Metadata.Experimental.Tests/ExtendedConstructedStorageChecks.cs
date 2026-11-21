using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedConstructedStorageChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("ConstructedStorage", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var box = graph.AddGenericClass("Example", "Box", ["T"]);
        var t = SignatureType.TypeParameter(0);
        var value = box.AddField("Value", t, FieldVisibility.Public);
        var boxCtor = box.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        boxCtor.LoadArgument(0); boxCtor.LoadArgument(1); boxCtor.StoreField(value.MakeConstructedReference(t)); boxCtor.Return();
        var holder = graph.AddGenericClass("Example", "Holder", ["T"]);
        var stored = holder.AddField("Stored", box.MakeGenericInstance(t), FieldVisibility.Public);
        var ctor = holder.AddConstructor(new MethodSignature(PrimitiveType.Void, [box.MakeGenericInstance(t)]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(stored.MakeConstructedReference(t)); ctor.Return();
        var main = graph.AddFunction("Example", "Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.NewObject(boxCtor.MakeConstructedReference([PrimitiveType.Int32]));
        main.NewObject(ctor.MakeConstructedReference([PrimitiveType.Int32]));
        main.LoadField(stored.MakeConstructedReference(PrimitiveType.Int32));
        main.LoadField(value.MakeConstructedReference(PrimitiveType.Int32)); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("constructed storage snapshot changed");
        var field = snapshot.MainModule.Types.Single(x => x.Name == "Holder`1").Fields.Single();
        if (!field.TryGetSignature(out var signature) || signature!.ReferencedGenericInstance?.TypeArguments.Single().TypeParameterIndex != 0)
            throw new Exception("constructed field lost formal owner argument");
        var cli = Assembly.Load(image);
        if ((int)cli.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR constructed storage differs");
        File.WriteAllBytes(Path.Combine(output, "ConstructedStorage.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var handle = md.FieldDefinitions.Select(md.GetFieldDefinition).Single(f => md.GetString(f.Name) == "Stored").Signature;
        var bytes = md.GetBlobBytes(handle);
        if (!bytes.SequenceEqual(new byte[] { 6, 0x15, 0x12, 8, 1, 0x13, 0 })) throw new Exception("unexpected constructed FIELD signature");
        var offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(handle) + 1;
        foreach (var (name, index, replacement) in new[] { ("WrongScope", 6, (byte)1), ("WrongCategory", 2, (byte)0x11), ("WrongArity", 4, (byte)2) })
        {
            var invalid = (byte[])image.Clone(); invalid[offset + index] = replacement;
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), invalid);
        }
        Console.WriteLine("PASS constructed FIELD owner scope, snapshot, malformed signatures and exact CLR execution");
    }
}
