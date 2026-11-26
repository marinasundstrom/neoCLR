using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTypeHandleBindingChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("TypeHandleBinding", new(1, 0, 0, 0)), new("System.Runtime", new(10, 0, 0, 0)));
        var value = graph.AddValueType("System", "RuntimeTypeHandle"); value.SetNativePrimitive(PrimitiveType.RuntimeTypeHandle);
        graph.AddValueType("System", "Int32").SetNativePrimitive(PrimitiveType.Int32);
        var holder = graph.AddClass("Example", "Holder");
        var field = holder.AddField("Stored", value, FieldVisibility.Public, isReadOnly: true);
        var ctor = holder.AddConstructor(new MethodSignature(PrimitiveType.Void, [value]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(field); ctor.Return();
        var echo = graph.AddFunction("Echo", new(value, [value]));
        echo.LoadArgument(0); echo.NewObject(ctor); echo.LoadField(field); echo.Return();
        var token = graph.AddFunction("Token", new(value, []));
        token.GetILGenerator().LoadTypeToken(PrimitiveType.Int32); token.Return();
        var roundtrip = graph.AddFunction("Roundtrip", new(value, []));
        roundtrip.Call(token); roundtrip.Call(echo); roundtrip.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.Call(token); main.Call(echo); main.Emit(OpCode.Pop); main.LoadConstant(42); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (snapshot.MainModule.Types.Single(t => t.Name == "RuntimeTypeHandle").NativePrimitive != PrimitiveType.RuntimeTypeHandle || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("TypeHandle binding lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        if (!md.GetBlobBytes(md.GetFieldDefinition(md.FieldDefinitions.Single()).Signature).SequenceEqual(new byte[] { 6, 0x11, 8 }))
            throw new Exception("TypeHandle field must use ordinary VALUETYPE token");
        // A local intrinsic handle declaration intentionally differs from the CLR's core handle identity.
        // Execute token flows in neoCLR; ordinary CLR loading still inspects the nominal tables.
        _ = Assembly.Load(image);
        File.WriteAllBytes(Path.Combine(output, "TypeHandleBinding.dll"), image);
        // Locate the handle binding by its exact TypeDef token and storage kind.
        int marker = -1;
        for (int i = 0; i + 8 <= image.Length; i++)
            if (image.AsSpan(i, 8).SequenceEqual(new byte[] { 2, 0, 0, 2, 0x83, 0, 0, 0 })) { marker = i; break; }
        if (marker < 0) throw new Exception("missing TypeHandle binding record");
        foreach (var (name, offset, replacement) in new[] { ("WrongKind", 4, (byte)0x80), ("WrongFlags", 5, (byte)2) })
        {
            var bad = (byte[])image.Clone(); bad[marker + offset] = replacement;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("accepted " + name); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, name + ".dll"), bad);
        }
        var missing = new AssemblyBuilder(new("Missing", new(1, 0, 0, 0)), graph.CoreLibrary);
        var unbound = missing.AddValueType("System", "RuntimeTypeHandle");
        var identity = missing.AddFunction("Echo", new(unbound, [unbound])); identity.LoadArgument(0); identity.Return();
        try { missing.WriteExtendedCliAssembly(); throw new Exception("TypeHandle accepted without explicit binding"); }
        catch (InvalidDataException) { }
        var consumer = new AssemblyBuilder(new("ImportedTypeHandles", new(1, 0, 0, 0)), graph.Identity);
        var importedEcho = consumer.AddFunction("ImportedEcho", new(PrimitiveType.RuntimeTypeHandle, [PrimitiveType.RuntimeTypeHandle]));
        importedEcho.LoadArgument(0); importedEcho.Return();
        var importedMain = consumer.AddFunction("ImportedMain", new(PrimitiveType.Int32, []));
        importedMain.GetILGenerator().LoadTypeToken(PrimitiveType.Int32);
        importedMain.Call(importedEcho); importedMain.Emit(OpCode.Pop);
        importedMain.LoadConstant(42); importedMain.Return();
        var consumerImage = consumer.WriteExtendedCliAssembly();
        using (var consumerPe = new PEReader(new MemoryStream(consumerImage)))
        {
            var metadata = consumerPe.GetMetadataReader();
            var reference = metadata.TypeReferences.Single();
            var declaration = metadata.GetTypeReference(reference);
            var signature = metadata.GetBlobBytes(metadata.GetMethodDefinition(metadata.MethodDefinitions.First()).Signature);
            byte coded = (byte)((MetadataTokens.GetRowNumber(reference) << 2) | 1);
            if (metadata.GetString(declaration.Name) != "RuntimeTypeHandle" ||
                !signature.SequenceEqual(new byte[] { 0, 1, 0x11, coded, 0x11, coded }))
                throw new Exception("imported handle must use scoped VALUETYPE TypeRef");
            var wrongCategory = consumerImage.ToArray();
            var signatureHandle = metadata.GetMethodDefinition(metadata.MethodDefinitions.First()).Signature;
            int signatureOffset = consumerPe.PEHeaders.MetadataStartOffset + metadata.GetHeapMetadataOffset(HeapIndex.Blob)
                + MetadataTokens.GetHeapOffset(signatureHandle) + 1; // This bounded signature has a one-byte length.
            wrongCategory[signatureOffset + 2] = 0x12;
            wrongCategory[signatureOffset + 4] = 0x12;
            File.WriteAllBytes(Path.Combine(output, "ImportedHandleWrongCategory.dll"), wrongCategory);
        }
        if (!AssemblyDefinition.ReadExtendedCliAssembly(consumerImage).WriteExtendedCliAssembly().SequenceEqual(consumerImage))
            throw new Exception("imported handle snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "ImportedTypeHandles.dll"), consumerImage);
        Console.WriteLine("PASS TypeHandle binding, nominal signatures/token flows, snapshot, CLR image loading and invalid bindings");
    }
}
