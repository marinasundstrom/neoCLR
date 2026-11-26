using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;

internal static class ExtendedMethodScopedOwnerChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("MethodScopedOwner", new(1, 0, 0, 0)), new(core.Name!, core.Version!));
        var typeParameter = SignatureType.TypeParameter(0);
        var methodParameter = SignatureType.MethodParameter(0);
        var box = graph.AddGenericClass("Example", "Box", ["T"]);
        var field = box.AddField("Value", typeParameter);
        var ctor = box.AddConstructor(new MethodSignature(PrimitiveType.Void, [typeParameter]));
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(field);
        ctor.Return();
        var read = box.AddInstanceMethod("Read", new(typeParameter, []));
        read.LoadArgument(0);
        read.LoadField(field);
        read.Return();
        var roundtrip = graph.AddFunction("Roundtrip", new(methodParameter, [methodParameter], ["U"]));
        roundtrip.LoadArgument(0);
        roundtrip.NewObject(ctor.MakeConstructedReference([methodParameter]));
        roundtrip.Call(read.MakeConstructedReference([methodParameter]));
        roundtrip.Return();
        var callbackShape = SignatureType.Function(new(methodParameter, [methodParameter]));
        var apply = graph.AddFunction("Apply", new(methodParameter, [callbackShape, methodParameter], ["U"]));
        apply.LoadArgument(0);
        apply.LoadArgument(1);
        apply.GetILGenerator().InvokeFunction(callbackShape);
        apply.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.GetILGenerator().BindFunction(SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32])),
            roundtrip.MakeGenericInstance(PrimitiveType.Int32));
        main.LoadConstant(42);
        main.GetILGenerator().Call(apply.MakeGenericInstance(PrimitiveType.Int32));
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        if (!Equals(Assembly.Load(graph.Write()).ManifestModule.GetMethod("Main")!.Invoke(null, null), 42))
            throw new Exception("CLR constructed method-owner dispatch differs");
        File.WriteAllBytes(Path.Combine(output, "MethodScopedOwner.dll"), image);
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        var handle = metadata.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(1)).Signature;
        var bytes = metadata.GetBlobBytes(handle);
        if (bytes[0] != 0x15 || bytes[^2] != 0x1e || bytes[^1] != 0)
            throw new Exception("expected GENERICINST owner with MVAR argument");
        int offset = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob) +
            MetadataTokens.GetHeapOffset(handle) + 1 + bytes.Length - 1;
        var invalid = image.ToArray();
        invalid[offset] = 1;
        File.WriteAllBytes(Path.Combine(output, "WrongScope.dll"), invalid);
        var callableHandle = Enumerable.Range(1, metadata.GetTableRowCount(TableIndex.TypeSpec))
            .Select(i => metadata.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(i)).Signature)
            .Single(h => metadata.GetBlobBytes(h).SequenceEqual(new byte[] { 0x53, 0, 1, 0x1e, 0, 0x1e, 0 }));
        var invokeHandle = metadata.MemberReferences.Select(metadata.GetMemberReference)
            .Single(m => metadata.GetString(m.Name) == "Invoke" &&
                metadata.GetBlobBytes(m.Signature).SequenceEqual(new byte[] { 0x20, 1, 0x1e, 0, 0x1e, 0 })).Signature;
        var wrongCallableScope = image.ToArray();
        foreach (var signature in new[] { callableHandle, invokeHandle })
        {
            var signatureBytes = metadata.GetBlobBytes(signature);
            int start = pe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob)
                + MetadataTokens.GetHeapOffset(signature) + 1;
            for (int i = 0; i < signatureBytes.Length - 1; i++)
                if (signatureBytes[i] == 0x1e) wrongCallableScope[start + i + 1] = 1;
        }
        File.WriteAllBytes(Path.Combine(output, "WrongCallableScope.dll"), wrongCallableScope);
        Console.WriteLine("PASS method-scoped constructed owners, snapshot and CLR control");
    }
}
