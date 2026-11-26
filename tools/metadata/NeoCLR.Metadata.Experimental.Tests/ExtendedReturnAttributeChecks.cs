using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedReturnAttributeChecks
{
    internal static void VerifyRaven(string path)
    {
        var image = File.ReadAllBytes(path);
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var method = snapshot.MainModule.Functions.Single(m => m.Name == "ServiceType");
        var attribute = method.ReturnCustomAttributes.Single();
        if (attribute.AttributeType.Name != "DynamicallyAccessedMembersAttribute" ||
            !Equals(attribute.GetArguments().Single().Value, 3))
            throw new Exception("Raven return retention attribute lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("Raven return-attribute snapshot changed");
        Console.WriteLine("PASS Raven return retention attribute and exact snapshot");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("ReturnAttributeProvider", new(1, 0, 0, 0)), core);
        var choice = provider.AddEnum("Example", "Choice");
        choice.AddEnumMember("Answer", 42);
        var marker = provider.AddClass("Example", "MarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [choice]));
        ctor.Return();
        var providerImage = provider.WriteExtendedCliAssembly();
        var consumer = new AssemblyBuilder(new("ReturnAttributeConsumer", new(1, 0, 0, 0)), core);
        var importedEnum = consumer.CreateEnumReference(provider.Identity, core,
            Convert.ToHexString(System.Security.Cryptography.SHA256.HashData(providerImage)), "Example", "Choice");
        var markerReference = consumer.Definition.MainModule.ImportReference(provider.Identity, "Example", "MarkerAttribute");
        var echo = consumer.AddFunction("Annotated", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        echo.Definition.GetParameterCustomAttributes(0).Add(new(markerReference, [new(importedEnum, 42)]));
        echo.Definition.ReturnCustomAttributes.Add(new(markerReference, [new(importedEnum, 7)]));
        echo.LoadArgument(0); echo.Return();
        var main = consumer.AddFunction("Main", new(PrimitiveType.Int32, []));
        main.LoadConstant(42); main.Call(echo); main.Return();
        var image = consumer.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        var parameter = snapshot.MainModule.Functions.Single(m => m.Name == "Annotated").GetParameterCustomAttributes(0);
        if (!Equals(parameter.Single().GetArguments().Single().Value, 42) ||
            parameter.Single().GetArguments().Single().Type.ReferencedType?.Name != "Choice")
            throw new Exception("parameter attribute enum payload/identity lost");
        try { parameter.Clear(); throw new Exception("loaded parameter attributes mutable"); }
        catch (NotSupportedException) { }
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("parameter attribute snapshot changed");
        var returns = snapshot.MainModule.Functions.Single(m => m.Name == "Annotated").ReturnCustomAttributes;
        if (!Equals(returns.Single().GetArguments().Single().Value, 7))
            throw new Exception("return attribute payload lost or confused with parameter");
        try { returns.Clear(); throw new Exception("loaded return attributes mutable"); }
        catch (NotSupportedException) { }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var sequences = md.CustomAttributes.Select(h => md.GetCustomAttribute(h).Parent)
            .Select(h => h.Kind == HandleKind.Parameter ? md.GetParameter((ParameterHandle)h).SequenceNumber : -1)
            .Order().ToArray();
        if (!sequences.SequenceEqual(new[] { 0, 1 }))
            throw new Exception("return and argument attributes must target distinct standard Param rows");
        File.WriteAllBytes(Path.Combine(output, "ReturnAttributeProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "ReturnAttributeConsumer.dll"), image);
        var wrong = new AssemblyBuilder(provider.Identity, core);
        var ordinaryValue = wrong.AddValueType("Example", "Choice");
        var wrongMarker = wrong.AddClass("Example", "MarkerAttribute");
        wrongMarker.AddConstructor(new MethodSignature(PrimitiveType.Void, [ordinaryValue])).Return();
        File.WriteAllBytes(Path.Combine(output, "NonEnumProvider.dll"), wrong.WriteExtendedCliAssembly());
        Console.WriteLine("PASS return/parameter attribute targets, imported enum payloads, read-only views and snapshot");
    }
}
