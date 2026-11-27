using NeoCLR.Metadata.Experimental.Model;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTypeValueChecks
{
    private static void VerifyClr()
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var graph = new AssemblyBuilder(new("ClrTypeValues", new(1, 0, 0, 0)), core);
        var descriptor = graph.CreateTypeReference(core, core, new string('0', 64), "System", "Type");
        var attributeBase = graph.CreateTypeReference(core, core, new string('0', 64), "System", "Attribute");
        graph.DeclareFieldlessClassBase(attributeBase);
        var marker = graph.AddClass("Example", "MarkerAttribute", attributeBase);
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [descriptor]));
        ctor.LoadArgument(0);
        ctor.GetILGenerator().Call(graph.CreateMethodReference(attributeBase, ".ctor", new(PrimitiveType.Void, []), visibility: MethodVisibility.Protected));
        ctor.Return();
        var local = graph.AddClass("Example", "Local");
        var boxed = graph.AddGenericClass("Example", "Box", ["T"]);
        var method = local.AddMethod("Read", new(PrimitiveType.Int32, [])); method.LoadConstant(42); method.Return();
        foreach (var type in new SignatureType[] { local, SignatureType.ArrayOf(local), boxed.MakeGenericInstance(local), SignatureType.ArrayOf(PrimitiveType.Int32) })
            method.Definition.CustomAttributes.Add(new(ctor.Definition, [new(descriptor, new CustomAttributeTypeValue(type))]));
        var image = graph.WriteExtendedCliAssembly();
        var assembly = System.Reflection.Assembly.Load(image);
        var values = assembly.GetType("Example.Local")!.GetMethod("Read")!.GetCustomAttributesData()
            .Select(a => (Type)a.ConstructorArguments.Single().Value!).ToArray();
        if (values.Length != 4 || values[0].FullName != "Example.Local" || values[1].GetElementType() != values[0] ||
            values[2].GetGenericArguments().Single() != values[0] || values[3] != typeof(int[]))
            throw new Exception("CLR type-valued attribute identities differ");
        Console.WriteLine("PASS CLR nominal/vector/constructed/primitive type constants");
    }

    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var core = new AssemblyIdentity("System.Runtime", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("TypeValueProvider", new(1, 0, 0, 0)), core);
        provider.AddGenericClass("Example", "Box", ["T"]);
        provider.AddClass("Example", "Outer").AddNestedClass("Nested");
        var providerImage = provider.WriteExtendedCliAssembly();
        var source = AssemblyDefinition.ReadExtendedCliAssembly(providerImage);
        var graph = new AssemblyBuilder(new("TypeValueConsumer", new(1, 0, 0, 0)), core);
        var descriptor = graph.AddClass("System.Introspection", "TypeInfo");
        var marker = graph.AddClass("Example", "MarkerAttribute");
        var ctor = marker.AddConstructor(new MethodSignature(PrimitiveType.Void, [descriptor]));
        ctor.Return();
        var local = graph.AddClass("Example", "Local");
        var nested = local.AddNestedClass("Nested");
        var imported = graph.ImportReference(source.MainModule.Types.Single(t => t.Name == "Box`1"), core);
        var importedNested = graph.ImportReference(source.MainModule.Types.Single(t => t.Name == "Nested"), core);
        var cases = new (string Name, SignatureType Type)[] {
            ("Local", local), ("Nested", nested), ("Vector", SignatureType.ArrayOf(local)),
            ("Constructed", imported.MakeGenericInstance(local)), ("ImportedNested", importedNested)
        };
        foreach (var (name, type) in cases)
        {
            var method = graph.AddFunction(name, new(PrimitiveType.Int32, []));
            method.Definition.CustomAttributes.Add(new(ctor.Definition, [new(descriptor, new CustomAttributeTypeValue(type))]));
            method.LoadConstant(42); method.Return();
        }
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, [])); main.LoadConstant(42); main.Return();
        var image = graph.WriteExtendedCliAssembly();
        var loaded = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var (name, _) in cases)
        {
            var value = loaded.MainModule.Functions.Single(m => m.Name == name).CustomAttributes.Single().GetArguments().Single().Value;
            if (value is not CustomAttributeTypeValue typeValue) throw new Exception("type constant lost");
            bool valid = name switch {
                "Local" => typeValue.Type.ReferencedType?.Name == "Local",
                "Nested" => typeValue.Type.ReferencedType?.Resolve().DeclaringType?.Name == "Local",
                "Vector" => typeValue.Type.ArrayElement?.ReferencedType?.Name == "Local",
                "Constructed" => typeValue.Type.ReferencedGenericInstance?.Definition.Name == "Box`1" && typeValue.Type.ReferencedGenericInstance.TypeArguments.Single().ReferencedType?.Name == "Local",
                _ => typeValue.Type.ReferencedType?.Name == "Nested"
            };
            if (!valid) throw new Exception("type constant identity/shape lost: " + name);
        }
        if (!loaded.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("type-value snapshot changed");
        File.WriteAllBytes(Path.Combine(output, "TypeValueProvider.dll"), providerImage);
        File.WriteAllBytes(Path.Combine(output, "TypeValueConsumer.dll"), image);
        foreach (var (file, needle, replacement) in new[] {
            ("MissingType.dll", "Example.Local,", (byte)'Z'),
            ("WrongScope.dll", "TypeValueProvider, Version=1", (byte)'X') })
        {
            var bad = (byte[])image.Clone();
            int offset = bad.AsSpan().IndexOf(System.Text.Encoding.UTF8.GetBytes(needle));
            if (offset < 0) throw new Exception("missing type-name control payload");
            bad[offset] = replacement;
            try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("unresolved type constant accepted"); }
            catch (InvalidDataException) { }
            File.WriteAllBytes(Path.Combine(output, file), bad);
        }
        VerifyClr();
        Console.WriteLine("PASS local/nested/imported/constructed/vector type constants and exact snapshot");
    }
}
