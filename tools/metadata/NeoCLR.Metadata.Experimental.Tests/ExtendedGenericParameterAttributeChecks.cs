using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedGenericParameterAttributeChecks
{
    internal static void VerifyRaven(string path)
    {
        var image = File.ReadAllBytes(path);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        int count = 0;
        foreach (var handle in md.CustomAttributes)
        {
            var attribute = md.GetCustomAttribute(handle);
            if (attribute.Parent.Kind != HandleKind.GenericParameter) continue;
            var parameter = md.GetGenericParameter((GenericParameterHandle)attribute.Parent);
            uint owner = (uint)MetadataTokens.GetToken(parameter.Parent);
            var values = parameter.Parent.Kind == HandleKind.TypeDefinition
                ? snapshot.MainModule.GetTypeDefinition(owner)!.GetGenericParameterCustomAttributes(parameter.Index)
                : snapshot.MainModule.GetMethodDefinition(owner)!.GetGenericParameterCustomAttributes(parameter.Index);
            if (values.Single().AttributeType.Name != "DynamicallyAccessedMembersAttribute" ||
                !Equals(values.Single().GetArguments().Single().Value, 3))
                throw new Exception("Raven generic parameter retention annotation lost");
            count++;
        }
        if (count != 2 || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Raven generic parameter annotations/snapshot differ");
        Console.WriteLine("PASS Raven type/method generic parameter annotations and exact snapshot");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("GenericParameterAttributeProvider", new(1, 0, 0, 0)), core);
        var choice = provider.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var marker = provider.AddClass("Example", "MarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [choice]));
        ctor.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var consumer = new AssemblyBuilder(new("GenericParameterAttributeConsumer", new(1, 0, 0, 0)), core);
        var importedEnum = consumer.CreateEnumReference(provider.Identity, core,
            Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(providerImage)), "Example", "Choice");
        var markerReference = consumer.Definition.MainModule.ImportReference(provider.Identity, "Example", "MarkerAttribute");
        var holder = consumer.AddGenericClass("Example", "Holder", ["T"]);
        var echo = consumer.AddFunction("Echo", new(PrimitiveType.Int32, [PrimitiveType.Int32], ["T"]));
        holder.Definition.GetGenericParameterCustomAttributes(0).Add(new(markerReference, [new(importedEnum, 7)]));
        echo.Definition.GetGenericParameterCustomAttributes(0).Add(new(markerReference, [new(importedEnum, 42)]));
        echo.LoadArgument(0); echo.Return();
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.GetILGenerator().Call(echo.MakeGenericInstance(PrimitiveType.Int32)); main.Return();
        var image = consumer.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var attributes = md.CustomAttributes.Select(h => md.GetCustomAttribute(h)).ToArray();
        if (attributes.Length != 2 || attributes.Any(a => a.Parent.Kind != HandleKind.GenericParameter))
            throw new Exception("attributes must target standard GenericParam rows");
        foreach (var attribute in attributes)
        {
            var parameter = md.GetGenericParameter((GenericParameterHandle)attribute.Parent);
            uint owner = (uint)MetadataTokens.GetToken(parameter.Parent);
            bool typeOwner = parameter.Parent.Kind == HandleKind.TypeDefinition;
            var values = typeOwner ? snapshot.MainModule.GetTypeDefinition(owner)!.GetGenericParameterCustomAttributes(parameter.Index)
                : snapshot.MainModule.GetMethodDefinition(owner)!.GetGenericParameterCustomAttributes(parameter.Index);
            var value = values.Single().GetArguments().Single();
            if (!Equals(value.Value, typeOwner ? 7 : 42) || value.Type.ReferencedType?.Name != "Choice")
                throw new Exception("generic parameter attribute payload/owner lost");
            try { values.Clear(); throw new Exception("loaded generic parameter attributes mutable"); }
            catch (NotSupportedException) { }
        }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("generic parameter attribute snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "GenericParameterAttributeProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "GenericParameterAttributeConsumer.dll"), image);
        var wrong = new AssemblyBuilder(provider.Identity, core);
        var ordinaryValue = wrong.AddValueType("Example", "Choice");
        var wrongMarker = wrong.AddClass("Example", "MarkerAttribute");
        wrongMarker.AddConstructor(new MethodSignature(PrimitiveType.Void, [ordinaryValue])).Return();
        File.WriteAllBytes(Path.Combine(output, "NonEnumProvider.dll"), wrong.WriteExtendedCliAssembly());
        var bad = (byte[])image.Clone();
        int row = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.CustomAttribute);
        bad[row] = 19; bad[row + 1] = 0; // nil GenericParam parent
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("nil generic parameter parent accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "NilGenericParameterParent.dll"), bad);
        Console.WriteLine("PASS type/method generic parameter attributes, imported enums, read-only views and snapshot");
    }
}
