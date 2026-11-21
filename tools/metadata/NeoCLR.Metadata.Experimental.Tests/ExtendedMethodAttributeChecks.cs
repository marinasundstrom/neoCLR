using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedMethodAttributeChecks
{
    internal static void Run(string output)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var graph = new AssemblyBuilder(new("MethodAttributes", new(1, 0, 0, 0)), core);
        var attributeBase = graph.CreateTypeReference(core, core, new string('0', 64), "System", "Attribute");
        graph.DeclareFieldlessClassBase(attributeBase);
        var marker = graph.AddClass("Example", "MarkerAttribute", attributeBase);
        var number = marker.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = marker.AddConstructor([PrimitiveType.String, PrimitiveType.Int32, PrimitiveType.Boolean]);
        ctor.LoadArgument(0);
        ctor.GetILGenerator().Call(graph.CreateMethodReference(attributeBase, ".ctor", new(PrimitiveType.Void, []), visibility: MethodVisibility.Protected));
        ctor.LoadArgument(0);
        ctor.LoadConstant(1);
        ctor.LoadArgument(2);
        ctor.LoadConstant(7);
        ctor.Emit(OpCode.Sub);
        ctor.Emit(OpCode.Div); // Would fail for the attribute payload; inspection must not run it.
        ctor.StoreField(number);
        ctor.Return();
        var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
        var owner = graph.AddClass("Example", "Service");
        var method = owner.AddMethod("Read", new(PrimitiveType.Int32, []));
        method.LoadConstant(42);
        method.Return();
        main.Call(method);
        main.Return();
        foreach (var target in new[] { main, method })
            target.AddCustomAttribute(new(ctor.Definition,
                [new(PrimitiveType.String, "method ☃"), new(PrimitiveType.Int32, 7), new(PrimitiveType.Boolean, true)],
                [new("Number", true, new(PrimitiveType.Int32, 9))]));
        var image = graph.WriteExtendedCliAssembly();
        var obsoleteType = graph.Definition.MainModule.ImportReference(core, "System", "ObsoleteAttribute");
        var legacy = graph.AddFunction("Legacy", new(PrimitiveType.Int32, []));
        legacy.LoadConstant(42);
        legacy.Return();
        legacy.AddCustomAttribute(new(obsoleteType, [new(PrimitiveType.String, "legacy method")]));
        var externalImage = graph.WriteExtendedCliAssembly();
        var externalSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(externalImage);
        var externalClr = Assembly.Load(externalImage);
        var externalData = externalClr.ManifestModule.GetMethod("Legacy")!.GetCustomAttributesData().Single();
        if (externalData.AttributeType != typeof(ObsoleteAttribute) || !Equals(externalData.ConstructorArguments[0].Value, "legacy method"))
            throw new Exception("external CLR attribute differs");
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        foreach (var name in new[] { "Main", "Read" })
        {
            var loaded = snapshot.MainModule.Methods.Single(m => m.Name == name);
            if (!Equals(loaded.CustomAttributes.Single().GetArguments()[1].Value, 7) ||
                !Equals(loaded.CustomAttributes.Single().GetNamedArguments().Single().TypedValue.Value, 9))
                throw new Exception("method attribute payload lost");
            try { loaded.CustomAttributes.Clear(); throw new Exception("loaded method attributes mutable"); }
            catch (NotSupportedException) { }
        }
        if (!Equals(externalSnapshot.MainModule.Methods.Single(m => m.Name == "Legacy").CustomAttributes.Single().GetArguments()[0].Value, "legacy method"))
            throw new Exception("external method attribute lost");
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image)) throw new Exception("snapshot changed");
        foreach (var bytes in new[] { graph.Write(), image })
        {
            var clr = Assembly.Load(bytes);
            var methods = new[] { clr.ManifestModule.GetMethod("Main")!, clr.GetType("Example.Service")!.GetMethod("Read")! };
            foreach (var target in methods)
            {
                var data = target.GetCustomAttributesData().Single();
                if (!Equals(data.ConstructorArguments[0].Value, "method ☃") ||
                    !Equals(data.NamedArguments.Single().TypedValue.Value, 9)) throw new Exception("CLR attributes differ");
                if (!Equals(target.Invoke(null, null), 42)) throw new Exception("CLR execution differs");
            }
        }
        using var pe = new PEReader(new MemoryStream(image));
        var md = pe.GetMetadataReader();
        var row = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.CustomAttribute);
        var bad = (byte[])image.Clone();
        bad[row] = 0; bad[row + 1] = 0; // nil MethodDef parent
        try { AssemblyDefinition.ReadExtendedCliAssembly(bad); throw new Exception("nil method parent accepted"); }
        catch (InvalidDataException) { }
        File.WriteAllBytes(Path.Combine(output, "MethodAttributes.dll"), image);
        File.WriteAllBytes(Path.Combine(output, "ExternalMethodAttributes.dll"), externalImage);
        File.WriteAllText(Path.Combine(output, "report.json"), JsonSerializer.Serialize(new { Row = row }) + "\n");
        Console.WriteLine("PASS method attribute ownership, payload, immutable snapshot and CLR inspection/execution");
    }
}
