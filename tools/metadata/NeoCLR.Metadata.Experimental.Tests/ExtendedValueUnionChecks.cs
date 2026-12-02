using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedValueUnionChecks
{
    internal static void Run(string? fixtureOutput = null)
    {
        CheckIntersectionFields();
        CheckScopedIntersections(fixtureOutput);
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        foreach (var kind in new[] { "Struct", "Generic", "Enum" })
        {
            var graph = new AssemblyBuilder(new("ValueUnion" + kind, new(1, 0, 0, 0)), core);
            var definition = kind == "Generic" ? graph.AddGenericValueType("Example", "Payload", ["T"])
                : kind == "Enum" ? graph.AddEnum("Example", "Payload") : graph.AddValueType("Example", "Payload");
            if (kind == "Enum") definition.AddEnumMember("Answer", 42);
            else definition.AddField("Value", kind == "Generic" ? SignatureType.TypeParameter(0) : PrimitiveType.Int32);
            SignatureType payload = kind == "Generic" ? definition.MakeGenericInstance(PrimitiveType.Int32) : definition;
            var union = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, payload, PrimitiveType.Int32);
            var echo = graph.AddFunction("Echo", new(union, [union]));
            echo.LoadArgument(0); echo.Return();
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            var method = snapshot.MainModule.Functions.Single();
            if (!method.TryGetSignature(out var signature)) throw new Exception("missing union signature");
            var alternative = signature!.ReturnType.Composition!.Constituents.Single(t => t.Primitive is null);
            var reference = alternative.ReferencedType ?? alternative.ReferencedGenericInstance!.Definition;
            if (!reference.Resolve().IsValueType || !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("nominal value identity or snapshot lost");
            var consumer = new AssemblyBuilder(new("Forward" + kind, new(1, 0, 0, 0)), core);
            var imported = consumer.ImportExperimentalCompositionReference(method, core);
            consumer.EnableExperimentalCompositionStorage(imported);
            var forward = consumer.AddFunction("Forward", imported.Signature);
            forward.LoadArgument(0); forward.Call(imported); forward.Return();
            var forwarded = consumer.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(forwarded).WriteExtendedCliAssembly().SequenceEqual(forwarded))
                throw new Exception("imported value union snapshot lost");
            var contract = graph.AddInterface("Example", "Contract");
            Reject(() => graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, payload, contract));
            var bound = graph.AddFunction("Constrained", new(PrimitiveType.Int32, [], ["T"]));
            bound.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Union, payload, contract);
            bound.LoadConstant(0); bound.Return();
            Reject(() => graph.WriteExtendedCliAssembly());
        }
        foreach (var valueType in new[] { false, true })
        {
            var graph = new AssemblyBuilder(new("OpenNominalUnion" + valueType, new(1, 0, 0, 0)), core);
            var definition = valueType ? graph.AddGenericValueType("Example", "Payload", ["T"])
                : graph.AddGenericClass("Example", "Payload", ["T"]);
            var payload = definition.MakeGenericInstance(SignatureType.MethodParameter(0));
            var union = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, payload, PrimitiveType.Int32);
            var echo = graph.AddFunction("Echo", new(union, [union], ["T"]));
            var local = echo.DeclareLocal(union);
            echo.LoadArgument(0); echo.StoreLocal(local); echo.LoadLocal(local);
            echo.CastReference(union); echo.Return();
            var typeUnion = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union,
                definition.MakeGenericInstance(SignatureType.TypeParameter(0)), PrimitiveType.Int32);
            var unionField = definition.AddField("Choice", typeUnion);
            var closedField = unionField.MakeConstructedReference(PrimitiveType.Int32);
            var expectedFieldType = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union,
                definition.MakeGenericInstance(PrimitiveType.Int32), PrimitiveType.Int32);
            if (closedField.FieldType != expectedFieldType)
                throw new Exception("local union field owner substitution lost");
            var typeEcho = definition.AddMethod("EchoType", new(typeUnion, [typeUnion]));
            typeEcho.LoadArgument(0); typeEcho.Return();
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("open nominal union snapshot lost");
            Reject(() => graph.AddFunction("Unscoped", new(union, [union])));
            using var pe = new PEReader(new MemoryStream(image));
            var md = pe.GetMetadataReader();
            var handle = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Echo")).Signature;
            var bytes = md.GetBlobBytes(handle);
            var parameterOffset = Array.FindIndex(bytes, b => b == 0x1e);
            if (parameterOffset < 0 || bytes[parameterOffset + 1] != 0)
                throw new Exception("missing scoped nominal argument");
            var offset = pe.PEHeaders.MetadataStartOffset
                + md.GetHeapMetadataOffset(HeapIndex.Blob)
                + MetadataTokens.GetHeapOffset(handle);
            if (image[offset] >= 128) throw new Exception("unexpected signature length");
            var invalid = image.ToArray();
            invalid[offset + 1 + parameterOffset + 1] = 1;
            Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(invalid));
            if (!valueType)
            {
                var contract = graph.AddInterface("Example", "Contract");
                var bound = graph.AddFunction("Constrained", new(PrimitiveType.Int32, [], ["T"]));
                bound.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Union, payload, contract);
                bound.LoadConstant(0); bound.Return();
                Reject(() => graph.WriteExtendedCliAssembly());
            }
        }
        var output = new AssemblyBuilder(new("AuthoredUnionCaller", new(1, 0, 0, 0)), core);
        var dependency = new AssemblyIdentity("UnionProvider", new(1, 0, 0, 0));
        var digest = new string('a', 64);
        var importedPayload = output.CreateValueTypeReference(dependency, core, digest, "Example", "Payload`1", 1);
        var openPayload = importedPayload.MakeGenericInstance(SignatureType.MethodParameter(0));
        var authoredUnion = output.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, openPayload, PrimitiveType.Int32);
        var authoredSignature = new MethodSignature(authoredUnion, [authoredUnion], ["T"]);
        var authoredReference = output.CreateFunctionReference(dependency, core, digest, "Example", "Echo", authoredSignature);
        if (!ReferenceEquals(authoredReference, output.CreateFunctionReference(dependency, core, digest, "Example", "Echo", authoredSignature)))
            throw new Exception("authored union function reference not interned");
        Reject(() => output.CreateFunctionReference(dependency, core, digest, "Example", "Invalid", new(authoredUnion, [authoredUnion])));
        var closedUnion = output.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union,
            importedPayload.MakeGenericInstance(PrimitiveType.Int32), PrimitiveType.Int32);
        var fieldOwner = output.CreateTypeReference(dependency, core, digest, "Example", "Holder");
        var field = output.CreateFieldReference(fieldOwner, "Item", closedUnion, 0);
        if (!ReferenceEquals(field, output.CreateFieldReference(fieldOwner, "Item", closedUnion, 0)))
            throw new Exception("union field reference not interned");
        Reject(() => output.CreateFieldReference(fieldOwner, "BadScope", authoredUnion, 1));
        var foreign = new AssemblyBuilder(new("ForeignFieldCaller", new(1, 0, 0, 0)), core);
        var foreignOwner = foreign.CreateTypeReference(dependency, core, digest, "Example", "Holder");
        Reject(() => foreign.CreateFieldReference(foreignOwner, "Unadmitted", closedUnion, 0));
        var fieldReader = output.AddFunction("ReadField", new(closedUnion, [fieldOwner]));
        fieldReader.LoadArgument(0);
        fieldReader.LoadField(field);
        fieldReader.Return();
        var genericFieldOwner = output.CreateTypeReference(dependency, core, digest, "Example", "Holder`1", 1);
        var ownerUnion = output.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union,
            importedPayload.MakeGenericInstance(SignatureType.TypeParameter(0)), PrimitiveType.Int32);
        var genericField = output.CreateFieldReference(genericFieldOwner, "Item", ownerUnion, 0);
        var importedClosedField = genericField.MakeConstructedReference(PrimitiveType.Int32);
        if (importedClosedField.FieldType != closedUnion)
            throw new Exception("imported union field owner substitution lost");
        var genericFieldReader = output.AddFunction("ReadGenericField",
            new(closedUnion, [genericFieldOwner.MakeGenericInstance(PrimitiveType.Int32)]));
        genericFieldReader.LoadArgument(0);
        genericFieldReader.LoadField(importedClosedField);
        genericFieldReader.Return();
        var forwarder = output.AddFunction("Forward", new(closedUnion, [closedUnion]));
        forwarder.LoadArgument(0); forwarder.Call(authoredReference.MakeGenericInstance(PrimitiveType.Int32)); forwarder.Return();
        _ = output.WriteNativeAssembly();
        var authoredImage = output.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(authoredImage).WriteExtendedCliAssembly().SequenceEqual(authoredImage))
            throw new Exception("authored union call snapshot lost");
        Console.WriteLine("PASS local/imported value unions, scoped nominal alternatives, invalid scope and unchanged intersection/bound rejection");
    }

    private static void CheckIntersectionFields()
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var provider = new AssemblyBuilder(new("IntersectionFields", new(1, 0, 0, 0)), core);
        var first = provider.AddInterface("Example", "First");
        var second = provider.AddInterface("Example", "Second");
        var shape = provider.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, first, second);
        var holder = provider.AddClass("Example", "Holder");
        var field = holder.AddField("Item", shape, FieldVisibility.Public);
        var read = provider.AddFunction("Read", new(shape, [holder]));
        read.LoadArgument(0);
        read.LoadField(field);
        read.Return();
        var image = provider.WriteExtendedCliAssembly();
        var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
        if (!snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("intersection stored field snapshot lost");
        var consumer = new AssemblyBuilder(new("IntersectionFieldConsumer", new(1, 0, 0, 0)), core);
        var importedRead = consumer.ImportExperimentalCompositionReference(snapshot.MainModule.Functions.Single(), core);
        var importedOwner = consumer.ImportReference(snapshot.MainModule.Types.Single(t => t.Name == "Holder"), core);
        Reject(() => consumer.CreateFieldReference(importedOwner, "Item", importedRead.Signature.ReturnType, 0));
        consumer.EnableExperimentalCompositionStorage(importedRead);
        var importedField = consumer.CreateFieldReference(importedOwner, "Item", importedRead.Signature.ReturnType, 0);
        if (!ReferenceEquals(importedField, consumer.CreateFieldReference(importedOwner, "Item", importedRead.Signature.ReturnType, 0)))
            throw new Exception("intersection field interning lost");
        var forward = consumer.AddFunction("Read", importedRead.Signature);
        forward.LoadArgument(0);
        forward.LoadField(importedField);
        forward.Return();
        var forwarded = consumer.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(forwarded).WriteExtendedCliAssembly().SequenceEqual(forwarded))
            throw new Exception("intersection field MemberRef snapshot lost");
        Reject(() => provider.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, first, PrimitiveType.Int32));
        var authored = new AssemblyBuilder(new("AuthoredIntersectionFields", new(1, 0, 0, 0)), core);
        var digest = new string('a', 64);
        var a = authored.CreateInterfaceReference(provider.Identity, core, digest, "Example", "First");
        var b = authored.CreateInterfaceReference(provider.Identity, core, digest, "Example", "Second");
        var authoredShape = authored.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, a, b);
        var authoredOwner = authored.CreateTypeReference(provider.Identity, core, digest, "Example", "Holder");
        var authoredField = authored.CreateFieldReference(authoredOwner, "Item", authoredShape, 0);
        var reader = authored.AddFunction("Read", new(authoredShape, [authoredOwner]));
        reader.LoadArgument(0); reader.LoadField(authoredField); reader.Return();
        var constructor = authored.CreateMethodReference(authoredOwner, ".ctor", new(PrimitiveType.Void, [authoredShape]));
        var create = authored.AddFunction("Create", new(authoredOwner, [authoredShape]));
        create.LoadArgument(0); create.NewObject(constructor); create.Return();
        var functionSignature = new MethodSignature(authoredShape, [authoredShape, SignatureType.MethodParameter(0)], ["T"]);
        var function = authored.CreateFunctionReference(provider.Identity, core, digest, "Example", "Echo", functionSignature);
        if (!ReferenceEquals(function, authored.CreateFunctionReference(provider.Identity, core, digest, "Example", "Echo", functionSignature)))
            throw new Exception("intersection function interning lost");
        var forwardFunction = authored.AddFunction("Forward", new(authoredShape, [authoredShape]));
        forwardFunction.LoadArgument(0); forwardFunction.LoadConstant(0);
        forwardFunction.Call(function.MakeGenericInstance(PrimitiveType.Int32)); forwardFunction.Return();
        Reject(() => authored.CreateFunctionReference(provider.Identity, core, digest, "Example", "WrongScope",
            new(authoredShape, [authoredShape, SignatureType.MethodParameter(1)], ["T"])));
        var authoredImage = authored.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(authoredImage).WriteExtendedCliAssembly().SequenceEqual(authoredImage))
            throw new Exception("intersection function snapshot lost");
        _ = authored.WriteNativeAssembly();
        Reject(() => authored.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, a, authoredOwner));

    }

    private static void CheckScopedIntersections(string? output)
    {
        var core = new AssemblyIdentity("Core", new(1, 0, 0, 0));
        var graph = new AssemblyBuilder(new("ScopedIntersections", new(1, 0, 0, 0)), core);
        var first = graph.AddGenericInterface("Example", "First", ["T"]);
        var second = graph.AddInterface("Example", "Second");
        var owner = graph.AddGenericClass("Example", "Holder", ["T"]);
        var fieldShape = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection,
            first.MakeGenericInstance(SignatureType.TypeParameter(0)), second);
        owner.AddField("Item", fieldShape);
        var methodShape = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection,
            first.MakeGenericInstance(SignatureType.MethodParameter(0)), second);
        var echo = graph.AddFunction("Echo", new(methodShape, [methodShape], ["T"]));
        echo.LoadArgument(0); echo.CastReference(methodShape); echo.Return();
        Reject(() => graph.AddFunction("Unscoped", new(fieldShape, [])));
        var image = graph.WriteExtendedCliAssembly();
        if (!AssemblyDefinition.ReadExtendedCliAssembly(image).WriteExtendedCliAssembly().SequenceEqual(image))
            throw new Exception("scoped intersection field/cast snapshot lost");
        if (output is not null)
        {
            Directory.CreateDirectory(output);
            File.WriteAllBytes(Path.Combine(output, "ScopedIntersections.dll"), image);
        }
        _ = graph.WriteNativeAssembly();
        var constrained = graph.AddFunction("Constrained", new(PrimitiveType.Int32, [], ["T"]));
        constrained.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Intersection,
            first.MakeGenericInstance(SignatureType.MethodParameter(0)), second);
        constrained.LoadConstant(0); constrained.Return();
        Reject(() => graph.WriteExtendedCliAssembly());
    }

    private static void Reject(Action action)
    {
        try { action(); }
        catch (Exception error) when (error is ArgumentException or InvalidDataException) { return; }
        throw new Exception("unsupported value composition accepted");
    }
}
