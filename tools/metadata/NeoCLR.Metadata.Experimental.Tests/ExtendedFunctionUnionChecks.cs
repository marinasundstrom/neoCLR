using System.Reflection.Metadata;
using System.Reflection.Metadata.Ecma335;
using System.Reflection.PortableExecutable;
using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedFunctionUnionChecks
{
    internal static void Run(string output, string? corePath = null)
    {
        Directory.CreateDirectory(output);
        var host = typeof(object).Assembly.GetName();
        var core = corePath is null ? new AssemblyIdentity(host.Name!, host.Version!)
            : AssemblyDefinition.ReadAssembly(File.ReadAllBytes(corePath)).Identity;
        foreach (var scenario in new[] { "RoundTrip", "Nested", "Bound", "Null", "Mismatch", "FailedCast" })
        {
            var graph = new AssemblyBuilder(new("FunctionUnion" + scenario, new(1, 0, 0, 0)), core);
            var shape = SignatureType.Function(new(PrimitiveType.Int32, []));
            var wrong = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
            var union = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, shape, PrimitiveType.Int32);
            var answer = graph.AddFunction("Answer", new(PrimitiveType.Int32, []));
            answer.LoadConstant(42); answer.Return();
            var echo = graph.AddFunction("Echo", new(union, [union]));
            echo.LoadArgument(0); echo.Return();
            var main = graph.AddFunction("Main", new(PrimitiveType.Int32, []));
            if (scenario == "Nested")
            {
                var wrap = graph.AddFunction("Wrap", new(union, []));
                wrap.BindFunction(shape, answer); wrap.CastReference(union); wrap.Return();
                var outerShape = SignatureType.Function(new(union, []));
                var outerUnion = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, outerShape, PrimitiveType.Int32);
                main.BindFunction(outerShape, wrap); main.CastReference(outerUnion);
                main.CastReference(outerShape); main.InvokeFunction(outerShape);
            }
            else
            {
                if (scenario == "Null") main.LoadDefault(shape);
                else if (scenario == "Bound")
                {
                    var reader = graph.AddClass("Example", "Reader");
                    var value = reader.AddField("Value", PrimitiveType.Int32);
                    var ctor = reader.AddConstructor(new MethodSignature(PrimitiveType.Void, [PrimitiveType.Int32]));
                    ctor.LoadArgument(0); ctor.LoadArgument(1); ctor.StoreField(value); ctor.Return();
                    var read = reader.AddInstanceMethod("Read", new(PrimitiveType.Int32, []));
                    read.LoadArgument(0); read.LoadField(value); read.Return();
                    main.LoadConstant(42); main.NewObject(ctor); main.BindFunction(shape, read);
                }
                else main.BindFunction(shape, answer);
                main.CastReference(union);
            }
            var saved = main.DeclareLocal(union);
            main.StoreLocal(saved); main.LoadLocal(saved); main.Call(echo);
            if (scenario == "Mismatch") main.Emit(OpCode.Isinst, wrong);
            else main.CastReference(scenario == "FailedCast" ? wrong : shape);
            if (scenario is "Mismatch" or "Null" or "FailedCast")
            {
                main.Emit(OpCode.ReferenceIsNull); main.LoadConstant(42); main.Emit(OpCode.Mul);
            }
            else main.InvokeFunction(shape);
            main.Return(); graph.EntryPoint = main;
            File.WriteAllBytes(Path.Combine(output, scenario + ".neox"), NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(graph.WriteNativeAssembly()));
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            var retained = snapshot.MainModule.Functions.Single(f => f.Name == "Echo");
            if (!retained.TryGetSignature(out var signature) ||
                signature!.ReturnType.Composition!.Constituents.Count(t => t.FunctionSignature is not null) != 1 ||
                !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("function union shape or snapshot lost");
            File.WriteAllBytes(Path.Combine(output, scenario + ".dll"), image);
            var consumer = new AssemblyBuilder(new("Forward" + scenario, new(1, 0, 0, 0)), core);
            var imported = consumer.ImportExperimentalCompositionReference(retained, core);
            consumer.EnableExperimentalCompositionStorage(imported);
            var forward = consumer.AddFunction("Forward", imported.Signature);
            forward.LoadArgument(0); forward.Call(imported); forward.Return();
            var importedImage = consumer.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(importedImage).WriteExtendedCliAssembly().SequenceEqual(importedImage))
                throw new Exception("imported function union snapshot lost");
            if (scenario == "RoundTrip")
            {
                using var pe = new PEReader(new MemoryStream(image));
                var md = pe.GetMetadataReader();
                var signatureHandle = Enumerable.Range(1, md.GetTableRowCount(TableIndex.TypeSpec))
                    .Select(i => md.GetTypeSpecification(MetadataTokens.TypeSpecificationHandle(i)).Signature)
                    .First(h => md.GetBlobBytes(h)[0] == 0x51);
                int offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob) + MetadataTokens.GetHeapOffset(signatureHandle);
                if (image[offset] >= 128) throw new Exception("unexpected union blob length");
                var invalid = image.ToArray(); invalid[offset + 1] = 0x52;
                Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(invalid));
                File.WriteAllBytes(Path.Combine(output, "InvalidIntersection.dll"), invalid);
            }
            var contract = graph.AddInterface("Example", "Contract");
            Reject(() => graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, shape, contract));
            var constrained = graph.AddFunction("Constrained", new(PrimitiveType.Int32, [], ["T"]));
            constrained.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Union, shape, contract);
            constrained.LoadConstant(0); constrained.Return();
            Reject(() => graph.WriteExtendedCliAssembly());
        }
        var open = new AssemblyBuilder(new("OpenFunctionUnion", new(1, 0, 0, 0)), core);
        var parameter = SignatureType.MethodParameter(0);
        var openShape = SignatureType.Function(new(parameter, [parameter]));
        var openUnion = open.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, openShape, PrimitiveType.Int32);
        var method = open.AddFunction("Echo", new(openUnion, [openUnion], ["T"]));
        var savedOpen = method.DeclareLocal(openUnion);
        method.LoadArgument(0); method.StoreLocal(savedOpen); method.LoadLocal(savedOpen);
        method.CastReference(openUnion); method.Return();
        var closedShape = SignatureType.Function(new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        var closedUnion = open.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, closedShape, PrimitiveType.Int32);
        var identity = open.AddFunction("Identity", new(PrimitiveType.Int32, [PrimitiveType.Int32]));
        identity.LoadArgument(0); identity.Return();
        var entry = open.AddFunction("Main", new(PrimitiveType.Int32, []));
        entry.BindFunction(closedShape, identity); entry.CastReference(closedUnion);
        entry.Call(method.MakeGenericInstance(PrimitiveType.Int32));
        entry.CastReference(closedShape); entry.LoadConstant(42); entry.InvokeFunction(closedShape); entry.Return();
        open.EntryPoint = entry;
        File.WriteAllBytes(Path.Combine(output, "OpenSignature.neox"), NeoCLR.Metadata.Experimental.NativeModuleContainer.WriteBinary(open.WriteNativeAssembly()));
        var openImage = open.WriteExtendedCliAssembly();
        var openSnapshot = AssemblyDefinition.ReadExtendedCliAssembly(openImage);
        var openMethod = openSnapshot.MainModule.Functions.Single(f => f.Name == "Echo");
        if (!openMethod.TryGetSignature(out var openSignature) ||
            openSignature!.ReturnType.Composition!.Constituents.Single(t => t.FunctionSignature is not null)
                .FunctionSignature is not { ReturnType.MethodParameterIndex: 0 } openFunction ||
            openFunction.ParameterTypes.Single().MethodParameterIndex != 0 ||
            !openSnapshot.WriteExtendedCliAssembly().SequenceEqual(openImage))
            throw new Exception("open function union scope or snapshot lost");
        using (var pe = new PEReader(new MemoryStream(openImage)))
        {
            var md = pe.GetMetadataReader();
            var signature = md.GetMethodDefinition(md.MethodDefinitions.Single(h => md.GetString(md.GetMethodDefinition(h).Name) == "Echo")).Signature;
            var bytes = md.GetBlobBytes(signature);
            var parameterOffset = Array.FindIndex(bytes, b => b == 0x1e);
            if (parameterOffset < 0 || bytes[parameterOffset + 1] != 0)
                throw new Exception("missing scoped function parameter");
            var offset = pe.PEHeaders.MetadataStartOffset + md.GetHeapMetadataOffset(HeapIndex.Blob)
                + MetadataTokens.GetHeapOffset(signature);
            if (openImage[offset] >= 128) throw new Exception("unexpected scoped signature length");
            var invalid = openImage.ToArray();
            invalid[offset + 1 + parameterOffset + 1] = 1; // MVAR1 outside the sole T parameter.
            Reject(() => AssemblyDefinition.ReadExtendedCliAssembly(invalid));
            File.WriteAllBytes(Path.Combine(output, "InvalidOpenScope.dll"), invalid);
        }
        File.WriteAllBytes(Path.Combine(output, "OpenSignature.dll"), openImage);
        Reject(() => open.AddFunction("InvalidScope", new(openUnion, [openUnion])));
        Console.WriteLine("PASS function unions, nested results, scoped generics, exact snapshots and intersection/constraint rejection");
    }

    private static void Reject(Action action)
    {
        try { action(); }
        catch (Exception error) when (error is ArgumentException or InvalidDataException) { return; }
        throw new Exception("unsupported function union profile accepted");
    }
}
