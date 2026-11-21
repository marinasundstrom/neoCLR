using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedCarrierStorageChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("CarrierStorage", new(1, 0, 0, 0)), new(host.Name!, host.Version!));
        var carrier = graph.AddValueType("Example", "Carrier");
        var payload = carrier.AddNestedValueType("Payload");
        var number = payload.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var payloadCtor = payload.AddConstructor([PrimitiveType.Int32]);
        payloadCtor.LoadArgument(0); payloadCtor.LoadArgument(1); payloadCtor.StoreField(number); payloadCtor.Return();
        var tag = carrier.AddField("Tag", PrimitiveType.Byte, FieldVisibility.Public);
        var item = carrier.AddField("Item", payload, FieldVisibility.Public);
        var ctor = carrier.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32, payload]));
        ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(tag);
        ctor.LoadArgument(0); ctor.LoadArgument(2); ctor.StoreField(item); ctor.Return();
        var main = graph.AddFunction("StorageMain", new(PrimitiveType.Int32, []));
        var original = main.DeclareLocal(carrier);
        var copy = main.DeclareLocal(carrier);
        main.LoadConstant(257); main.LoadConstant(41); main.NewObject(payloadCtor); main.NewObject(ctor); main.StoreLocal(original);
        main.LoadLocal(original); main.StoreLocal(copy);
        main.LoadLocalAddress(original); main.Emit(OpCode.Ldflda, item); main.LoadConstant(99); main.StoreField(number);
        main.LoadLocal(copy); main.LoadField(item); main.LoadField(number);
        main.LoadLocal(copy); main.LoadField(tag); main.Emit(OpCode.Add); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        foreach (var bytes in new[] { graph.Write(), image })
            if (!Equals(Assembly.Load(bytes).ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("byte truncation/value field copy differs");
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image).MainModule.Types.Single(t => t.Name == "Carrier");
        if (!loaded.Fields.Single(f => f.Name == "Item").TryGetSignature(out var signature) || signature!.ReferencedType?.Name != "Payload")
            throw new Exception("payload signature lost");
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var field = md.FieldDefinitions.Select(md.GetFieldDefinition).Single(f => md.GetString(f.Name) == "Item");
        int blob = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(field.Signature);
        // Three-byte FIELD signature: length, FIELD, VALUETYPE, TypeDefOrRef.
        int tokenOffset = blob + 3;
        var cycle = (byte[])image.Clone();
        cycle[tokenOffset] = 8; // Carrier TypeDef row 2, creating direct inline recursion.
        try { AssemblyDefinition.ReadExtendedCliAssembly(cycle); throw new Exception("recursive storage accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "CarrierStorage.dll"), image);
        File.WriteAllText(Path.Combine(output, "CarrierStorage.report.json"), JsonSerializer.Serialize(new { TokenOffset = tokenOffset }) + "\n");
    }
}
