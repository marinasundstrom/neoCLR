using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFieldAttributeChecks
{
    internal static void VerifyRaven(string path)
    {
        var image = File.ReadAllBytes(path);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var field = md.FieldDefinitions.Single(h => md.GetString(md.GetFieldDefinition(h).Name) == "Type");
        var definition = snapshot.MainModule.GetFieldDefinition((uint)System.Reflection.Metadata.Ecma335.MetadataTokens.GetToken(field))!;
        var attribute = definition.CustomAttributes.Single();
        if (attribute.AttributeType.Name != "DynamicallyAccessedMembersAttribute" ||
            !Equals(attribute.GetArguments().Single().Value, 3))
            throw new Exception("Raven field retention attribute lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Raven field-attribute snapshot changed");
        Console.WriteLine("PASS Raven field retention attribute and exact snapshot");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("FieldAttributeProvider", new(1, 0, 0, 0)), core);
        var choice = provider.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var marker = provider.AddClass("Example", "MarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [choice]));
        ctor.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var consumer = new AssemblyBuilder(new("FieldAttributeConsumer", new(1, 0, 0, 0)), core);
        var importedEnum = consumer.CreateEnumReference(provider.Identity, core,
            Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(providerImage)), "Example", "Choice");
        var markerReference = consumer.Definition.MainModule.ImportReference(provider.Identity, "Example", "MarkerAttribute");
        var holder = consumer.AddClass("Example", "Holder");
        var instance = holder.AddField("Item", PrimitiveType.Int32, FieldVisibility.Public);
        var shared = holder.AddField("Shared", PrimitiveType.Int32, FieldVisibility.Public, isStatic: true);
        instance.Definition.CustomAttributes.Add(new(markerReference, [new(importedEnum, 7)]));
        shared.Definition.CustomAttributes.Add(new(markerReference, [new(importedEnum, 42)]));
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.Return();
        var image = consumer.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var attributes = md.CustomAttributes.Select(h => md.GetCustomAttribute(h)).ToArray();
        if (attributes.Length != 2 || attributes.Any(a => a.Parent.Kind != HandleKind.FieldDefinition))
            throw new Exception("attributes must target standard Field rows");
        foreach (var attribute in attributes)
        {
            var field = snapshot.MainModule.GetFieldDefinition((uint)System.Reflection.Metadata.Ecma335.MetadataTokens.GetToken(attribute.Parent))!;
            var value = field.CustomAttributes.Single().GetArguments().Single();
            if (!Equals(value.Value, field.Name == "Item" ? 7 : 42) || value.Type.ReferencedType?.Name != "Choice")
                throw new Exception("field attribute payload/identity lost");
            try { field.CustomAttributes.Clear(); throw new Exception("loaded field attributes mutable"); }
            catch (NotSupportedException) { }
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("field attribute snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "FieldAttributeProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "FieldAttributeConsumer.dll"), image);
        var wrong = new AssemblyBuilder(provider.Identity, core);
        var ordinaryValue = wrong.AddValueType("Example", "Choice");
        var wrongMarker = wrong.AddClass("Example", "MarkerAttribute");
        wrongMarker.AddConstructor(new MethodSignature(PrimitiveType.Void, [ordinaryValue])).Return();
        File.WriteAllBytes(Path.Combine(output, "NonEnumProvider.dll"), wrong.WriteExtendedCliAssembly());
        var bad = (byte[])image.Clone();
        int row = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.CustomAttribute);
        bad[row] = 1; bad[row + 1] = 0; // nil Field parent
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("nil field parent accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "NilFieldParent.dll"), bad);
        var unsupportedEnum = consumer.AddEnum("Example", "AnnotatedEnum");
        unsupportedEnum.AddEnumMember("Answer", 42).Definition.CustomAttributes.Add(new(markerReference, [new(importedEnum, 42)]));
        try
        {
            consumer.WriteExtendedCliAssembly();
            throw new Exception("enum member attribute silently discarded");
        }
        catch (InvalidDataException error) when (error.Message.Contains("enum/literal field attributes")) { }
        Console.WriteLine("PASS field attribute targets, imported enum payloads, read-only views and snapshot");
    }
}
