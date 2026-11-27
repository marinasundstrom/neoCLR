using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Reflection.Metadata.Ecma335;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedStructuralAttributeChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var graph = new AssemblyBuilder(new("StructuralAttributes", new(1, 0, 0, 0)), new("System.Runtime", new(1, 0, 0, 0)));
        var descriptor = graph.AddClass("System.Introspection", "TypeInfo");
        var marker = graph.AddClass("Example", "MarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [descriptor]));
        ctor.GetILGenerator().Fail("attribute constructors must not run during inspection");
        var pair = graph.CreateExperimentalTuple([PrimitiveType.Int32, PrimitiveType.Boolean], ["number", "enabled"]);
        var union = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, PrimitiveType.Int32, PrimitiveType.Boolean);
        var left = graph.AddInterface("Example", "Left");
        var right = graph.AddInterface("Example", "Right");
        var intersection = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, left, right);
        var function = SignatureType.Function(new(PrimitiveType.Int32, [pair]));
        var cases = new (string Name, SignatureType Type)[] {
            ("Tuple", pair), ("Vector", SignatureType.ArrayOf(pair)), ("Union", union),
            ("Intersection", intersection), ("Function", function)
        };
        foreach (var (name, type) in cases)
        {
            var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            method.Definition.CustomAttributes.Add(new(ctor.Definition, [new(descriptor, new CustomAttributeTypeValue(type))]));
            method.LoadConstant(42); method.Return();
        }
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, [])); main.LoadConstant(42); main.Return();
        var open = graph.AddFunction("Open", new(PrimitiveType.Int32, [], ["T"]));
        open.GetILGenerator().LoadTypeToken(SignatureType.Function(new(PrimitiveType.Int32, [SignatureType.MethodParameter(0)])));
        open.Emit(OpCode.Pop);
        open.GetILGenerator().LoadTypeToken(PrimitiveType.Int32); open.Emit(OpCode.Pop);
        open.LoadConstant(42); open.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var (name, _) in cases)
        {
            var attribute = loaded.MainModule.Functions.Single(m => m.Name == name).CustomAttributes.Single();
            var type = ((CustomAttributeTypeValue)attribute.GetArguments().Single().Value!).Type;
            bool matches = name switch {
                "Tuple" => type.Tuple?.ElementNames.SequenceEqual(new[] { "number", "enabled" }) == true,
                "Vector" => type.ArrayElement?.Tuple?.ElementTypes.Count == 2,
                "Union" => type.Composition?.Kind == ReferenceCompositionKind.Union,
                "Intersection" => type.Composition?.Kind == ReferenceCompositionKind.Intersection,
                _ => type.FunctionSignature?.ParameterTypes.Single().Tuple?.ElementTypes.Count == 2
            };
            if (!matches || attribute.GetValue()[2] != 0xfe) throw new Exception("structural attribute shape lost");
        }
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "Consumer.dll"), image);
        var missing = (byte[])image.Clone();
        int extension = missing.AsSpan().IndexOf("NXMD"u8);
        var flags = BinaryPrimitives.ReadUInt32LittleEndian(missing.AsSpan(extension + 8));
        if ((flags & 32768) == 0) throw new Exception("missing required feature");
        BinaryPrimitives.WriteUInt32LittleEndian(missing.AsSpan(extension + 8), flags & ~32768u);
        Reject(missing); File.WriteAllBytes(Path.Combine(output, "MissingFeature.dll"), missing);
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var payload = md.GetBlobBytes(md.GetCustomAttribute(md.CustomAttributes.First()).Value);
        int offset = image.AsSpan().IndexOf(payload);
        var invalid = (byte[])image.Clone(); invalid[offset + 6] = 2;
        Reject(invalid); File.WriteAllBytes(Path.Combine(output, "InvalidToken.dll"), invalid);
        foreach (var (file, signature) in new[] { ("NonStructural.dll", new byte[] { 8 }), ("OpenType.dll", new byte[] { 0x53, 0, 1, 8, 0x1e, 0 }) })
        {
            var row = Enumerable.Range(1, md.GetTableRowCount(TableIndex.TypeSpec)).Single(i =>
                md.GetBlobBytes(md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(i)).Signature).SequenceEqual(signature));
            var bad = (byte[])image.Clone();
            BinaryPrimitives.WriteUInt32LittleEndian(bad.AsSpan(offset + 3), (uint)(0x1b000000 | row));
            Reject(bad); File.WriteAllBytes(Path.Combine(output, file), bad);
        }
        Console.WriteLine("PASS structural tuple/vector/union/intersection/function attributes and malformed controls");
    }
    private static void Reject(byte[] image)
    {
        try { AssemblyDefinition.ReadExtendedCliAssembly(image); }
        catch (InvalidDataException) { return; }
        throw new Exception("invalid structural attribute accepted");
    }
}
