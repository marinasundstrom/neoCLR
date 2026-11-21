using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedPointerChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("Pointers", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var owner = graph.AddGenericValueType("Example", "Cell", ["T"]);
        var pointer = SignatureType.PointerTo(SignatureType.TypeParameter(0));
        var field = owner.AddField("Pointer", pointer, FieldVisibility.Public);
        var echo = owner.AddMethod("Echo", new(pointer, [pointer]));
        echo.LoadArgument(0);
        echo.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(owner.MakeGenericInstance(PrimitiveType.Int32));
        main.LoadLocalAddress(local);
        main.InitializeObject(owner.MakeGenericInstance(PrimitiveType.Int32));
        main.LoadLocal(local);
        main.LoadField(field.MakeConstructedReference(PrimitiveType.Int32));
        main.Call(echo.MakeConstructedReference([PrimitiveType.Int32]));
        main.Emit(OpCode.Pop);
        main.LoadConstant(42);
        main.Return();
        foreach (var (name, type) in new[] { ("VoidPointer", SignatureType.PointerTo(PrimitiveType.Void)), ("NestedPointer", SignatureType.PointerTo(SignatureType.PointerTo(PrimitiveType.Int32))) })
        {
            var method = graph.AddFunction(name, new(type, [type]));
            method.LoadArgument(0);
            method.Return();
        }
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var loadedField = snapshot.MainModule.Types.Single(t => t.Name == "Cell`1").Fields.Single();
        if (!loadedField.TryGetSignature(out var loadedType) || loadedType!.PointerElement?.TypeParameterIndex != 0)
            throw new Exception("pointer field facade lost owner scope");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("pointer snapshot changed");
        if ((int)Assembly.Load(image).ManifestModule.GetMethod("Main")!.Invoke(null, null)! != 42) throw new Exception("CLR pointer control differs");
        File.WriteAllBytes(Path.Combine(output, "Pointers.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var signature = md.GetFieldDefinition(md.FieldDefinitions.Single()).Signature;
        var offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signature);
        if (!image.AsSpan(offset, 5).SequenceEqual(new byte[] { 4, 6, 15, 19, 0 })) throw new Exception("unexpected field blob");
        foreach (var (name, position, value) in new[] { ("InvalidTarget", 3, (byte)14), ("OutOfScope", 4, (byte)32) })
        {
            var bad = (byte[])image.Clone();
            bad[offset + position] = value;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("malformed pointer accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        Console.WriteLine("PASS generic pointer storage and parameter/return flow with CLR control");
    }
}
