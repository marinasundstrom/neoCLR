using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedValueUnionChecks
{
    internal static void Run()
    {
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
        Console.WriteLine("PASS local/imported struct, constructed value and enum union signatures; unchanged intersection/bound rejection");
    }

    private static void Reject(Action action)
    {
        try { action(); }
        catch (Exception error) when (error is ArgumentException or InvalidDataException) { return; }
        throw new Exception("unsupported value composition accepted");
    }
}
