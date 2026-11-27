using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedConstructedBaseChecks
{
    internal static void Run(string output)
    {
        var graph = new AssemblyBuilder(new("ConstructedBase", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        graph.AddGenericClass("Example", "Base", ["Left", "Right"]).AddField("other", PrimitiveType.Int32, FieldVisibility.Private);
        var t = SignatureType.TypeParameter(0);
        var parent = graph.AddGenericClass("Example", "Base", ["T"]);
        var stored = parent.AddField("stored", t, FieldVisibility.Private);
        var ctor = parent.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(stored); ctor.Return();
        var read = parent.AddVirtualMethod("Read", new(t, []));
        read.LoadArgument(0); read.LoadField(stored); read.Return();
        var middle = graph.AddGenericClass("Example", "Middle", ["T"]);
        middle.SetBaseType(parent.MakeGenericInstance(t));
        var extra = middle.AddField("extra", PrimitiveType.Int32, FieldVisibility.Public);
        var middleCtor = middle.AddConstructor(new MethodSignature(PrimitiveType.Void, [t]));
        middleCtor.LoadArgument(0); middleCtor.LoadArgument(1); middleCtor.Call(ctor.MakeConstructedReference([t]));
        middleCtor.LoadArgument(0); middleCtor.LoadConstant(2); middleCtor.StoreField(extra); middleCtor.Return();
        var leaf = graph.AddClass("Example", "Leaf", middle.MakeGenericInstance(PrimitiveType.Int32));
        var leafCtor = leaf.AddConstructor([]);
        leafCtor.LoadArgument(0); leafCtor.LoadConstant(40); leafCtor.Call(middleCtor.MakeConstructedReference([PrimitiveType.Int32])); leafCtor.Return();
        var implementation = leaf.AddOverride("Read", new(PrimitiveType.Int32, []));
        implementation.LoadArgument(0); implementation.Call(read.MakeConstructedReference([PrimitiveType.Int32]));
        implementation.LoadArgument(0); implementation.LoadField(extra.MakeConstructedReference(PrimitiveType.Int32)); implementation.Add(); implementation.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.NewObject(leafCtor); main.CallVirtual(read.MakeConstructedReference([PrimitiveType.Int32])); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("constructed base snapshot differs");
        var loaded = Assembly.Load(image);
        if ((int)loaded.ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42)
            throw new Exception("CLR constructed ancestry differs");
        if (loaded.GetType("Example.Leaf")!.BaseType!.GetGenericArguments().Single() != typeof(int))
            throw new Exception("base argument lost");
        Directory.CreateDirectory(output);
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var middleHandle = md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == "Middle`1");
        var signature = md.GetTypeSpecification((TypeSpecificationHandle)md.GetTypeDefinition(middleHandle).BaseType).Signature;
        var bytes = md.GetBlobBytes(signature);
        if (bytes.Length != 6 || bytes[0] != 0x15 || bytes[1] != 0x12 || bytes[4] != 0x13 || bytes[5] != 0)
            throw new Exception("unexpected generic base encoding");
        int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature) + 1;
        void Invalid(string name, int index, byte value)
        {
            var bad = (byte[])image.Clone(); bad[offset + index] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("invalid base admitted: " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Invalid("OutOfScope", 5, 1);
        Invalid("MethodParameter", 4, 0x1e);
        Invalid("Cycle", 2, checked((byte)(MetadataTokens.GetRowNumber(middleHandle) << 2)));
        Console.WriteLine("PASS constructed class ancestry, transitive storage, override, scopes, cycle rejection and snapshots");
    }
}
