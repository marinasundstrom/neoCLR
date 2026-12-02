using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedEnumAttributeChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var graph = new AssemblyBuilder(new("EnumAttributes", new(1, 0, 0, 0)), core);
        var choice = graph.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        choice.AddEnumMember("Negative", -1);
        var attributeBase = graph.CreateTypeReference(core, core, new string('0', 64), "System", "Attribute");
        graph.DeclareFieldlessClassBase(attributeBase);
        var marker = graph.AddClass("Example", "MarkerAttribute", attributeBase);
        var field = marker.AddField("Value", choice, FieldVisibility.Public);
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [choice]));
        var il = ctor.GetILGenerator();
        il.LoadArgument(0);
        il.Call(graph.CreateMethodReference(attributeBase, ".ctor", new(PrimitiveType.Void, []), visibility: MethodVisibility.Protected));
        il.LoadArgument(0);
        // Attribute data is -1. Instantiation with that value must fail, inspection must not.
        il.LoadConstant(42);
        il.LoadArgument(1);
        il.ConvertFromEnum(choice);
        il.LoadConstant(1);
        ctor.Emit(OpCode.Add);
        ctor.Emit(OpCode.Div);
        il.ConvertToEnum(choice);
        il.StoreField(field);
        il.Return();
        var tagged = graph.AddClass("Example", "Tagged");
        tagged.AddCustomAttribute(new(ctor.Definition, [new(choice, -1)]));
        var main = graph.AddFunction("EnumAttributeMain", new(PrimitiveType.Int32, []));
        main.LoadConstant(0);
        main.GetILGenerator().ConvertToEnum(choice);
        main.NewObject(ctor);
        main.LoadField(field);
        main.GetILGenerator().ConvertFromEnum(choice);
        main.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var reflected = Assembly.Load(image);
            var argument = reflected.GetType("Example.Tagged")!.GetCustomAttributesData().Single().ConstructorArguments.Single();
            if (argument.ArgumentType != reflected.GetType("Example.Choice") || !Equals(argument.Value, -1))
                throw new Exception("enum attribute .NET identity/payload differs");
            if (!Equals(reflected.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("explicit enum attribute construction differs");
        }
        var extended = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        var data = loaded.MainModule.Types.Single(t => t.Name == "Tagged").CustomAttributes.Single().GetArguments().Single();
        if (data.Type.ReferencedType?.Resolve().Name != "Choice" || !Equals(data.Value, -1))
            throw new Exception("enum attribute facade lost nominal identity or payload");
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        var attribute = md.GetCustomAttribute(md.CustomAttributes.Single());
        var signature = md.GetMethodDefinition((MethodDefinitionHandle)attribute.Constructor).Signature;
        int blobHeap = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob);
        int signatureOffset = blobHeap + MetadataTokens.GetHeapOffset(signature) + 1;
        // Imported enum identity is checked by the dependency linker. Exercise local
        // non-enum TypeDefs here instead of assuming a TypeRef is invalid.
        var nonEnums = md.TypeDefinitions.Where(h => md.GetString(md.GetTypeDefinition(h).Name) != "Choice")
            .Select(h => checked((byte)(MetadataTokens.GetRowNumber(h) << 2)));
        foreach (byte token in nonEnums.Prepend((byte)0))
        {
            var invalid = (byte[])extended.Clone();
            invalid[signatureOffset + 4] = token;
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("non-enum argument accepted"); }
            catch (Exception error) when (error is InvalidDataException or ArgumentException or NotSupportedException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "EnumAttributes.dll"), extended);
        File.WriteAllText(Path.Combine(output, "EnumAttributes.report.json"), JsonSerializer.Serialize(new { Signature = signatureOffset }) + "\n");
    }
}
