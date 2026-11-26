using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedOwnedBaseChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var identity = new AssemblyIdentity("OwnedBases", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(identity, identity);
        var root = graph.AddNativeObjectRoot();
        root.AddConstructor([], MethodVisibility.Protected).Return();
        var text = root.AddNativeObjectSlot("ToString", new(PrimitiveType.String, []));
        text.Emit(OpCode.Ldstr, "root");
        text.Return();
        var equals = root.AddNativeObjectSlot("Equals", new(PrimitiveType.Boolean, [root]));
        equals.Emit(OpCode.Ldc_Bool, false);
        equals.Return();
        var hash = root.AddNativeObjectSlot("GetHashCode", new(PrimitiveType.Int32, []));
        hash.LoadConstant(7);
        hash.Return();
        var foundation = graph.AddClass("System", "ValueType", root);
        foundation.SetAbstractClass();
        var enumBase = graph.AddClass("System", "Enum", foundation);
        enumBase.SetAbstractClass();
        var reference = graph.AddClass("Example", "Reference");
        var referenceCtor = reference.AddConstructor([]);
        referenceCtor.Return();
        var payload = graph.AddValueType("Example", "Payload");
        var field = payload.AddField("Value", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = payload.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32]));
        ctor.LoadArgument(0);
        ctor.LoadArgument(1);
        ctor.StoreField(field);
        ctor.Return();
        var choice = graph.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var main = graph.AddFunction("RootValue", new(PrimitiveType.Int32, []));
        main.NewObject(referenceCtor);
        main.Emit(OpCode.Pop);
        main.LoadConstant(42);
        main.NewObject(ctor);
        main.LoadField(field);
        main.GetILGenerator().ConvertToEnum(choice);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        using var pe = new PEReader(new MemoryStream(image));
        var metadata = pe.GetMetadataReader();
        if (metadata.AssemblyReferences.Count != 0) throw new Exception("owned ancestry acquired external references");
        foreach (var (name, expected) in new[] { ("Reference", "Object"), ("Payload", "ValueType"), ("Choice", "Enum") })
        {
            var row = metadata.TypeDefinitions.Select(metadata.GetTypeDefinition).Single(t => metadata.GetString(t.Name) == name);
            if (row.BaseType.Kind != HandleKind.TypeDefinition ||
                metadata.GetString(metadata.GetTypeDefinition((TypeDefinitionHandle)row.BaseType).Name) != expected)
                throw new Exception("wrong owned base: " + name);
        }
        File.WriteAllBytes(Path.Combine(output, "OwnedBases.dll"), image);
        var missing = new AssemblyBuilder(new("MissingFoundation", new(1, 0, 0, 0)), new("MissingFoundation", new(1, 0, 0, 0)));
        missing.AddValueType("Example", "Payload");
        try
        {
            missing.WriteExtendedCliAssembly();
            throw new Exception("accepted missing owned ValueType");
        }
        catch (InvalidDataException error) when (error.Message.Contains("missing owned core type: System.ValueType")) { }
        Console.WriteLine("PASS implicit core ancestry uses owned TypeDefs without AssemblyRefs");
    }
}
