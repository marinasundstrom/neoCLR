using System.Reflection;
using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedPropertyChecks
{
    internal static void Run(string output)
    {
        var name = typeof(object).Assembly.GetName();
        var graph = new AssemblyBuilder(new("ExtendedProperties", new(1, 0, 0, 0)),
            new(name.Name!, name.Version!, "", Convert.ToHexString(name.GetPublicKeyToken()!)));
        var cell = graph.AddClass("Example", "PropertyCell");
        var field = cell.AddField("storage", PrimitiveType.Int32, FieldVisibility.Private);
        var ctor = cell.AddConstructor([]);
        ctor.Return();
        var getter = cell.AddInstanceMethod("get_Value", new(PrimitiveType.Int32, []));
        getter.LoadArgument(0);
        getter.LoadField(field);
        getter.Return();
        var setter = cell.AddInstanceMethod("set_Value", new(PrimitiveType.Void, [PrimitiveType.Int32]));
        setter.LoadArgument(0);
        setter.LoadArgument(1);
        setter.StoreField(field);
        setter.Return();
        cell.AddProperty("Value", PrimitiveType.Int32, getter, setter);
        var text = cell.AddMethod("get_Text", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "property");
        text.Return();
        cell.AddProperty("Text", PrimitiveType.String, text);
        var main = graph.AddFunction("PropertyMain", new(PrimitiveType.Int32, []));
        var local = main.DeclareLocal(cell);
        main.NewObject(ctor);
        main.StoreLocal(local);
        main.LoadLocal(local);
        main.LoadConstant(42);
        main.GetILGenerator().Call(setter);
        main.LoadLocal(local);
        main.GetILGenerator().Call(getter);
        main.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var assembly = Assembly.Load(image);
            var type = assembly.GetType("Example.PropertyCell")!;
            var instance = Activator.CreateInstance(type);
            type.GetProperty("Value")!.SetValue(instance, 42);
            if (!Equals(type.GetProperty("Value")!.GetValue(instance), 42) ||
                !Equals(type.GetProperty("Text")!.GetValue(null), "property"))
                throw new Exception("CLI property reflection comparison failed");
        }
        var tuple = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Boolean]);
        var indexed = cell.AddInstanceMethod("get_Item", new(tuple, [tuple]));
        indexed.LoadArgument(1);
        indexed.Return();
        cell.AddProperty("Item", tuple, indexed);
        var contract = graph.AddInterface("Example", "IProperty");
        var read = contract.AddInterfaceMethod("get_Number", new(PrimitiveType.Int32, []));
        contract.AddProperty("Number", PrimitiveType.Int32, read);
        var valueOwner = graph.AddValueType("Example", "PropertyValue");
        var valueGetter = valueOwner.AddInstanceMethod("get_Number", new(PrimitiveType.Int32, []));
        valueGetter.LoadConstant(42);
        valueGetter.Return();
        valueOwner.AddProperty("Number", PrimitiveType.Int32, valueGetter);
        var extended = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        var property = snapshot.MainModule.Types.Single(t => t.Name == "PropertyCell").Properties.First();
        if (!property.TryGetSignature(out var value, out var indices, out bool isStatic) ||
            value!.Primitive != PrimitiveType.Int32 || indices.Count != 0 || isStatic ||
            property.GetMethod!.Name != "get_Value" || property.SetMethod!.Name != "set_Value")
            throw new Exception("property signature/accessors lost");
        var loadedIndex = snapshot.MainModule.Types.Single(t => t.Name == "PropertyCell").Properties.Last();
        if (!loadedIndex.TryGetSignature(out var indexedType, out var indexTypes, out _) ||
            indexedType!.Tuple is null || indexTypes.Count != 1 || indexTypes[0] != indexedType)
            throw new Exception("structural indexed property lost");
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        int start = pe.PEHeaders.MetadataStartOffset;
        int map = start + md.GetTableMetadataOffset(TableIndex.PropertyMap);
        int propertyRow = start + md.GetTableMetadataOffset(TableIndex.Property);
        int semantics = start + md.GetTableMetadataOffset(TableIndex.MethodSemantics);
        int valueSignature = start + md.GetHeapMetadataOffset(HeapIndex.Blob) +
            MetadataTokens.GetHeapOffset(md.GetPropertyDefinition(MetadataTokens.PropertyDefinitionHandle(1)).Signature) + 1;
        foreach (var (position, invalidValue) in new (int, ushort)[] {
            (map, 1), (map + 2, 0), (map + 6, 1), (propertyRow, 1), (semantics, 3), (semantics + 2, 0), (semantics + 2, 1), (semantics + 4, 2) })
        {
            var invalid = (byte[])extended.Clone();
            BinaryPrimitives.WriteUInt16LittleEndian(invalid.AsSpan(position), invalidValue);
            Reject(invalid);
        }
        foreach (var (position, invalidValue) in new (int, byte)[] { (valueSignature, 0x08), (valueSignature + 2, 0x0e) })
        {
            var invalid = (byte[])extended.Clone();
            invalid[position] = invalidValue;
            Reject(invalid);
        }
        File.WriteAllText(Path.Combine(output, "Properties.report.json"), JsonSerializer.Serialize(new {
            Map = map, Property = propertyRow, Semantics = semantics, ValueSignature = valueSignature
        }) + "\n");
        File.WriteAllBytes(Path.Combine(output, "Properties.dll"), extended);
    }

    private static void Reject(byte[] image)
    {
        try
        {
            AssemblyDefinition.ReadExtendedCliAssembly(image);
        }
        catch (InvalidDataException) { return; }
        throw new Exception("malformed property metadata admitted");
    }
}
