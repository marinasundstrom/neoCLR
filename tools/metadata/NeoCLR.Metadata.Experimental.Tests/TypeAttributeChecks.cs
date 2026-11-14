using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;
using NeoCLR.Metadata.Experimental.Introspection;

internal static class TypeAttributeChecks
{
    internal static void Run()
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(new("TypeAttributes", new(1, 0, 0, 0)), core);
        var descriptor = graph.AddClass("System.Introspection", "TypeInfo");
        var marker = graph.AddClass("Example", "TypeMarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [descriptor]));
        ctor.GetILGenerator().Fail("metadata inspection must not invoke this constructor");
        var payload = graph.AddClass("Example", "Payload");
        payload.AddCustomAttribute(new(ctor.Definition, [new(descriptor, new CustomAttributeTypeValue(payload))]));
        var array = graph.AddClass("Example", "ArrayPayload");
        array.AddCustomAttribute(new(ctor.Definition, [new(descriptor, new CustomAttributeTypeValue(SignatureType.ArrayOf(PrimitiveType.Int32)))]));
        var image = NativeModuleContainer.WriteLibraryBinary(graph);
        var loaded = AssemblyDefinition.ReadNativeAssembly(image);
        var context = new MetadataLoadContext([loaded]);
        var owner = loaded.MainModule.Types.Single(t => t.Name == "Payload");
        var argument = context.Resolve(loaded.Identity).GetTypes().Single(t => t.Name == "Payload").GetCustomAttributes().Single().GetArguments().Single();
        if (argument.Value is not CustomAttributeTypeValue value ||
            context.ResolveSignature(value.Type).DisplayName != "Example.Payload")
            throw new Exception("Type-valued attribute lost its owned nominal identity");
        var arrayOwner = loaded.MainModule.Types.Single(t => t.Name == "ArrayPayload");
        var arrayValue = (CustomAttributeTypeValue)context.Resolve(loaded.Identity).GetTypes().Single(t => t.Name == "ArrayPayload").GetCustomAttributes().Single().GetArguments().Single().Value!;
        if (arrayValue.Type.ArrayElement?.Primitive != PrimitiveType.Int32)
            throw new Exception("Type-valued attribute lost its array element");
        try { _ = new CustomAttributeArgument(PrimitiveType.String, new CustomAttributeTypeValue(payload)); throw new Exception("wrong descriptor accepted"); }
        catch (ArgumentException) { }
        Console.WriteLine("PASS native type-valued attributes: nominal and array identities, no execution, malformed descriptor rejection");
    }
}
