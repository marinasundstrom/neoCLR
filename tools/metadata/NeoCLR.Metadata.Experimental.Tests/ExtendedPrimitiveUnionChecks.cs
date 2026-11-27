using NeoCLR.Metadata.Experimental.Model;
using AssemblyDefinition = NeoCLR.Metadata.Experimental.Model.AssemblyDefinition;

internal static class ExtendedPrimitiveUnionChecks
{
    internal static void Run()
    {
        var host = typeof(object).Assembly.GetName();
        var core = new AssemblyIdentity(host.Name!, host.Version!);
        foreach (var primitive in Enum.GetValues<PrimitiveType>().Except(new[]
            { PrimitiveType.Void, PrimitiveType.Value, PrimitiveType.RuntimeTypeHandle }))
        {
            var graph = new AssemblyBuilder(new("Union" + primitive, new(1, 0, 0, 0)), core);
            var other = primitive == PrimitiveType.Int32 ? PrimitiveType.Boolean : PrimitiveType.Int32;
            var union = graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Union, primitive, other);
            var echo = graph.AddFunction("Echo", new(union, [union]));
            echo.LoadArgument(0); echo.Return();
            var image = graph.WriteExtendedCliAssembly();
            var snapshot = AssemblyDefinition.ReadExtendedCliAssembly(image);
            var method = snapshot.MainModule.Functions.Single();
            if (!method.TryGetSignature(out var signature) ||
                !signature!.ReturnType.Composition!.Constituents.Any(t => t.Primitive == primitive) ||
                !snapshot.WriteExtendedCliAssembly().SequenceEqual(image))
                throw new Exception("primitive union signature or snapshot lost: " + primitive);
            var consumer = new AssemblyBuilder(new("Forward" + primitive, new(1, 0, 0, 0)), core);
            var imported = consumer.ImportExperimentalCompositionReference(method, core);
            consumer.EnableExperimentalCompositionStorage(imported);
            var forward = consumer.AddFunction("Forward", imported.Signature);
            forward.LoadArgument(0); forward.Call(imported); forward.Return();
            var forwarded = consumer.WriteExtendedCliAssembly();
            if (!AssemblyDefinition.ReadExtendedCliAssembly(forwarded).WriteExtendedCliAssembly().SequenceEqual(forwarded))
                throw new Exception("primitive union import lost: " + primitive);
            var contract = graph.AddInterface("Example", "Contract");
            Reject(() => graph.CreateExperimentalReferenceComposition(ReferenceCompositionKind.Intersection, primitive, contract));
            var bound = graph.AddFunction("Constrained", new(PrimitiveType.Int32, [], ["T"]));
            bound.AddExperimentalStructuralConstraint(0, ReferenceCompositionKind.Union, primitive, contract);
            bound.LoadConstant(0); bound.Return();
            Reject(() => graph.WriteExtendedCliAssembly());
        }
        Console.WriteLine("PASS 14 primitive union signatures, imports, snapshots and intersection/constraint rejection");
    }

    private static void Reject(Action action)
    {
        try { action(); }
        catch (Exception error) when (error is ArgumentException or InvalidDataException) { return; }
        throw new Exception("unsupported primitive composition accepted");
    }
}
