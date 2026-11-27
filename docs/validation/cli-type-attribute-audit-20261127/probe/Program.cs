using System.Text.Json;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

var results = new List<object>();
foreach (var shape in new[] { "nominal", "vector", "constructed", "tuple", "function" })
{
    var graph = new AssemblyBuilder(new("TypeAttributeProbe", new(1, 0, 0, 0)), new("Core", new(1, 0, 0, 0)));
    var descriptor = graph.AddClass("System.Introspection", "TypeInfo");
    var marker = graph.AddClass("Example", "TypeMarkerAttribute");
    var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [descriptor]));
    ctor.GetILGenerator().Fail("attribute constructor must not execute during inspection");
    var payload = graph.AddClass("Example", "Payload");
    SignatureType value = shape switch
    {
        "nominal" => payload,
        "vector" => SignatureType.ArrayOf(PrimitiveType.Int32),
        "constructed" => graph.AddGenericClass("Example", "Box", ["T"]).MakeGenericInstance(PrimitiveType.Int32),
        "tuple" => graph.CreateExperimentalTuple(PrimitiveType.Int32, PrimitiveType.String),
        _ => SignatureType.Function(new MethodSignature(PrimitiveType.Int32, [PrimitiveType.String]))
    };
    var attribute = new CustomAttributeDefinition(ctor.Definition, [new(descriptor, new CustomAttributeTypeValue(value))]);
    payload.AddCustomAttribute(attribute);
    string native;
    try
    {
        var loaded = AssemblyDefinition.ReadNativeAssembly(NativeModuleContainer.WriteLibraryBinary(graph));
        var argument = loaded.MainModule.Types.Single(t => t.Name == "Payload").CustomAttributes.Single().GetArguments().Single();
        if (argument.Value is not CustomAttributeTypeValue retained) throw new Exception("type value lost");
        bool matches = shape switch
        {
            "nominal" => retained.Type.ReferencedType?.Name == "Payload",
            "vector" => retained.Type.ArrayElement?.Primitive == PrimitiveType.Int32,
            "constructed" => retained.Type.ReferencedGenericInstance?.Definition.Name == "Box`1" &&
                retained.Type.ReferencedGenericInstance.TypeArguments.Single().Primitive == PrimitiveType.Int32,
            "tuple" => retained.Type.Tuple?.ElementTypes.Select(t => t.Primitive).SequenceEqual(new PrimitiveType?[] { PrimitiveType.Int32, PrimitiveType.String }) == true,
            _ => retained.Type.FunctionSignature?.ReturnType.Primitive == PrimitiveType.Int32 &&
                retained.Type.FunctionSignature.ParameterTypes.Single().Primitive == PrimitiveType.String
        };
        if (!matches) throw new Exception($"type signature shape/identity lost: {retained.Type}; name={retained.Type.ReferencedGenericInstance?.Definition.Name}");
        native = "retained";
    }
    catch (Exception e) { native = e.GetType().Name + ": " + e.Message; }
    string extended;
    try { _ = graph.WriteExtendedCliAssembly(); extended = "emitted"; }
    catch (Exception e) { extended = e.GetType().Name + ": " + e.Message; }
    results.Add(new { shape, native, extended });
}
using var pe = new PEReader(File.OpenRead(typeof(ClrControl).Assembly.Location));
var md = pe.GetMetadataReader();
var control = md.TypeDefinitions.Single(h => md.GetString(md.GetTypeDefinition(h).Name) == nameof(ClrControl));
var blobs = md.GetTypeDefinition(control).GetCustomAttributes().Select(h => Convert.ToHexString(md.GetBlobBytes(md.GetCustomAttribute(h).Value))).ToArray();
Console.WriteLine(JsonSerializer.Serialize(new { results, clrControl = new { blobs, representedTypes = new[] { typeof(ClrControl).AssemblyQualifiedName, typeof(int[]).AssemblyQualifiedName } } }, new JsonSerializerOptions { WriteIndented = true }));

[AttributeUsage(AttributeTargets.Class, AllowMultiple = true)]
sealed class TypeMarkerAttribute(Type value) : Attribute { public Type Value { get; } = value; }
[TypeMarker(typeof(ClrControl)), TypeMarker(typeof(int[]))]
sealed class ClrControl { }
