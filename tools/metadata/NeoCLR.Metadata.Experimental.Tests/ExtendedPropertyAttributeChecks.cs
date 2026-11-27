using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedPropertyAttributeChecks
{
    internal static void VerifyRaven(string path)
    {
        var image = File.ReadAllBytes(path);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var property = md.PropertyDefinitions.Single(h => md.GetString(md.GetPropertyDefinition(h).Name) == "Type");
        var definition = snapshot.MainModule.GetPropertyDefinition((uint)System.Reflection.Metadata.Ecma335.MetadataTokens.GetToken(property))!;
        var attribute = definition.CustomAttributes.Single();
        if (attribute.AttributeType.Name != "DynamicallyAccessedMembersAttribute" ||
            !Equals(attribute.GetArguments().Single().Value, 3))
            throw new Exception("Raven property retention attribute lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Raven property-attribute snapshot changed");
        foreach (var method in md.MethodDefinitions)
        {
            var member = snapshot.MainModule.GetMethodDefinition((uint)MetadataTokens.GetToken(method))!;
            if (member.CustomAttributes.Any(item => item.AttributeType.Name == "DynamicallyAccessedMembersAttribute"))
                throw new Exception("property annotation duplicated on accessor method");
        }
        Console.WriteLine("PASS Raven property retention attribute and exact snapshot");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("PropertyAttributeProvider", new(1, 0, 0, 0)), core);
        var choice = provider.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var marker = provider.AddClass("Example", "MarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [choice]));
        ctor.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var consumer = new AssemblyBuilder(new("PropertyAttributeConsumer", new(1, 0, 0, 0)), core);
        var importedEnum = consumer.CreateEnumReference(provider.Identity, core,
            Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(providerImage)), "Example", "Choice");
        var markerReference = consumer.Definition.MainModule.ImportReference(provider.Identity, "Example", "MarkerAttribute");
        var holder = consumer.AddClass("Example", "Holder");
        var getter = holder.AddInstanceMethod("get_Item", new(PrimitiveType.Int32, []));
        getter.LoadConstant(42); getter.Return();
        var staticGetter = holder.AddMethod("get_Shared", new(PrimitiveType.Int32, []));
        staticGetter.LoadConstant(42); staticGetter.Return();
        var instance = holder.AddProperty("Item", PrimitiveType.Int32, getter);
        var shared = holder.AddProperty("Shared", PrimitiveType.Int32, staticGetter);
        instance.Definition.CustomAttributes.Add(new(markerReference, [new(importedEnum, 7)]));
        shared.Definition.CustomAttributes.Add(new(markerReference, [new(importedEnum, 42)]));
        getter.Definition.CustomAttributes.Add(new(markerReference, [new(importedEnum, 99)]));
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.Return();
        var image = consumer.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var attributes = md.CustomAttributes.Select(h => md.GetCustomAttribute(h)).Where(a => a.Parent.Kind == HandleKind.PropertyDefinition).ToArray();
        if (attributes.Length != 2 || attributes.Any(a => a.Parent.Kind != HandleKind.PropertyDefinition))
            throw new Exception("attributes must target standard Property rows");
        foreach (var attribute in attributes)
        {
            var property = snapshot.MainModule.GetPropertyDefinition((uint)System.Reflection.Metadata.Ecma335.MetadataTokens.GetToken(attribute.Parent))!;
            var value = property.CustomAttributes.Single().GetArguments().Single();
            if (!Equals(value.Value, property.Name == "Item" ? 7 : 42) || value.Type.ReferencedType?.Name != "Choice")
                throw new Exception("property attribute payload/identity lost");
            try { property.CustomAttributes.Clear(); throw new Exception("loaded property attributes mutable"); }
            catch (NotSupportedException) { }
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("property attribute snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "PropertyAttributeProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "PropertyAttributeConsumer.dll"), image);
        var wrong = new AssemblyBuilder(provider.Identity, core);
        var ordinaryValue = wrong.AddValueType("Example", "Choice");
        var wrongMarker = wrong.AddClass("Example", "MarkerAttribute");
        wrongMarker.AddConstructor(new MethodSignature(PrimitiveType.Void, [ordinaryValue])).Return();
        File.WriteAllBytes(Path.Combine(output, "NonEnumProvider.dll"), wrong.WriteExtendedCliAssembly());
        if (!Equals(snapshot.MainModule.GetMethodDefinition((uint)MetadataTokens.GetToken(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "get_Item")))!.CustomAttributes.Single().GetArguments().Single().Value, 99))
            throw new Exception("accessor attribute confused with property");
        var bad = (byte[])image.Clone();
        int attributeIndex = md.CustomAttributes.ToList().FindIndex(h => md.GetCustomAttribute(h).Parent.Kind == HandleKind.PropertyDefinition);
        int row = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.CustomAttribute) + attributeIndex * md.GetTableRowSize(TableIndex.CustomAttribute);
        bad[row] = 9; bad[row + 1] = 0; // nil Property parent
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("nil property parent accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "NilPropertyParent.dll"), bad);
        Console.WriteLine("PASS property attribute targets, imported enum payloads, read-only views and snapshot");
    }
}
