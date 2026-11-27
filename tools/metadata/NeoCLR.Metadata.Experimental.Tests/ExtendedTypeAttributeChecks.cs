using System.Buffers.Binary;
using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyBuilder = NeoCLR.Metadata.Experimental.Model.AssemblyBuilder;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedTypeAttributeChecks
{
    internal static void Run(string output)
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        var graph = new AssemblyBuilder(new("TypeAttributes", new(1, 0, 0, 0)), core);
        var attributeBase = graph.CreateTypeReference(core, core, new string('0', 64), "System", "Attribute");
        graph.DeclareFieldlessClassBase(attributeBase);
        var marker = graph.AddClass("Example", "MarkerAttribute", attributeBase);
        var field = marker.AddField("Number", PrimitiveType.Int32, FieldVisibility.Public);
        var ctor = marker.AddConstructor([PrimitiveType.String, PrimitiveType.Int32, PrimitiveType.Boolean]);
        ctor.LoadArgument(0);
        ctor.GetILGenerator().Call(graph.CreateMethodReference(attributeBase, ".ctor", new(PrimitiveType.Void, []), visibility: MethodVisibility.Protected));
        ctor.LoadArgument(0);
        ctor.LoadArgument(2);
        ctor.StoreField(field);
        // Metadata carries value 7; executing that attribute constructor would fail.
        var done = ctor.GetILGenerator().DefineLabel();
        ctor.LoadArgument(2);
        ctor.LoadConstant(7);
        ctor.Emit(OpCode.Ceq);
        ctor.GetILGenerator().Emit(OpCode.Brfalse, done);
        ctor.LoadArgument(0);
        ctor.LoadConstant(1);
        ctor.LoadArgument(2);
        ctor.LoadConstant(7);
        ctor.Emit(OpCode.Sub);
        ctor.Emit(OpCode.Div);
        ctor.StoreField(field);
        ctor.GetILGenerator().MarkLabel(done);
        ctor.Return();
        var owners = new[] { graph.AddClass("Example", "Tagged"), graph.AddValueType("Example", "TaggedValue"), graph.AddInterface("Example", "TaggedContract") };
        foreach (var owner in owners)
            owner.AddCustomAttribute(new(ctor.Definition, [new(PrimitiveType.String, "type ☃"), new(PrimitiveType.Int32, 7), new(PrimitiveType.Boolean, true)], [new("Number", true, new(PrimitiveType.Int32, 9))]));
        var main = graph.AddFunction("TypeAttributeMain", new(PrimitiveType.Int32, []));
        main.Emit(OpCode.Ldstr, "explicit construction");
        main.LoadConstant(42);
        main.Emit(OpCode.Ldc_Bool, false);
        main.NewObject(ctor);
        main.LoadField(field);
        main.Return();
        var failure = graph.AddFunction("TypeAttributeFailure", new(PrimitiveType.Int32, []));
        failure.Emit(OpCode.Ldstr, "explicit failure");
        failure.LoadConstant(7);
        failure.Emit(OpCode.Ldc_Bool, true);
        failure.NewObject(ctor);
        failure.LoadField(field);
        failure.Return();
        foreach (var image in new[] { graph.Write(), graph.WriteExtendedCliAssembly() })
        {
            var assembly = Assembly.Load(image);
            foreach (var owner in owners)
            {
                var data = assembly.GetType("Example." + owner.Name)!.GetCustomAttributesData().Single();
                var arguments = data.ConstructorArguments;
                if (data.NamedArguments.Single().MemberName != "Number" || !Equals(data.NamedArguments.Single().TypedValue.Value, 9))
                    throw new Exception("named type attribute .NET comparison failed");
                if (!Equals(arguments[0].Value, "type ☃") || !Equals(arguments[1].Value, 7) || !Equals(arguments[2].Value, true))
                    throw new Exception("type attribute .NET comparison failed");
            }
            if (!Equals(assembly.ManifestModule.ResolveMethod(0x06000001)!.Invoke(null, null), 42))
                throw new Exception("attribute inspection changed executable behavior");
            try
            {
                assembly.ManifestModule.ResolveMethod(0x06000002)!.Invoke(null, null);
                throw new Exception("constructor failure control did not fail");
            }
            catch (TargetInvocationException error) when (error.InnerException is DivideByZeroException) { }
        }
        var extended = graph.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(extended);
        if (snapshot.CustomAttributes.Count != 0 || snapshot.MainModule.CustomAttributes.Count != 0)
            throw new Exception("type attributes promoted to assembly/module");
        foreach (var owner in owners)
        {
            var loaded = snapshot.MainModule.Types.Single(t => t.Name == owner.Name);
            if (!Equals(loaded.CustomAttributes.Single().GetArguments()[1].Value, 7) ||
                !Equals(loaded.CustomAttributes.Single().GetNamedArguments().Single().TypedValue.Value, 9))
                throw new Exception("type attribute facade lost data");
            var view = new NeoCLR.Metadata.Experimental.Introspection.MetadataLoadContext([snapshot])
                .Resolve(snapshot.Identity).GetTypes().Single(t => t.Name == owner.Name);
            if (!Equals(view.GetCustomAttributes().Single().GetArguments()[1].Value, 7))
                throw new Exception("introspection attribute data lost");
            try { loaded.CustomAttributes.Clear(); throw new Exception("loaded attributes became mutable"); }
            catch (NotSupportedException) { }
        }
        using var pe = new PEReader(new MemoryStream(extended));
        var md = pe.GetMetadataReader();
        int rows = pe.PEHeaders.MetadataStartOffset + md.GetTableMetadataOffset(TableIndex.CustomAttribute);
        // Field row 1 is now a supported attribute owner, not an invalid token.
        var fieldOwned = (byte[])extended.Clone();
        BinaryPrimitives.WriteUInt16LittleEndian(fieldOwned.AsSpan(rows), 33);
        var fieldSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(fieldOwned);
        if (fieldSnapshot.MainModule.Types.SelectMany(t => t.Fields).Single().CustomAttributes.Count != 1)
            throw new Exception("field attribute owner lost");
        foreach (ushort owner in new ushort[] { 3, 35, 0xffe3, 0, 1, 36, 71, 78 })
        {
            var invalid = (byte[])extended.Clone();
            BinaryPrimitives.WriteUInt16LittleEndian(invalid.AsSpan(rows), owner);
            try { AssemblyDefinition.ReadExtendedCliAssembly(invalid); throw new Exception("invalid attribute owner accepted"); }
            catch (InvalidDataException) { }
        }
        File.WriteAllBytes(Path.Combine(output, "TypeAttributes.dll"), extended);
        File.WriteAllText(Path.Combine(output, "TypeAttributes.report.json"), JsonSerializer.Serialize(new { AttributeRows = rows }) + "\n");
    }
}
